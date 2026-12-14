# Informe parcial — Sesión 1 (Fase 1 + Fase 2)

Fecha: 2026-12-13. Carpeta de trabajo:
`C:\Users\reyes\OneDrive\Documentos\Proyecto predeterminado\smart-organizer`
(descomprimido de `smart-organizer-main.zip`, aplanado en esa carpeta).
Sin repositorio Git en el origen: no hay historial ni commits; los cambios
se listan en la sección G.

## A. Estado general

- Inicial: código sin tocar. `cargo fmt --check` correcto;
  `cargo +stable-x86_64-pc-windows-gnu test` 57/57 en verde;
  `cargo clippy --all-targets -- -D warnings` sin avisos.
- El toolchain por defecto (msvc) no enlaza en esta máquina: falta
  `link.exe` (no hay Visual Studio Build Tools). Es el entorno, no el
  repo: ocurría antes de tocar nada y sigue igual. Todo se verificó con
  el toolchain gnu instalado.
- Final: Fase 1 auditada (informe previo en
  `docs/auditoria-fase1-sesion1.md`), hallazgos críticos/altos corregidos
  con pruebas, Fase 2 auditada con dos correcciones menores. 66/66
  pruebas en verde, clippy y fmt limpios, GUI y CLI compilan (gnu, debug).
- Pendiente: Sesiones 2 y 3 enteras, y las pruebas manuales de Windows
  listadas en la sección E.

## B. Seguridad

Hallazgos y correcciones (detalle y escenarios en la auditoría):

| Id | Gravedad | Corrección | Prueba |
| --- | --- | --- | --- |
| F1-01 | Crítica | `trash_selected` nunca papelera la copia conservada aunque venga seleccionada; reverifica existencia/contenido antes de cada envío y deja de enviar si la conservada ya no coincide | 3 pruebas nuevas en `duplicates.rs` (conservada seleccionada, conservada borrada a mitad, conservada cambiada) |
| F1-02 | Alta | Temporal de copia con nombre único y `create_new`: ya no trunca un `*.sopart` del usuario ni colisiona entre GUI y vigilante | `copy_never_truncates_a_user_file_named_like_the_partial` |
| F1-03 | Alta | `settle` exige que el tamaño en disco del destino sea el registrado; si no, `Review` sin tocar nada | `missing_source_with_wrong_sized_destination_needs_review` |
| F1-04 | Alta | Deshacer papelera restaura todo lo restaurable y aparta solo los destinos ocupados, sin sobrescribir | `undo_trash_restores_what_it_can_and_never_overwrites` |
| F1-04b | Alta | Confirmada al probar F1-04: la lista de la papelera de Windows pierde la extensión con «ocultar extensiones» activo, y el deshacer no emparejaba archivos con extensión conocida. Ahora se empareja por carpeta+nombre y, sin ambigüedad, se devuelve el nombre completo del diario al ítem antes de restaurar | La misma prueba de F1-04 (sin la corrección, 0 restaurados) |
| F1-05 | Media | El escáner repite la comprobación de archivos protegidos tras canonizar la ruta | Sin prueba unitaria (exige tocar la configuración real); cambio de una línea, mismo conjunto ya usado en el recorrido normal |
| F1-06 | Media | Id de lote con nanosegundos + pid + contador de proceso | `batch_ids_do_not_repeat` |
| F1-07 | Media | Hashes de duplicados con `op_path` (rutas largas); un marcador de nube al verificar aborta en vez de descargar | Indirecta: las pruebas de duplicados existentes siguen verdes; sin prueba de OneDrive (manual, Sesión 3) |
| F1-08 | Media | La ejecución revalida que el origen sigue siendo un archivo regular no enlazado | `execute_refuses_to_operate_on_a_path_replaced_by_a_directory` |
| F1-09 | Media | El escáner aparta los marcadores OneDrive solo en la nube (no forzar descarga) | Sin prueba automatizable sin OneDrive; pendiente manual |
| F1-10 | Baja | La exportación CSV antepone `'` a campos que empezarían por `= + - @` | `csv_fields_cannot_become_spreadsheet_formulas` |

Fase 2:

| Id | Gravedad | Corrección |
| --- | --- | --- |
| F2-01 | Media | `watcher.rs`: la huella de `config.toml` solo se consume tras recargar con éxito; una lectura a mitad de guardado ya no pierde el cambio |
| F2-02 | Media | `ui/mod.rs`: si el vigilante externo (inicio de Windows) muere, se detecta sondeando su mutex cada 5 s y se reinicia con el mismo backoff (máx. 5 intentos/10 min) que a un hijo |

Riesgos residuales conocidos (no corregidos, documentados):

- `settle` con destino ajeno del mismo tamaño se marcaría `Done`: sin
  origen no hay hash con el que comparar.
