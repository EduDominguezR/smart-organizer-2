# Informe final — Piloto → Expansión → Rendimiento/calidad → RC

## A. Estado

- Inicial: sesión 2 técnica cerrada, propuesta visual aprobada, disco con
  9,33 GB libres tras la limpieza previa y target fijado en
  `C:\dev\so-target` (`%USERPROFILE%\.cargo\config.toml`).
- Final: piloto de Inicio, expansión al resto, medición RC y documentación de
  Release Candidate completados, con tags `fase-piloto`, `fase-expansion`,
  `fase-s2` y `fase-rc` para revertir por fases.
- Preparación: `git status` limpio al empezar; línea base real **70 pruebas**
  (no 66: la sesión 2 técnica añadió 4), clippy y fmt ya limpios.

## B. Seguridad

- Sin cambios en lógica de archivos, diario, vigilante ni formatos en ninguna
  fase (el `git diff` de cada tag toca solo UI, `i18n.rs`, `DESIGN.md` y
  documentación).
- Hallazgo corregido en la expansión: la entrada lateral personalizada con
  icono había perdido su nombre accesible; restaurado con
  `WidgetInfo::selected` (UIA localiza ahora las cinco pestañas por nombre).
- Heredados reverificados: `settle` con destino ajeno del mismo tamaño se
  acepta como completado (documentado y con prueba) y los reciclados ambiguos
  se muestran como revisión manual sin ocultarlos (prueba y captura de la S2).
- El contraste de texto/accessibilidad es el único hallazgo visual con
  impacto: único par de la app por debajo de umbral era el foco con el morado
  en oscuro (2,52:1); corregido en el piloto (abajo).

## C. Rendimiento

Método: `scripts/measure.ps1` (60 muestras/estado) y `examples/bench.rs`
(4.000 archivos, 6.000 registros), equipo `DESKTOP-9U3MDFQ`, Windows 11.

| Operación | Sesión 2 | RC (antes=después, sin cambios) |
| --- | ---: | ---: |
| Reposo GUI visible | 0,00 % / 97,0 MB | 0,25 % / 96,2 MB |
| Reposo minimizada | 0,00 % / 96,7 MB | 0,00 % / 96,4 MB |
| Bandeja + vigilante | 0,00 % / 109,2 MB | 0,00 % / 109,3 MB |
| Vigilante solo | 0,00 % / 11,1 MB | 0,13 % / 11,1 MB |
| Escaneo 4.000 archivos | 778 ms | 789 ms |
| Plan completo | 950 ms | 949 ms |
| Duplicados (400 pares) | 2.371 ms | 2.393 ms |
| Diario 6.000 registros | 366 ms | 365 ms |

Detalle RC en `docs/rendimiento/rendimiento-rc.md` y su CSV. Las diferencias de centésimas
están dentro del ruido de 1 muestra/segundo; no había regresión que optimizar
y no se añadió ninguna optimización en esta ejecución. Sin repintado continuo
en reposo: ningún temporizador nuevo.

## D. Diseño

Piloto (Inicio): una columna sin carpeta repetida (fuera chips y subtítulo),
título a 22 px, métricas solo de decisión («Pendientes de revisión» y
«Última organización»; fuera «Espacio movido» y «Reglas activas»), franja de
revisión con `surface_alt` existente y Vista previa primaria, actividad
reciente en una línea («N destinos»), fuera la flecha de texto del estado
vacío, iconos por pestaña con `egui::Painter` (1,5 px) y foco con el tono
derivado del acento más borde de 1 px en el botón primario.

Expansión: Historial acota a tres destinos + «+N» con tooltip; la pestaña
avanzada se titula «Reglas especiales» (su contenido real) y su lateral usa el
mismo margen que la navegación principal; Vista previa ya truncaba bien
(verificado sin cambios); bandeja sin superficie propia (menú del sistema).

Contraste medido (`docs/auditoria/contraste/`, 172 pares, script y tabla):
todos los pares de texto de la app ≥4,5:1 en ambos temas y con los cuatro
acentos; foco y borde primario ≥3:1 con el tono derivado. Fallos restantes
solo en colores del concepto no adoptados y en el par informativo
relleno/fondo del morado (2,52:1), cuyo identificador real es ahora el borde
derivado. Descartado del concepto: gris `#777777` para texto, separador
`#606060`, líneas `#343434`/`#555555` como borde, radios 2/3/5/8, `toast`
flotante, transiciones, columna derecha, métricas de relleno y cualquier dato
de ejemplo o etiqueta «Concepto visual».

Capturas reales regeneradas con la compilación final en `docs/screenshots/`
(inicio, vista previa, historial, ajustes, reglas, duplicados y primer
arranque, ES oscuro y EN claro). `bandeja.*.png` no se regeneraron: el menú es
del sistema operativo y su código no cambió; quedan las de la sesión 1.
Evidencia del piloto (antes/después) en `docs/auditoria/visual-pilot/`.

## E. Calidad

- 70 pruebas en verde en cada fase; `fmt --check` limpio;
  `clippy --all-targets -- -D warnings` limpio.
- Sin dependencias nuevas, sin código muerto nuevo (clippy lo cubre) y con los
  tres `expect` justificados de sesiones anteriores intactos.
