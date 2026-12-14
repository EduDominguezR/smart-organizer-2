# Auditoría Fase 1 — Seguridad de archivos y diario (Sesión 1)

Fecha: 2026-12-13. Alcance: `scanner.rs`, `organize.rs`, `mover.rs`,
`duplicates.rs`, `journal.rs`, `rules.rs`, `config.rs` (lectura) y, para la
Fase 2, `watcher.rs`, `main.rs`, `ui/tray.rs`, supervisión en `ui/mod.rs`.

Línea base antes de tocar nada: `cargo fmt --check` correcto;
`cargo +stable-x86_64-pc-windows-gnu test` 57 pruebas en verde;
`cargo +stable-x86_64-pc-windows-gnu clippy --all-targets -- -D warnings`
sin avisos. El toolchain por defecto (msvc) no enlaza en esta máquina:
falta `link.exe` (sin Visual Studio Build Tools). No es un fallo del repo.

Este informe se escribió antes de aplicar correcciones. Cada hallazgo
crítico/alto se corrige en esta sesión con su prueba; los medios/bajos se
corrigen solo si el cambio es mínimo y no cambia el comportamiento visible
salvo para hacerlo más conservador. Nada de lo propuesto cambia el formato

del diario ni de la configuración, ni añade dependencias.

## Hallazgos

### F1-01 CRÍTICA — `duplicates.rs:221` `trash_selected` no protege la copia conservada en la biblioteca

La interfaz impide seleccionar el archivo marcado como copia conservada
(`ui/duplicados.rs:350`), pero la función pública confía en el llamador:
una selección que incluya la copia conservada —o todas las copias del
grupo— se envía entera a la papelera. Además, entre la verificación
(`duplicates.rs:252-262`) y el envío (`duplicates.rs:307`) transcurre todo
el trabajo previo: si la copia conservada desaparece o cambia en ese
intervalo, el resto de copias idénticas se papelera igualmente y se pierde
la última copia válida (la papelera no es «papelera» si el usuario la vacía,
y el principio del producto es no perder archivos).

Escenario: grupo de 2 copias; la selección recibida contiene ambas (error
de un llamador futuro, o sincronización concurrente que borra la conservada
entre verificación y envío).

Propuesta: excluir siempre la copia conservada de la selección dentro de
`trash_selected`; re-verificar existencia y hash de la copia conservada
inmediatamente antes de enviar cada grupo, y marcar sus copias como
fallidas si ya no coincide. Extraer una variante con ruta de diario
explícita para poder probarlo sin escribir en la configuración real.

### F1-02 ALTA — `mover.rs:129` copia entre discos trunca un `.sopart` ajeno y colisiona entre procesos

`copy_verify` crea el temporal con nombre fijo `destino.sopart` y
`File::create` (trunca). Si el usuario tiene un archivo legítimo llamado
así, se destruye. Si dos procesos copian el mismo destino a la vez (GUI y
vigilante, que tienen instancias únicas separadas en `main.rs:27-28`), se
pisan el temporal mutuamente y la verificación falla de forma confusa; uno
puede borrar el temporal del otro.

Propuesta: nombre temporal único por proceso/intento, creado con
`create_new`, sin truncar nunca un archivo preexistente. La limpieza solo
borra el temporal propio.

### F1-03 ALTA — `journal.rs:555` `settle` marca «hecho» sin comprobar tamaño

Al recuperar una entrada `pending`, el campo `to` guardado es la ruta
planeada (la entrada se anota antes de mover, `organize.rs:230`). Si en la
ejecución se eligió un nombre único distinto (`nombre (1).ext`), el destino
planeado puede ser un archivo preexistente sin relación. Con origen ausente
y destino presente, `settle` devuelve `Done` sin más comprobación, y un
deshacer posterior movería ese archivo ajeno a la ruta de origen
(`journal.rs:459` vía `mover::restore`).

Propuesta: exigir que el tamaño en disco del destino coincida con el
tamaño registrado; si no coincide, estado `Review` (no se toca nada). No
cambia el formato del diario. Queda un riesgo residual si el archivo ajeno
tiene exactamente el mismo tamaño: se documenta.

