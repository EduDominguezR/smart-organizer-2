//! Historial y deshacer.
//!
//! El diario es un JSON Lines que solo crece. Cada lote se escribe asi:
//!   1. todas las entradas `pending` del lote en una escritura y un fsync
//!   2. se ejecutan los movimientos
//!   3. las entradas que salieron bien y las que fallaron se escriben por bloques
//!
//! Un fsync por archivo seria inviable con miles de archivos. Si el proceso muere
//! entre el paso 1 y el 3, la siguiente apertura marca esas entradas como fallidas.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::error::Error;
use crate::mover;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Pending,
    Done,
    Failed,
    /// El origen y el destino existen a la vez. No se toca ningun archivo:
    /// la persona decide que hacer despues de revisar el historial.
    Review,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Move,
    Copy,
    Trash,
    Undo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub v: u32,
    pub ts: String,
    pub batch: String,
    pub state: State,
    pub op: Op,
    pub from: PathBuf,
    #[serde(default)]
    pub to: Option<PathBuf>,
    #[serde(default)]
    pub size: u64,
    #[serde(default)]
    pub category: String,
    /// Clave estable, no traducida, para explicar una entrada en revision.
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone)]
pub struct NewEntry {
    pub from: PathBuf,
    pub to: Option<PathBuf>,
    pub size: u64,
    pub op: Op,
    pub category: String,
}

#[derive(Debug, Clone)]
pub struct BatchSummary {
    pub id: String,
    pub at: String,
    pub files: usize,
    pub bytes: u64,
    pub destinations: Vec<String>,
    pub trashed: usize,
    pub undone: bool,
    pub review: usize,
}

#[derive(Debug, Clone, Default)]
pub struct UndoReport {
    pub restored: usize,
    pub skipped: usize,
    pub skipped_paths: Vec<PathBuf>,
    /// Reciclados que no se pueden devolver sin adivinar: el nombre coincide
    /// con mas de un item de la papelera. La interfaz los muestra como
    /// revision manual; no se ocultan.
    pub review: usize,
    pub review_paths: Vec<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct Totals {
    pub files: u64,
    pub bytes: u64,
    pub categories: Vec<(String, u64)>,
}

pub struct Journal {
    path: PathBuf,
    records: Vec<Record>,
}

impl Journal {
    pub fn open(path: PathBuf) -> Result<Self, Error> {
        let mut journal = Self {
            path,
            records: Vec::new(),
        };
        journal.load()?;
        journal.recover()?;
        Ok(journal)
    }

    fn load(&mut self) -> Result<(), Error> {
        if !self.path.exists() {
            return Ok(());
        }

        let file = File::open(&self.path).map_err(|err| Error::io(&self.path, err))?;
        for line in BufReader::new(file).lines() {
            let Ok(line) = line else { continue };
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            // Una linea corrupta no invalida el resto del historial.
            if let Ok(record) = serde_json::from_str::<Record>(trimmed) {
                self.records.push(record);
            }
        }

        Ok(())
    }

    fn recover(&mut self) -> Result<(), Error> {
        let mut updates = Vec::new();

        for record in &self.records {
            if record.state != State::Pending {
                continue;
            }

            let resolved = self.records.iter().any(|other| {
                other.batch == record.batch
                    && other.from == record.from
                    && other.state != State::Pending
            });

            if resolved {
                continue;
            }

            let mut settled = record.clone();
            settled.ts = now_stamp();
            let (state, note) = settle(record);
            settled.state = state;
            settled.note = note;
            updates.push(settled);
        }

        if updates.is_empty() {
            return Ok(());
        }

        self.write(&updates)
    }

    /// Una escritura y un fsync para todo el bloque.
    fn write(&mut self, records: &[Record]) -> Result<(), Error> {
        if records.is_empty() {
            return Ok(());
        }

        let mut buffer = String::new();
        for record in records {
            let line = serde_json::to_string(record)
                .map_err(|err| Error::journal(&self.path, err.to_string()))?;
            buffer.push_str(&line);
            buffer.push('\n');
        }

        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|err| Error::io(parent, err))?;
        }

