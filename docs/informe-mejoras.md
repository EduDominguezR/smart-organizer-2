# Informe de mejoras v6 — higiene, publicación pendiente y decisiones

## A. Estado

- Inicial: tags `fase-rc` y `opt-etapa-*` presentes, 70 pruebas, fmt/clippy
  limpios, disco 7,97 GB libres, RAM libre 6.399 MB de 16.113 MB.
- Final: tres etapas commiteadas y etiquetadas (`mejora-etapa-1/2/3`),
  70/70 pruebas, `fmt --check` y `clippy -D warnings` limpios, disco
  7,97 GB libres, RAM libre 6.378 MB. Sin cambios de comportamiento ni de
  código en ninguna etapa.

## B. Higiene

- Saltos de línea: `.gitattributes` nuevo (`* text=auto`, `*.ps1` CRLF,
  `.exe`/`.png`/`.ico` binarios) y renormalización en commit aislado
  (`bc84079`); `git diff --cached --ignore-cr-at-eol` quedó vacío salvo el
  propio archivo: ningún contenido cambió.
- `ESTADO.md`: los tres encabezados «Siguiente tarea exacta» repetidos se
  reducen a uno; el historial de autocomprobaciones queda intacto.
- Rendimiento: los 14 `docs/rendimiento-*` se mueven a `docs/rendimiento/`
  con índice `README.md` (vigente: `rendimiento-opt`); enlaces actualizados
  en README, informes, checklist, `ESTADO.md` y en el destino por defecto de
  `scripts/measure.ps1`. Ninguna medición se eliminó.
- `CHANGELOG.md`: creado solo con hechos de `git log` y los tags (0.1.0 sin
  publicar, sin fechas ni versiones inventadas).
- Enlaces internos: 60 comprobados con script, 0 rotos tras capturar las dos
  pantallas que faltaban (`inicio-vacio.es.png`, `ajustes-apariencia.es.png`,
  reales, con acento `#ff0000` como describen los README).

## C. Publicación

- `build-release.ps1` ejecutado: **sale 101** con
  `error: linker 'link.exe' not found` (msvc sin Build Tools). `dist/` y
  `SHA256SUMS.txt` intactos (hashes idénticos antes/después:
  `77cf5bb7…`, `8e31eee2…`, `32facba3…`); sin `target/` residual en el repo.
- `docs/RELEASE-PENDIENTE.md`: desfase de `dist/` (binarios de la sesión 1,
  anteriores al rediseño; no distribuir como actuales) y procedimiento exacto
  (Build Tools con «Desarrollo de escritorio con C++» → script → verificación
  de hashes → prueba de los `.exe` → archivos que se regeneran).

## D. Pruebas manuales

- `docs/prueba-manual-matriz.md`: 17 escenarios (Windows 10/11, escalado
  100/125/150 %, OneDrive en la nube, rutas largas, solo lectura, carpetas
  protegidas, sin privilegios, Narrador, teclado, pocos recursos, sin
  aceleración gráfica, inicio automático, instancias simultáneas y la prueba
  recomendada sobre una copia real), todos en **PENDIENTE** con pasos y
  resultado esperado. Nada marcado como pasado.
- Capturas de bandeja: siguen siendo las anteriores; el procedimiento exacto
  para regenerarlas está en la misma matriz.
- `docs/DATOS-PENDIENTES.md`: LICENSE/titular, URL de descarga, URL del repo,
  contacto, certificado y `LegalCopyright`, cada uno con archivo y línea.

## E. Decisiones diferidas (resumen; detalle en `docs/auditoria/DECISIONES-PENDIENTES.md`)

- (a) `Ctrl+Z` ignora lotes solo-papelera (`ui/mod.rs:1020`): se recomienda
  avisar antes de unificar. (b) Revisión ambigua no persistida: persistirla
  es viable sin migración (mismo enum), pero exige definir su cierre.
  (c) Grupos sin traducir: traducir solo la etiqueta `name` de las categorías
  de fábrica, nunca el `folder`. (d) Firma: publicar sin firmar primero;
  el script ya soporta `signtool`. (e) CI en `windows-latest` mínimo cuando
  el repo sea público (único sitio con `link.exe` disponible para nosotros).
  Ninguna implementada, como manda el encargo.

