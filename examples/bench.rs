//! Banco de carga para la Fase 3: escaneo, reglas, duplicados, diario y ajustes.
//!
//! No forma parte del producto y no se empaqueta: `cargo run --release
//! --example bench`. Trabaja siempre en una carpeta temporal propia y no toca la
//! configuracion ni el diario de la persona.

use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use smart_organizer::config::{Root, Settings};
use smart_organizer::duplicates;
use smart_organizer::journal::{Journal, NewEntry, Op, State};
use smart_organizer::organize;
use smart_organizer::scanner;

const FILES: usize = 4_000;
const DUPLICATE_PAIRS: usize = 400;

fn main() {
    let dir = tempfile::tempdir().expect("temporal");
    let root = dir.path();
    seed(root);

    let settings = Settings {
        roots: vec![Root::new(root.to_path_buf())],
        ..Settings::default()
    };

    let scan = best_of(3, || {
        let candidates = scanner::scan_root(&settings, root).expect("escaneo");
        black_box(candidates.len())
    });
    report("scan_root (4.000 archivos)", scan);

    let plan = best_of(3, || {
        let plan = organize::build(&settings).expect("plan");
        black_box(plan.items.len())
    });
    report("organize::build (plan completo)", plan);

    let duplicates = best_of(3, || {
        let groups = duplicates::find(&settings, &AtomicBool::new(false), |_, _| {})
            .expect("duplicados")
            .expect("sin cancelacion");
        black_box(groups.len())
    });
    report("duplicates::find (400 pares)", duplicates);

    let journal_path = root.join("journal.jsonl");
    seed_journal(&journal_path, 120, 50);
    let open = best_of(3, || {
        let journal = Journal::open(journal_path.clone()).expect("diario");
        black_box(journal.all().len())
    });
    report("diario: abrir (6.000 registros)", open);
    let history = best_of(3, || {
        let journal = Journal::open(journal_path.clone()).expect("diario");
        black_box(journal.batch_summaries().len() + journal.totals().files as usize)
    });
    report(
        "diario: abrir + historial + totales (6.000 registros)",
        history,
    );

    let config_path = root.join("config.toml");
    let save = best_of(20, || {
        settings.export_to(&config_path).expect("guardar");
        0
    });
    report("guardar ajustes", save);
    let load = best_of(20, || {
        let loaded = Settings::read_from(&config_path).expect("cargar");
        black_box(loaded.rules.len())
    });
    report("cargar ajustes", load);

    let _ = fs::remove_dir_all(root.join("Documentos"));
}

fn seed(root: &Path) {
    let extensions = [
        ("pdf", b"pdf".as_slice()),
        ("txt", b"txt".as_slice()),
        ("png", b"png".as_slice()),
        ("docx", b"docx".as_slice()),
        ("csv", b"csv".as_slice()),
        ("zip", b"zip".as_slice()),
        ("mp4", b"mp4".as_slice()),
        ("mp3", b"mp3".as_slice()),
    ];
    let mut payload = vec![0u8; 96 * 1024];
    for (index, byte) in payload.iter_mut().enumerate() {
        *byte = (index % 251) as u8;
    }

    for index in 0..FILES {
        let dir = root.join(format!("carpeta-{:02}", index % 40));
        fs::create_dir_all(&dir).expect("carpeta");
        let (ext, _) = extensions[index % extensions.len()];
        let path = dir.join(format!("archivo-{index}.{ext}"));
        fs::write(&path, &payload[..payload.len() - (index % 97)]).expect("archivo");
    }

    // Pares identicos en carpetas distintas para que la comparacion no se
    // resuelva por tamano unico.
    for pair in 0..DUPLICATE_PAIRS {
        let a = root.join(format!("carpeta-{:02}", pair % 40));
        let b = root.join(format!("carpeta-{:02}", (pair + 7) % 40));
        fs::create_dir_all(&a).expect("carpeta");
        fs::create_dir_all(&b).expect("carpeta");
        let bytes = format!("duplicado {pair}").into_bytes();
        fs::write(a.join(format!("igual-{pair}.txt")), &bytes).expect("a");
        fs::write(b.join(format!("igual-{pair} copia.txt")), &bytes).expect("b");
    }
}

fn seed_journal(path: &Path, batches: usize, per_batch: usize) {
    let mut journal = Journal::open(path.to_path_buf()).expect("abrir diario");
    for batch in 0..batches {
        let id = format!("lote-{batch}");
        let entries: Vec<NewEntry> = (0..per_batch)
            .map(|index| NewEntry {
                from: path
                    .parent()
                    .expect("carpeta")
                    .join(format!("origen-{batch}-{index}.txt")),
                to: Some(
                    path.parent()
                        .expect("carpeta")
                        .join("Documentos")
                        .join(format!("origen-{batch}-{index}.txt")),
                ),
                size: 1024,
                op: Op::Move,
                category: "Documentos".to_string(),
            })
            .collect();
        journal.begin(&id, &entries).expect("begin");
        journal.mark(&id, &entries, State::Done).expect("mark");
    }
}

fn best_of(runs: usize, mut work: impl FnMut() -> usize) -> Duration {
    let mut best = Duration::MAX;
    for _ in 0..runs {
        let start = Instant::now();
        black_box(work());
        best = best.min(start.elapsed());
    }
    best
}

fn report(label: &str, duration: Duration) {
    println!("{label}: {:.2} ms", duration.as_secs_f64() * 1000.0);
}