- ES/EN completos: toda clave nueva («Pendientes de revisión»,
  `destinations_summary`, renombrado de pestaña) está en ambos idiomas y la
  prueba de cobertura de claves pasa.

## F. Distribución

- GUI y CLI compilan en gnu (release en `C:\dev\so-target\release`,
  7.091.200 bytes la GUI medida).
- `build-release.ps1` **falló sin tocar `dist/`**: error exacto
  `error: linker 'link.exe' not found` (msvc sin Build Tools), salida 101.
  Los SHA-256 de `dist/Smart Organizer.exe`
  (`77cf5bb7…b767e`) y `dist/SHA256SUMS.txt` (`32facba3…56b`) son idénticos
  antes y después. El binario publicado sigue siendo el de la sesión 1
  (7.063.040 bytes); un binario gnu no lo sustituye.
- Sin firmar (sin certificado en este entorno, como ya documentaba el script).

## G. Archivos modificados

- Piloto: `src/ui/inicio.rs`, `src/ui/widgets.rs` (iconos y nombre accesible),
  `src/ui/mod.rs` (lateral), `src/ui/theme.rs` (foco derivado), `src/i18n.rs`,
  `src/ui/ajustes.rs` (llamada), `DESIGN.md`, contraste y evidencia
  `visual-pilot/`. Commit `1ef28a2`, tag `fase-piloto`.
- Expansión: `src/ui/historial.rs`, `src/ui/organizar.rs`, `src/ui/ajustes.rs`,
  `DESIGN.md`, `ESTADO.md`. Commit `1217503`, tag `fase-expansion`.
- Rendimiento/calidad: `docs/rendimiento/rendimiento-rc.md` + CSV de muestras, `ESTADO.md`.
  Commit `1138c5e`, tag `fase-s2`.
- RC: `README.es.md`, `README.md`, `docs/rendimiento.md`,
  `docs/checklist-pruebas.md`, `docs/screenshots/*`, este informe y `ESTADO.md`.

## H. Decisiones diferidas y pendientes

- `Ctrl+Z` global sigue ignorando lotes solo-papelera (Historial sí los
  deshace): unificarlo es decisión de comportamiento, no visual.
- Nombres de grupo por defecto sin traducir (son carpetas reales en disco).
- La revisión por reciclados ambiguos no se persiste en el diario; se anuncia
  al deshacer y se repite al reintentar el lote.
- Publicación en `dist/`: pendiente de Build Tools (`link.exe`) o de publicar
  la compilación gnu verificada. TODO de LICENSE, titular, URL pública y
  contacto se mantienen sin inventar datos.
- Pruebas manuales no ejecutadas (procedimiento en cada caso): Windows 10,
  OneDrive real con marcadores sin descargar, escalado 100/150 % y foco por
  teclado con Tab manual + Narrador (el nombre accesible está restaurado y
  verificado por UIA, pero el recorrido con teclado no se hizo a mano),
  usuario sin privilegios y equipo sin aceleración gráfica. Las capturas de
  bandeja no se regeneraron (menú del SO, código intacto).

## I. Evaluación

**Listo para pruebas adicionales; no Candidato a RC todavía.** Verificable:
70/70 pruebas, fmt/clippy limpios, GUI/CLI gnu compilan, idiomas completos,
contraste ≥ umbrales en texto y foco, identidad conservada con mejoras
medidas en pantalla, capturas y docs reales. Bloquea el RC formal: no existe
binario msvc de publicación (falta `link.exe`; `dist/` sigue en la versión de
la sesión 1), las capturas de bandeja son antiguas y la matriz manual
(Windows 10, OneDrive real, 100/150 %, teclado/Narrador a mano) está
identificada pero sin ejecutar.

## J. Cómo revertir

`git revert <commit-de-la-fase>` para cambios puntuales, o
`git checkout fase-piloto|fase-expansion|fase-s2|fase-rc` para situarse en el
estado de cada fase. Los tags son locales al repo; no se publicó nada remoto.

## K. Disco

- Entrada: 9,33 GB libres (tras la limpieza de la sesión anterior, que dejó
  el target en `C:\dev\so-target`). Modo ENTRADA no borró nada (≥3 GB).
- Salida (limpieza SALIDA): residuos temporales de esta ejecución en
  `%TEMP%` (`so-pilot-*`, `so-exp*`, `so-rc-*`, `so-first-*`, `so-smoke2`,
  `so-rc-msvc`), ~120 MB, y el `debug\incremental` solo si el libre bajó de
  5 GB (no hizo falta). Espacio final y desglose: ver la respuesta de cierre
  de esta ejecución y el registro en `docs/auditoria/ESTADO.md`.
- Conservado intacto (lista PROTEGIDA): `src/`, `tests/`, `docs/` (incluidas
  capturas, mediciones y CSV como evidencia), `assets/`, `scripts/`, `dist/`,
  `.git/`, `Cargo.toml`, `Cargo.lock`, `build.rs`, `build-release.ps1`,
  `DESIGN.md`, README, datos reales de la app y la Papelera. Ningún elemento
  protegido se tocó: los únicos borrados fuera del repo fueron residuos
  temporales propios en `%TEMP%` y artefactos `target/` regenerables.