## F. Refactors

- **Ninguno aplicado.** `reglas::groups` (346 líneas) y `duplicados::show`
  (222) no se partieron: la equivalencia exigida era píxel a píxel, y las
  capturas dependen de rutas/fechas de la carpeta sembrada, así que no se
  puede demostrar identidad con este método; quedan diferidos con esa
  condición. `journal::undo` (228 líneas) no se tocó: la caracterización
  completa por ramas (entre unidades, origen+destino a la vez, etc.) no se
  completó en esta ejecución.
- Evidencia de equivalencia inversa: al no cambiar código, GUI/CLI y
  capturas anteriores siguen siendo válidas; `git diff` de la ejecución solo
  contiene documentación, `.gitattributes` y el script de medición.

## G. Calidad

- 70/70 pruebas tras cada etapa; `fmt --check` y
  `clippy --all-targets -- -D warnings` limpios; release gnu sin cambios de
  código (7.090.688 bytes de la etapa de optimización).
- Sin dependencias nuevas. Sin cambios en `dist/`, textos visibles ni
  `DESIGN.md`.

## H. Memoria (disco y RAM)

| Concepto | Inicial | Final |
| --- | ---: | ---: |
| Disco libre C: | 7,97 GB | 7,97 GB |
| RAM libre | 6.399 MB | 6.378 MB |
| Procesos propios vivos al cierre | — | 0 (verificado por ruta) |

Limpieza SALIDA: borradas las carpetas temporales propias de esta ejecución
(`so-vacio`, `so-apariencia`, `so-mej-msvc`, scripts auxiliares) por ~14 MB;
`debug\incremental` conservado (libre ≥5 GB). Residuos de comportamiento
buscados y **no encontrados**: ninguna entrada en `HKCU\...\Run`, ninguna
tarea programada y ningún proceso `cargo`/`rustc`/`Smart Organizer` vivo con
ruta en `%TEMP%`/`C:\dev\so-target`. No se tocó nada de la lista PROTEGIDA
(`src/`, `tests/`, `docs/` salvo lo añadido/movido por la propia tarea,
`assets/`, `scripts/` —solo la ruta por defecto de `measure.ps1`—, `dist/`,
`.git/`, manifiesto, `DESIGN.md`, README —solo enlaces—, datos reales, ni la
Papelera).

## I. Archivos modificados

| Etapa | Commit | Contenido |
| --- | --- | --- |
| 1 (previa) | `bc84079` | `.gitattributes` |
| 1 | `a48892d` | `ESTADO.md`, `docs/rendimiento/` (14 movimientos + índice), enlaces, `CHANGELOG.md`, 2 capturas nuevas, `scripts/measure.ps1` |
| 2 | `67eff81` | `docs/RELEASE-PENDIENTE.md`, `docs/prueba-manual-matriz.md`, `docs/DATOS-PENDIENTES.md` |
| 3 | este cierre | `docs/auditoria/DECISIONES-PENDIENTES.md`, `ESTADO.md`, este informe |

## J. Cómo revertir

- Etapa 1: `git revert a48892d` (vuelve los archivos de rendimiento y
  enlaces) y `git revert bc84079` (quita `.gitattributes`).
- Etapa 2: `git revert 67eff81` (borra los tres documentos nuevos).
- Etapa 3: `git revert <commit-de-cierre>` (documentación de decisiones e
  informe). Global: `git checkout opt-etapa-4` restaura el estado previo.

## K. Evaluación

**Listo para pruebas adicionales.** Verificable: higiene completa sin tocar
contenido, enlaces íntegros, publicación documentada con su error exacto y
`dist/` protegido, matriz manual creada sin inventar resultados y decisiones
con recomendación. No es Candidato a RC todavía: `dist/` sigue sin regenerar
(falta `link.exe`) y la matriz manual está entera en PENDIENTE.