### F1-04 ALTA — `journal.rs:340` deshacer papelera es «todo o nada»

La crate `trash` comprueba colisiones sobre el lote completo antes de
restaurar (`windows.rs:259` de trash 5.2.9): si un solo destino original
está ocupado hoy, no restaura ninguno y el código marca todos como
omitidos, incluidos los que sí se podían restaurar.

Propuesta: filtrar antes de `restore_all` las rutas cuyo origen ya existe
(marcarlas omitidas) y restaurar el resto. No se sobrescribe nunca: la
comprobación de ocupación es la misma que hace la crate, solo que por
archivo.

### F1-04b ALTA (confirmada con prueba) — la lista de la papelera pierde la extensión en Windows

Al probar F1-04 se confirmó un defecto previo: `trash::os_limited::list()`
obtiene el nombre con `SIGDN_PARENTRELATIVE`, que respeta la opción de
Explorador «ocultar las extensiones de los archivos para tipos de archivo
conocidos» (activada por defecto). El ítem llega como `dos` y el diario
busca `dos.txt`: el deshacer de una papelera no emparejaba ningún archivo
con extensión conocida y lo marcaba omitido siempre. Además, `restore_all`
usa ese nombre recortado como nombre destino, así que habría restaurado
sin extensión.

Propuesta aplicada: emparejar por carpeta original y nombre; si solo falta
la extensión y hay un único candidato, devolverle al ítem el nombre
completo del diario antes de restaurar. Si hay dos candidatos para el
mismo sitio (p. ej. `dos.txt` y `dos.md` reciclados), no se adivina y se
omite. La comprobación de ocupación de F1-04 se hace sobre el nombre ya
corregido, así que tampoco se sobrescribe nada.

### F1-05 MEDIA — `scanner.rs:97` archivos protegidos se comprueban antes de canonizar

En `scan_paths` la lista de protegidos (canónicos: configuración, diario,
ejecutables) se compara con la ruta tal como llega del vigilante. Una ruta
con `..`, distinto caso o forma no canónica esquiva la comprobación; tras
canonizar (`scanner.rs:101`) no se vuelve a comprobar.

Propuesta: repetir la comprobación con la ruta canonizada.

### F1-06 MEDIA — `journal.rs:629` el id de lote depende solo del reloj

`new_batch_id` son los nanosegundos desde epoch en hex. Si el reloj del
sistema retrocede, un lote nuevo puede repetir el id de uno viejo y un
deshacer actuaría sobre el lote equivocado.

Propuesta: añadir pid y un contador de proceso al id. El formato sigue
siendo una cadena opaca; los ids viejos se siguen leyendo igual.

### F1-07 MEDIA — `duplicates.rs:189/206` hashes sin `op_path` y sin revalidar «solo en la nube»