- Dos archivos reciclados con la misma carpeta y distinto-extension
  (`dos.txt`, `dos.md`) son ambiguos para el deshacer de papelera: se
  omiten y se avisa, no se adivina.
- GUI y vigilante pueden ejecutar a la vez (mutex separados por diseño):
  el temporal único elimina la colisión de copia; un renombrado que
  encuentra el destino ocupado falla sin sobrescribir en Windows. No hay
  bloqueo entre procesos sobre el diario más allá de la escritura por
  bloques.
- Una carpeta destino que sea a su vez un enlace simbólico saliente de la
  raíz no se detecta: quien crea ese enlace ya controla la carpeta.

No se cambió el formato del diario ni de la configuración, ni el
comportamiento de borrado salvo hacerlo más conservador (F1-01), ni se
añadió ninguna dependencia. `dist/` y `SHA256SUMS.txt` intactos.

## C. Rendimiento

No medido. La Fase 3 (medición antes/después con `scripts/measure.ps1`)
corresponde a la Sesión 2 y no se estimó nada. Único cambio con coste:
F1-01 compara huella (tamaño+fecha) de la copia conservada antes de cada
envío y solo recalcula su hash si la huella cambió.

## D. Interfaz

Sin cambios visuales. `DESIGN.md` se conserva íntegro (no se abrió). La
única intervención en `src/ui/mod.rs` es la lógica de supervisión del
vigilante externo (F2-02), sin texto visible nuevo; la Fase 4 completa es
de la Sesión 2.

## E. Calidad

- `cargo +stable-x86_64-pc-windows-gnu test`: 66/66 (antes 57/57;
  +9 pruebas nuevas).
- `cargo clippy --all-targets -- -D warnings`: sin avisos.
- `cargo fmt --check`: correcto.
- `cargo build` (gnu, debug): GUI y CLI compilan.
- No ejecutado: build con msvc (sin `link.exe` en esta máquina) ni
  `build-release.ps1` — corresponde a la Fase 8/Sesión 3 y tocaría
  `dist/`. La GUI no se abrió: sin prueba manual de ventana, bandeja,
  escalado 100/125/150 %, Narrador ni OneDrive. Esos procedimientos quedan
  para la Sesión 3 con el checklist de `docs/checklist-pruebas.md`.
- Las pruebas de papelera usan la papelera real de esta máquina y purgan
  solo los ítems creados por la prueba (por carpeta temporal).

## F. Distribución

Sin cambios: `dist/` no se tocó, no hay firma ni hashes nuevos, y la
documentación de usuario no se revisó todavía (Fase 7, Sesión 3). Los
TODO conocidos (LICENSE, titular, URL, contacto) siguen como TODO.

## G. Archivos modificados

| Archivo | Justificación |
| --- | --- |
| `docs/auditoria-fase1-sesion1.md` (nuevo) | Informe de hallazgos previo a corregir (Fase 1) |
| `docs/informe-sesion-1.md` (nuevo) | Este informe parcial |
| `src/duplicates.rs` | F1-01, F1-07; variante con diario explícito para pruebas; 3 pruebas |
| `src/mover.rs` | F1-02 (temporal único `create_new`); 1 prueba |
| `src/journal.rs` | F1-03, F1-04, F1-04b, F1-06, F1-10; 4 pruebas |
| `src/scanner.rs` | F1-05, F1-09 |
| `src/organize.rs` | F1-08 (revalidación del origen) |
| `tests/organize.rs` | Prueba de F1-08 |
| `src/watcher.rs` | F2-01 |
| `src/ui/mod.rs` | F2-02 (supervisión del vigilante externo) |

## H. Evaluación final

**Listo para pruebas adicionales.** Justificación: las correcciones
críticas/altas de la Sesión 1 están aplicadas y cubiertas por pruebas que
pasan (66/66, clippy y fmt limpios, GUI+CLI compilan en gnu). No es
candidato a Release Candidate todavía: faltan las Sesiones 2 (rendimiento,
interfaz, compatibilidad, calidad) y 3 (documentación, distribución,
validación completa incluido el build msvc/release), y todas las pruebas
manuales de Windows están pendientes de ejecutar. Que compile con gnu no
significa que esté terminado.

## Queda para la siguiente sesión

1. Sesión 2 completa: Fase 3 (medir con `scripts/measure.ps1` antes de
   tocar rendimiento), Fase 4 (defectos de interfaz demostrables), Fase 5
   (compatibilidad documentada) y Fase 6 (calidad).
2. Prueba manual del vigilante externo de F2-02 (matar el proceso `--watch`
   arrancado por inicio automático y ver el reinicio en la ventana).
3. Prueba manual OneDrive de F1-09 y de F1-07 (archivo solo en la nube:
   no debe descargarse al organizar ni al buscar duplicados).
4. Sesión 3: Fase 7/8, build release con msvc en una máquina con Visual
   Studio Build Tools, y el resto del checklist manual.