        // Un diario sin salto final (corte a mitad de una escritura) pegaria
        // el registro nuevo a la linea anterior y ambos se perderian al
        // recargar. Se añade el salto que falta antes de anexar.
        let mut needs_newline = false;
        if let Ok(mut existing) = File::open(&self.path) {
            use std::io::{Seek, SeekFrom};
            if existing.seek(SeekFrom::End(-1)).is_ok() {
                let mut byte = [0u8; 1];
                needs_newline = existing.read_exact(&mut byte).is_ok() && byte[0] != b'\n';
            }
        }
        if needs_newline {
            buffer.insert(0, '\n');
        }

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .map_err(|err| Error::io(&self.path, err))?;

        file.write_all(buffer.as_bytes())
            .map_err(|err| Error::io(&self.path, err))?;
        file.sync_data().map_err(|err| Error::io(&self.path, err))?;

        self.records.extend_from_slice(records);
        Ok(())
    }

    pub fn begin(&mut self, batch: &str, entries: &[NewEntry]) -> Result<(), Error> {
        let ts = now_stamp();
        let records: Vec<Record> = entries
            .iter()
            .map(|entry| Record {
                v: 1,
                ts: ts.clone(),
                batch: batch.to_string(),
                state: State::Pending,
                op: entry.op,
                from: entry.from.clone(),
                to: entry.to.clone(),
                size: entry.size,
                category: entry.category.clone(),
                note: None,
            })
            .collect();

        self.write(&records)
    }

    pub fn mark(&mut self, batch: &str, entries: &[NewEntry], state: State) -> Result<(), Error> {
        let ts = now_stamp();
        let records: Vec<Record> = entries
            .iter()
            .map(|entry| Record {
                v: 1,
                ts: ts.clone(),
                batch: batch.to_string(),
                state,
                op: entry.op,
                from: entry.from.clone(),
                to: entry.to.clone(),
                size: entry.size,
                category: entry.category.clone(),
                note: None,
            })
            .collect();

        self.write(&records)
    }

    pub fn batch_summaries(&self) -> Vec<BatchSummary> {
        let mut order: Vec<String> = Vec::new();
        let mut summaries: std::collections::HashMap<String, BatchSummary> =
            std::collections::HashMap::new();

        for record in &self.records {
            if !matches!(record.state, State::Done | State::Review) {
                continue;
            }

            if !summaries.contains_key(&record.batch) {
                order.push(record.batch.clone());
                summaries.insert(
                    record.batch.clone(),
                    BatchSummary {
                        id: record.batch.clone(),
                        at: record.ts.clone(),
                        files: 0,
                        bytes: 0,
                        destinations: Vec::new(),
                        trashed: 0,
                        undone: false,
                        review: 0,
                    },
                );
            }

            let Some(summary) = summaries.get_mut(&record.batch) else {
                continue;
            };

            if record.state == State::Review {
                summary.review += 1;
                continue;
            }

            match record.op {
                Op::Move | Op::Copy => {
                    summary.files += 1;
                    summary.bytes += record.size;
                    if let Some(to) = &record.to {
                        if let Some(folder) = to.parent().and_then(|parent| parent.file_name()) {
                            let folder = folder.to_string_lossy().into_owned();
                            if !summary.destinations.contains(&folder) {
                                summary.destinations.push(folder);
                            }
                        }
                    }
                }
                Op::Trash => {
                    summary.files += 1;
                    summary.bytes += record.size;
                    summary.trashed += 1;
                }
                Op::Undo => {
                    summary.undone = true;
                }
            }
        }

        order
            .into_iter()
            .rev()
            .filter_map(|id| summaries.remove(&id))
            .collect()
    }

    pub fn last_batch(&self) -> Option<String> {
        self.batch_summaries()
            .into_iter()
            .find(|batch| !batch.undone && batch.files > 0)
            .map(|batch| batch.id)
    }

    pub fn undo(&mut self, batch: &str) -> Result<UndoReport, Error> {
        let undone: HashSet<PathBuf> = self
            .records
            .iter()
            .filter(|record| record.batch == batch && record.op == Op::Undo)
            .map(|record| record.from.clone())
            .collect();

        let mut report = UndoReport::default();
        let mut undo_records = Vec::new();

        // Los archivos enviados a la papelera se recuperan del registro real de
        // Windows. Si la papelera ya no los tiene, se avisa y no se toca nada.
        let mut trashed: Vec<PathBuf> = self
            .records
            .iter()
            .filter(|record| {
                record.batch == batch && record.state == State::Done && record.op == Op::Trash
            })
            .map(|record| record.from.clone())
            .filter(|path| !undone.contains(path))
            .collect();
        trashed.sort();
        trashed.dedup();

        if !trashed.is_empty() {
            #[cfg(any(target_os = "windows", all(unix, not(target_os = "macos"))))]
            {
                // Rutas recicladas cuyo nombre base coincide con mas de un
                // item de la papelera. No se adivina cual es: revision manual.
                let mut ambiguous: HashSet<PathBuf> = HashSet::new();
                match trash::os_limited::list() {
                    Ok(items) => {
                        // En Windows la lista de la papelera pierde la
                        // extension cuando el explorador tiene activa la
                        // opcion de ocultarlas: el item llega como «dos» y
                        // el diario busca «dos.txt». Se empareja por carpeta
                        // y nombre, y si solo falta la extension y no hay
                        // ambiguedad, se le devuelve el nombre completo del
                        // diario antes de restaurar. Con dos candidatos para
                        // el mismo sitio no se adivina: se omite.
                        let mut pool: Vec<trash::TrashItem> = items.into_iter().collect();
                        let mut found = Vec::new();
                        for path in &trashed {
                            let Some(parent) = path.parent() else {
                                continue;
                            };
                            let name = path
                                .file_name()
                                .map(|name| name.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            let stem = Path::new(&name)
                                .file_stem()
                                .map(|stem| stem.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            let matches: Vec<usize> = pool
                                .iter()
                                .enumerate()
                                .filter(|(_, item)| {
                                    same_parent(&item.original_parent, parent)
                                        && (item.name.to_string_lossy() == name
                                            || (cfg!(windows)
                                                && item.name.to_string_lossy() == stem
                                                && Path::new(&item.name).extension().is_none()))
                                })
                                .map(|(index, _)| index)
                                .collect();
                            if matches.len() == 1 {
                                let mut item = pool.remove(matches[0]);
                                item.name = name.into();
                                found.push(item);
                            } else if matches.len() > 1 {
                                ambiguous.insert(path.clone());
                            }
                        }
                        for path in &trashed {
                            if ambiguous.contains(path) {
                                report.review += 1;
                                report.review_paths.push(path.clone());
                            } else if !found.iter().any(|item| item.original_path() == *path) {
                                report.skipped += 1;
                                report.skipped_paths.push(path.clone());
                            }
                        }
                        // La papelera valida el lote entero: un destino
                        // ocupado hoy bloquearia al resto. Se aparcan solo
                        // los ocupados y se restaura el resto; jamas se
                        // sobrescribe lo que haya en el origen.
                        let mut to_restore = Vec::new();
                        for item in found {
                            let original = item.original_path();
                            if original.exists() {
                                report.skipped += 1;
                                report.skipped_paths.push(original);
                            } else {
                                to_restore.push(item);
                            }
                        }
                        if !to_restore.is_empty() {
                            let restored: Vec<PathBuf> =
                                to_restore.iter().map(|item| item.original_path()).collect();
                            match trash::os_limited::restore_all(to_restore) {
                                Ok(()) => {
                                    for path in restored {
                                        report.restored += 1;
                                        undo_records.push(Record {
                                            v: 1,
                                            ts: now_stamp(),
                                            batch: batch.to_string(),
                                            state: State::Done,
                                            op: Op::Undo,
                                            from: path,
                                            to: None,
                                            size: 0,
                                            category: "Duplicados".to_string(),
                                            note: None,
                                        });
                                    }
                                }
                                Err(_) => {
                                    for path in restored {
                                        report.skipped += 1;
                                        report.skipped_paths.push(path);
                                    }
                                }
                            }
                        }
                    }
                    Err(_) => {
                        for path in trashed {
                            report.skipped += 1;
                            report.skipped_paths.push(path);
                        }
                    }
                }
            }
        }

        let mut pending: Vec<Record> = self
            .records
            .iter()
            .filter(|record| {
                record.batch == batch
                    && record.state == State::Done
                    && matches!(record.op, Op::Move | Op::Copy)
                    && record.to.is_some()
            })
            .cloned()
            .collect();

        pending.reverse();

        for record in pending {
            let Some(current) = record.to.clone() else {
                continue;
            };

            if undone.contains(&current) {
                continue;
            }

            if !current.exists() {
                report.skipped += 1;
                report.skipped_paths.push(current);
                continue;
            }

            // Una copia se deshace retirando el duplicado. El original sigue en
            // su sitio, asi que no hay nada que devolver. La copia va a la
            // papelera para que la persona pueda recuperarla si la quiere.
            if record.op == Op::Copy && record.from.exists() {
                match mover::send_to_trash(&current) {
                    Ok(()) => {
                        report.restored += 1;
                        undo_records.push(Record {
                            v: 1,
                            ts: now_stamp(),
                            batch: batch.to_string(),
                            state: State::Done,
                            op: Op::Undo,
                            from: current,
                            to: None,
                            size: record.size,
                            category: record.category.clone(),
                            note: None,
                        });
                    }
                    Err(_) => {
                        report.skipped += 1;
                        report.skipped_paths.push(record.from.clone());
                    }
                }
                continue;
            }

            if record.from.exists() {
                report.skipped += 1;
                report.skipped_paths.push(record.from.clone());
                continue;
            }

            match mover::restore(&current, &record.from) {
                Ok(()) => {
                    report.restored += 1;
                    undo_records.push(Record {
                        v: 1,
                        ts: now_stamp(),
                        batch: batch.to_string(),
                        state: State::Done,
                        op: Op::Undo,
                        from: current,
                        to: Some(record.from.clone()),
                        size: record.size,
                        category: record.category.clone(),
                        note: None,
                    });
                }
                Err(_) => {
                    report.skipped += 1;
                    report.skipped_paths.push(record.from.clone());
                }
            }
        }

        self.write(&undo_records)?;
        Ok(report)
    }

    pub fn totals(&self) -> Totals {
        let mut totals = Totals::default();

        for record in &self.records {
            if record.state == State::Done && matches!(record.op, Op::Move | Op::Copy | Op::Trash) {
                totals.files += 1;
                if matches!(record.op, Op::Move | Op::Trash) {
                    totals.bytes += record.size;
                }

                let name = if record.category.is_empty() {
                    "Otros"
                } else {
                    record.category.as_str()
                };

                match totals
                    .categories
                    .iter_mut()
                    .find(|(stored, _)| stored == name)
                {
                    Some((_, count)) => *count += 1,
                    None => totals.categories.push((name.to_string(), 1)),
                }
            }
        }

        totals
            .categories
            .sort_by_key(|(_, count)| std::cmp::Reverse(*count));
        totals
    }

    pub fn all(&self) -> &[Record] {
        &self.records
    }

    pub fn export_csv(&self, path: &Path, lang: crate::i18n::Lang) -> Result<usize, Error> {
        let mut text = crate::i18n::csv_header(lang).to_string();
        text.push('\n');
        let mut rows = 0;

        for record in &self.records {
            let to = record
                .to
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default();
            text.push_str(&format!(
                "{},{},{},{},{},{},{},{}\n",
                csv_field(&record.batch),
                csv_field(&record.ts),
                csv_field(&format!("{:?}", record.state).to_lowercase()),
                csv_field(&format!("{:?}", record.op).to_lowercase()),
                csv_field(&record.from.to_string_lossy()),
                csv_field(&to),
                record.size,
                csv_field(&record.category),
            ));
            rows += 1;
        }

        crate::config::write_text_atomic(path, &text)?;
        Ok(rows)
    }
}

fn same_parent(a: &Path, b: &Path) -> bool {
    if cfg!(windows) {
        a.to_string_lossy()
            .eq_ignore_ascii_case(&b.to_string_lossy())
    } else {
        a == b
    }
}

/// Decide que paso con una entrada que quedo pendiente. Nunca mueve ni borra:
/// solo compara lo que hay en disco para dejar un estado honesto.
fn settle(record: &Record) -> (State, Option<String>) {
    match record.op {
        Op::Move | Op::Copy => {
            let Some(to) = record.to.as_ref() else {
                return (State::Failed, None);
            };
            match (record.from.exists(), to.exists()) {
                // El destino existe y el origen ya no: el trabajo termino,
                // solo si el tamano en disco es el registrado. El `to` de la
                // entrada pendiente es la ruta planeada, no necesariamente la
                // final (nombre unico), asi que un tamano distinto significa
                // «no sabemos que paso»: revision, sin tocar nada.
                // Riesgo residual conocido: sin el origen no hay hash con el
                // que comparar, asi que un archivo ajeno del mismo tamano se
                // da por terminado. Se acepta para no marcar como revision
                // todos los movimientos normales, que conservan el tamano.
                (false, true) => {
                    let size_matches = record.size == 0
                        || matches!(fs::metadata(to), Ok(meta) if meta.len() == record.size);
                    if size_matches {
                        (State::Done, None)
                    } else {
                        (State::Review, Some("different".to_string()))
                    }
                }
                // Los dos existen. Puede ser un movimiento interrumpido o una
                // copia que dejo el original; se avisa y no se toca nada.
                (true, true) => (State::Review, Some(review_note(&record.from, to))),
                _ => (State::Failed, None),
            }
        }
        // La papelera y el deshacer no se pueden comprobar sin arriesgar un
        // falso positivo; quedan como interrumpidos.
        Op::Trash | Op::Undo => (State::Failed, None),
    }
}

fn review_note(from: &Path, to: &Path) -> String {
    let (Ok(source), Ok(destination)) = (fs::metadata(from), fs::metadata(to)) else {
        return "unreadable".to_string();
    };
    if source.len() != destination.len() {
        return "different".to_string();
    }
    match (file_hash(from), file_hash(to)) {
        (Some(source), Some(destination)) if source == destination => "identical".to_string(),
        (Some(_), Some(_)) => "different".to_string(),
        _ => "unreadable".to_string(),
    }
}

fn file_hash(path: &Path) -> Option<[u8; 32]> {
    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0u8; 65_536];
    loop {
        let read = file.read(&mut buffer).ok()?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Some(*hasher.finalize().as_bytes())
}

/// Revisa el diario antes de que la interfaz o el vigilante hagan cualquier
/// cosa. Si no hay diario todavia, no crea uno vacio.
pub fn recover_pending() -> Result<(), Error> {
    let path = crate::config::config_dir()?.join("journal.jsonl");
    if !path.exists() {
        return Ok(());
    }
    let _journal = Journal::open(path)?;
    Ok(())
}

fn csv_field(value: &str) -> String {
    // Una celda que empieza por =, +, - o @ la ejecutaria una hoja de
    // calculo como formula: los nombres de archivo los puede elegir quien
    // comparte la carpeta, no quien abre el CSV.
    let value = if value.starts_with(['=', '+', '-', '@']) {
        format!("'{value}")
    } else {
        value.to_string()
    };
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
}

pub fn now_stamp() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_else(|_| String::from("1970-01-01T00:00:00Z"))
}