`partial_hash`/`full_hash` abren con la ruta tal cual; `mover::hash_file`
usa `op_path` (prefijo `\\?\` para rutas largas). Además, la comprobación
de archivos OneDrive solo-en-la-nube se hace al buscar (`find`), no al
enviar a la papelera: un archivo que pase a estar solo en la nube entre
ambos momentos forzaría su descarga al recalcular el hash para verificar.

Propuesta: abrir con `mover::op_path`; en la verificación previa al envío,
tratar un marcador de nube como «no verificable» (abortar esa copia, no
descargar).

### F1-08 MEDIA — `organize.rs:236` la ejecución no revalida qué hay en el origen

Entre el plan y la ejecución, la ruta de origen puede ser sustituida por
una carpeta o un enlace. `perform_move`/`send_to_trash` operarían sobre lo
que haya ahora mismo en esa ruta.

Propuesta: antes de cada operación, comprobar con `symlink_metadata` que
sigue siendo un archivo regular no enlazado; si no, marcar fallido.

### F1-09 MEDIA — `scanner.rs:349` el escáner no aparta los marcadores de OneDrive

`inspect` acepta archivos solo en la nube. Moverlos por renombrado no los
descarga, pero una copia sí. `duplicates::find` ya los aparta; el escáner
general no.

Propuesta: `inspect` devuelve `None` para marcadores de nube en Windows
(conservador: se quedan donde están). Pendiente de prueba manual con
OneDrive real en la Sesión 3.

### F1-10 BAJA — `journal.rs:615` exportación CSV sin protección contra fórmulas

Nombres de archivo que empiezan por `=`, `+`, `-` o `@` se exportan tal
cual y una hoja de cálculo los ejecutaría como fórmula al abrir el CSV.

Propuesta: anteponer `'` a los campos que empiecen por esos caracteres.

## Fase 2 — Vigilante

### F2-01 MEDIA — `watcher.rs:245` la marca de configuración se consume aunque la recarga falle

`reload` guarda la huella mtime antes de cargar. Si la carga falla (lectura
a mitad de guardado con un editor no atómico), la huella queda consumida y
el siguiente evento con la misma huella se ignora: la configuración nueva
no se aplica hasta que el archivo vuelva a cambiar.

Propuesta: guardar la huella solo tras cargar y reconstruir el vigilante
con éxito.

### F2-02 MEDIA — `ui/mod.rs:1324` la muerte del vigilante externo no se detecta

La supervisión (backoff 1/2/4/8/16 s, máximo 5 intentos en 10 min) solo
aplica al proceso hijo. Si el vigilante lo arrancó el inicio de Windows
(`external_watch`) y muere, la ventana mantiene la marca de fondo activo y
nadie lo reinicia.

Propuesta: sonda periódica (con estrangulamiento) del mutex de instancia
«watch»; si queda libre habiendo un vigilante externo, programar el mismo
reintento con backoff. Sin sondeo constante: una comprobación cada pocos
segundos desde el bucle de repintado existente.

### Sin defecto demostrable (se conserva)

- Debounce con tope (10× debounce, máx. 30 s) y `catch_unwind` por pasada
  con reparación del diario: correctos (`watcher.rs:111`, `watcher.rs:382`).
- Supervisión del hijo con límite de intentos: sin bucle infinito
  (`ui/mod.rs:1324-1384`).
- Instancias: GUI y vigilante se excluyen entre sí por mutex con nombre
  derivado de la carpeta de datos; el CLI de vigilancia comparte el mutex
  del vigilante (`cli.rs:88`). La GUI y el vigilante sí pueden ejecutar a
  la vez: se mitiga con F1-02; el renombrado en Windows falla si el destino
  aparece entre tanto, sin sobrescribir. Riesgo residual documentado.
- `watch.stop` se limpia al arrancar el vigilante y se comprueba en cada
  vuelta del bucle (`watcher.rs:37`, `watcher.rs:57`).

## Escenarios comprobados sin hallazgo

- Destino existente: `unique_path` + renombrado en Windows no sobrescribe;
  en copia se verifica tamaño y hash antes de publicar el destino
  (`mover.rs:129`).
- Diario ante cierre forzado: escrituras por bloques con `sync_data`;
  línea final truncada se descarta sin invalidar el resto
  (`journal.rs:113`).
- Origen y destino a la vez tras interrupción: estado `Review`, no se toca
  nada (`journal.rs:561`).
- Deshacer copia conserva el original y papelera la copia; deshacer
  movimiento se detiene si el origen está ocupado (`journal.rs:428`).
- Duplicados: la copia conservada se elige por antigüedad y menor
  profundidad; agrupar por tamaño → parcial → completo (`duplicates.rs:52`).
- Rutas: `resolve_within` descarta componentes que no son `Normal` y
  saniza nombres; no se puede salir de la raíz por configuración
  (`config.rs:1198`).
- Escáner: no sigue enlaces, respeta profundidad máxima y carpetas del
  sistema; una subcarpeta sin permiso no cancela el escaneo
  (`scanner.rs:279`).
- Manifiesto con `longPathAware` en los binarios (`build.rs:43`).

Pendiente de prueba manual (Sesión 3): OneDrive real, rutas >260 en
escáner, escala DPI, Narrador, bandeja e inicio automático.