pub fn new_batch_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    // El reloj puede retroceder; pid y contador hacen el id unico entre
    // procesos aunque dos lotes nazcan en el mismo nanosegundo.
    let next = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}-{}-{next:x}", std::process::id())
}

/// Fecha legible en la zona local resuelta al arranque.
pub fn format_stamp(stamp: &str) -> String {
    let Ok(parsed) = OffsetDateTime::parse(stamp, &Rfc3339) else {
        return stamp.to_string();
    };

    let local = crate::clock::offset()
        .map(|offset| parsed.to_offset(offset))
        .unwrap_or(parsed);

    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        local.year(),
        u8::from(local.month()),
        local.day(),
        local.hour(),
        local.minute()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending_journal(dir: &Path, from: &Path, to: &Path, size: u64) -> PathBuf {
        let path = dir.join("journal.jsonl");
        let mut journal = Journal::open(path.clone()).expect("open journal");
        journal
            .begin(
                "batch",
                &[NewEntry {
                    from: from.to_path_buf(),
                    to: Some(to.to_path_buf()),
                    size,
                    op: Op::Move,
                    category: "Documentos".to_string(),
                }],
            )
            .expect("begin");
        path
    }

    #[test]
    fn both_files_present_need_review_and_are_not_deleted() {
        let dir = tempfile::tempdir().expect("tempdir");
        let from = dir.path().join("origen.txt");
        let to = dir.path().join("destino.txt");
        fs::write(&from, b"igual").expect("origen");
        fs::write(&to, b"igual").expect("destino");
        let path = pending_journal(dir.path(), &from, &to, 5);

        let journal = Journal::open(path).expect("reopen");
        let record = journal.all().last().expect("record");
        assert_eq!(record.state, State::Review);
        assert_eq!(record.note.as_deref(), Some("identical"));
        assert!(from.exists());
        assert!(to.exists());
    }

    #[test]
    fn different_contents_are_review_with_a_different_note() {
        let dir = tempfile::tempdir().expect("tempdir");
        let from = dir.path().join("origen.txt");
        let to = dir.path().join("destino.txt");
        fs::write(&from, b"uno").expect("origen");
        fs::write(&to, b"dos").expect("destino");
        let path = pending_journal(dir.path(), &from, &to, 3);

        let journal = Journal::open(path).expect("reopen");
        let record = journal.all().last().expect("record");
        assert_eq!(record.state, State::Review);
        assert_eq!(record.note.as_deref(), Some("different"));
    }

    #[test]
    fn missing_source_with_destination_completes_the_move() {
        let dir = tempfile::tempdir().expect("tempdir");
        let from = dir.path().join("origen.txt");
        let to = dir.path().join("destino.txt");
        fs::write(&to, b"contenido").expect("destino");
        let path = pending_journal(dir.path(), &from, &to, 9);

        let journal = Journal::open(path).expect("reopen");
        let record = journal.all().last().expect("record");
        assert_eq!(record.state, State::Done);
    }

    #[test]
    fn pending_without_destination_fails_without_touching_the_source() {
        let dir = tempfile::tempdir().expect("tempdir");
        let from = dir.path().join("origen.txt");
        let to = dir.path().join("destino.txt");
        fs::write(&from, b"contenido").expect("origen");
        let path = pending_journal(dir.path(), &from, &to, 9);

        let journal = Journal::open(path).expect("reopen");
        let record = journal.all().last().expect("record");
        assert_eq!(record.state, State::Failed);
        assert!(from.exists());
        assert!(!to.exists());
    }

    #[test]
    fn missing_source_with_wrong_sized_destination_needs_review() {
        let dir = tempfile::tempdir().expect("tempdir");
        let from = dir.path().join("origen.txt");
        let to = dir.path().join("destino.txt");
        fs::write(&to, b"distinto-tamano").expect("destino");
        let path = pending_journal(dir.path(), &from, &to, 9);

        let journal = Journal::open(path).expect("reopen");
        let record = journal.all().last().expect("record");
        assert_eq!(record.state, State::Review);
        assert_eq!(fs::read(&to).expect("intacto"), b"distinto-tamano");
    }

    #[test]
    fn csv_fields_cannot_become_spreadsheet_formulas() {
        assert_eq!(csv_field("=1+1"), "'=1+1");
        assert_eq!(csv_field("@suma"), "'@suma");
        assert_eq!(csv_field("normal.txt"), "normal.txt");
        assert_eq!(csv_field("a,b"), "\"a,b\"");
    }

    #[test]
    fn batch_ids_do_not_repeat() {
        assert_ne!(new_batch_id(), new_batch_id());
    }

    #[cfg(windows)]
    #[test]
    fn undo_trash_restores_what_it_can_and_never_overwrites() {
        let dir = tempfile::tempdir().expect("tempdir");
        let first = dir.path().join("uno.txt");
        let second = dir.path().join("dos.txt");
        fs::write(&first, b"primero").expect("uno");
        fs::write(&second, b"segundo").expect("dos");
        crate::mover::send_to_trash(&first).expect("papelera uno");
        crate::mover::send_to_trash(&second).expect("papelera dos");
        // Alguien crea un archivo nuevo donde iba el primero.
        fs::write(&first, b"nuevo").expect("ocupante");

        let path = dir.path().join("journal.jsonl");
        let mut journal = Journal::open(path.clone()).expect("open");
        let entries = vec![
            NewEntry {
                from: first.clone(),
                to: None,
                size: 7,
                op: Op::Trash,
                category: "Duplicados".to_string(),
            },
            NewEntry {
                from: second.clone(),
                to: None,
                size: 7,
                op: Op::Trash,
                category: "Duplicados".to_string(),
            },
        ];
        journal.begin("lote-papelera", &entries).expect("begin");
        journal
            .mark("lote-papelera", &entries, State::Done)
            .expect("mark");

        let report = journal.undo("lote-papelera").expect("undo");

        assert_eq!(report.restored, 1);
        assert_eq!(report.skipped, 1);
        assert_eq!(fs::read(&first).expect("ocupante intacto"), b"nuevo");
        assert_eq!(fs::read(&second).expect("restaurado"), b"segundo");

        // El archivo ocupado sigue en la papelera: fuera del equipo de
        // pruebas, sin vaciar la papelera de la persona.
        if let Ok(items) = trash::os_limited::list() {
            let ours: Vec<_> = items
                .into_iter()
                .filter(|item| item.original_parent == *dir.path())
                .collect();
            let _ = trash::os_limited::purge_all(ours);
        }
    }

    #[test]
    fn same_size_foreign_destination_is_accepted_as_completed() {
        // Riesgo residual documentado: sin el origen no hay contenido que
        // comparar, y el diario (formato v1) no guarda hash. Un destino ajeno
        // con el mismo tamano se interpreta como el movimiento terminado.
        // Se fija el comportamiento para que un cambio futuro sea consciente.
        let dir = tempfile::tempdir().expect("tempdir");
        let from = dir.path().join("origen.txt");
        let to = dir.path().join("destino.txt");
        fs::write(&to, b"ajeno!").expect("destino ajeno");
        let path = pending_journal(dir.path(), &from, &to, 6);

        let journal = Journal::open(path).expect("reopen");
        let record = journal.all().last().expect("record");
        assert_eq!(record.state, State::Done);
        assert!(to.exists());
        assert_eq!(fs::read(&to).expect("intacto"), b"ajeno!");
    }

    #[cfg(windows)]
    #[test]
    fn ambiguous_trash_names_are_reported_for_manual_review() {
        let dir = tempfile::tempdir().expect("tempdir");
        let first = dir.path().join("dos.txt");
        let second = dir.path().join("dos.md");
        fs::write(&first, b"texto").expect("uno");
        fs::write(&second, b"markdown").expect("dos");
        crate::mover::send_to_trash(&first).expect("papelera uno");
        crate::mover::send_to_trash(&second).expect("papelera dos");

        let path = dir.path().join("journal.jsonl");
        let mut journal = Journal::open(path.clone()).expect("open");
        let entries = vec![
            NewEntry {
                from: first.clone(),
                to: None,
                size: 5,
                op: Op::Trash,
                category: "Duplicados".to_string(),
            },
            NewEntry {
                from: second.clone(),
                to: None,
                size: 8,
                op: Op::Trash,
                category: "Duplicados".to_string(),
            },
        ];
        journal.begin("lote-ambiguo", &entries).expect("begin");
        journal
            .mark("lote-ambiguo", &entries, State::Done)
            .expect("mark");

        let report = journal.undo("lote-ambiguo").expect("undo");

        assert_eq!(report.restored, 0);
        assert_eq!(report.skipped, 0);
        assert_eq!(report.review, 2, "deben quedar en revision, no ocultos");
        assert_eq!(report.review_paths.len(), 2);
        assert!(!first.exists() && !second.exists(), "no se adivina");

        if let Ok(items) = trash::os_limited::list() {
            let ours: Vec<_> = items
                .into_iter()
                .filter(|item| item.original_parent == *dir.path())
                .collect();
            let _ = trash::os_limited::purge_all(ours);
        }
    }

    #[test]
    fn review_counts_appear_in_the_batch_summary() {
        let dir = tempfile::tempdir().expect("tempdir");
        let from = dir.path().join("origen.txt");
        let to = dir.path().join("destino.txt");
        fs::write(&from, b"contenido").expect("origen");
        fs::write(&to, b"contenido").expect("destino");
        let path = pending_journal(dir.path(), &from, &to, 9);

        let journal = Journal::open(path).expect("reopen");
        let summary = journal.batch_summaries().into_iter().next().expect("batch");
        assert_eq!(summary.review, 1);
        assert_eq!(summary.files, 0);
    }

    #[test]
    fn an_unterminated_last_line_survives_the_next_append() {
        let dir = tempfile::tempdir().expect("tempdir");
        let from = dir.path().join("origen.txt");
        let to = dir.path().join("destino.txt");
        fs::write(&from, b"contenido").expect("origen");
        fs::write(&to, b"contenido").expect("destino");
        let path = pending_journal(dir.path(), &from, &to, 9);
        // Como quedaria tras un corte a mitad de escritura: sin el salto final.
        let text = fs::read_to_string(&path).expect("leer diario");
        fs::write(&path, text.trim_end_matches('\n')).expect("reescribir diario");

        let journal = Journal::open(path.clone()).expect("reopen");
        let summary = journal.batch_summaries().into_iter().next().expect("batch");
        assert_eq!(summary.review, 1);

        // Y sigue ahi al recargar: el registro de revision no quedo pegado.
        let again = Journal::open(path).expect("segunda apertura");
        let summary = again.batch_summaries().into_iter().next().expect("batch");
        assert_eq!(summary.review, 1);
    }
}
