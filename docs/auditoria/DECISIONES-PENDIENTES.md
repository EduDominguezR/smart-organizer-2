# Decisiones pendientes de producto y mantenibilidad

Clasificación V4.1 (2026-12-14): ninguna se implementó (congelamiento de
alcance). Estado de cada una tras revisar requisitos y código:
(a) requiere decisión del propietario; (b) requiere decisión del propietario
(definir el cierre de la revisión); (c) requiere decisión del propietario
(etiqueta visible sí/no); (d) bloqueada por dependencia externa (certificado
y `signtool` ausentes); (e) bloqueada por dependencia externa (repo público
pendiente en `DATOS-PENDIENTES.md`). Detalle por decisión abajo.

Sin implementar en esta ejecución (instrucción expresa para a–c). Para cada
decisión: comportamiento actual (verificado en código), problema, dos
opciones con riesgos, recomendación y pruebas a añadir antes de implementarla.

## a) `Ctrl+Z` global vs lotes solo-papelera

- **Actual:** `Ctrl+Z`, el botón Deshacer y `smart-organizer-cli --undo-last`
  buscan el último lote con `files > trashed`
  (`src/ui/mod.rs:1020`, `organize::undo_last`): un lote que solo envió
  duplicados a la papelera se salta en silencio. Desde Historial sí se puede
  deshacer ese mismo lote («Deshacer este lote»).
- **Problema:** dos caminos para lo mismo con resultados distintos; quien
  deshace desde el teclado puede creer que ya no hay nada que deshacer.
- **Opción 1 — Unificar:** que el deshacer global acepte también lotes
  solo-papelera. Riesgo: deshacer papelera restaura archivos que la persona
  puede haber ya recuperado a mano de la papelera del sistema; hoy el código
  ya protege contra destinos ocupados sin sobrescribir, así que el riesgo es
  de sorpresa, no de pérdida. Botón siempre visible con lotes de papelera.
- **Opción 2 — Avisar:** mantener el filtro pero mostrar un aviso («el último
  lote solo fue a la papelera; está en Historial»). Riesgo: mínimo técnico;
  sigue habiendo dos rutas mentales distintas.
- **Recomendación:** opción 2 a corto plazo (es honesta sin cambiar el gesto
  histórico) y valorar la 1 con la matriz manual #17 ejecutada.
- **Pruebas a añadir antes:** UI/teclado: lote solo-papelera + `Ctrl+Z` →
  aviso visible; CLI `--undo-last` con solo-papelera → mismo contrato que se
  decida; lote mixto sigue deshaciéndose igual.

## b) Revisión por reciclados ambiguos sin persistir en el diario

- **Actual:** al deshacer papelera con nombres ambiguos (mismo nombre base,
  distinta extensión), `UndoReport.review`/`review_paths` los anuncia en el
  aviso de esa sesión. No se escribe ningún registro: al reabrir, Historial
  muestra el lote como papelera normal y la revisión solo reaparece si se
  reintenta deshacer el lote.
- **Problema:** cerrar el aviso «perdona» la revisión; el lote no queda
  marcado como pendiente de decidir.
- **Impacto en el formato si se persiste:** se añadirían registros
  `state:"review"` ya existentes en el enum (mismo JSON Lines, sin migración:
  las versiones viejas ya saben contarlos en `batch_summaries` y el CSV de
  exportación ganaría esas filas). El riesgo no es de formato sino semántico:
  un lote pasaría a mostrar «N para revisar» para siempre hasta que alguien
  restaure o limpie, y `settle` no debe reescribirlos (no son `pending`).
- **Opción 1 — Persistir:** anexar un registro `review` por archivo ambiguo
  al deshacer. Riesgo: Historial acumula revisiones que nadie resuelve; hay
  que decidir cuándo desaparecen (¿al restaurar a mano? el diario no lo
  detecta solo).
- **Opción 2 — No persistir (actual):** el aviso inmediato con rutas + la
  posibilidad de reintentar desde Historial. Riesgo: perder el aviso si se
  cierra sin leer.
- **Recomendación:** opción 1 solo si se define antes la regla de cierre de
  la revisión (p. ej. al deshacer con éxito posterior o al expirar el lote);
  sin esa regla, la 2 es más honesta.
- **Pruebas a añadir antes:** deshacer ambiguo → diario con registros
  `review` y resumen de lote correcto; recarga del diario sin reescritura;
  exportación CSV coherente; lote ya revisado no se duplica al reintentar.

## c) Nombres de grupo por defecto sin traducir

- **Actual:** las categorías por defecto se llaman `Documentos`, `Programas`,
  `Comprimidos`, `Imágenes`, `Música`… en ambos idiomas (son también los
  nombres de carpeta destino en disco). La categoría ya separa `name`
  (visible) de `folder` (disco).
- **Problema:** en la interfaz en inglés se leen carpetas en español, aunque
  eso describe la realidad del disco en equipos hispanos.
- **Opción 1 — Traducir solo la etiqueta visible** de las categorías de
  fábrica (por identidad de `folder`), sin tocar carpetas. Riesgo: una
  categoría creada por la persona llamada «Documentos» se traduciría también;
  hay que acotarlo a las de fábrica por nombre+folder exactos.
- **Opción 2 — No traducir (actual):** lo que se ve es lo que hay en disco.
  Riesgo: fricción en inglés, nula en español.
- **Recomendación:** opción 1 acotada a fábrica, porque `name` y `folder` ya
  están separados en el modelo; nunca renombrar carpetas existentes.
- **Pruebas a añadir antes:** configuración por defecto en EN muestra
  etiquetas en inglés con carpetas intactas; una categoría de usuario llamada
  «Documentos» no se traduce; la migración de configuraciones viejas no
  altera nombres.

## d) Firma de código y aviso de SmartScreen

- **Actual:** `build-release.ps1` firma solo si hay `signtool` y variables
  `SIGN_CERT_*`; sin certificado publica sin firmar con aviso. El binario gnu
  de desarrollo no se distribuye.
- **Problema:** un `.exe` sin firmar de un editor desconocido dispara
  SmartScreen («Windows protegió tu PC») en el primer arranque de cada
  usuario; en la práctica es el mayor abandono de instalación en Windows.
- **Opción 1 — Certificado OV/EV:** OV con reputación acumulada; EV da
  reputación inmediata pero exige hardware/token y coste anual. Riesgo:
  coste y gestión de la clave privada.
- **Opción 2 — Sin firmar + instrucciones:** documentar «Más información →
  Ejecutar de todas formas» en la descarga. Riesgo: fricción permanente y
  apariencia de software no confiable.
- **Recomendación:** publicar primero sin firmar (`RELEASE-PENDIENTE.md`) y
  firmar cuando haya usuarios reales; el script ya está preparado.
- **Pruebas a añadir antes:** tras firmar, `signtool verify` limpio y
  descarga sin aviso en un Windows 10/11 limpio (matriz #2).

## e) CI opcional en `windows-latest`

- **Actual:** no hay CI; toda la verificación (70 pruebas, fmt, clippy) se
  hace en local con la toolchain gnu porque msvc no enlaza en este equipo.
- **Problema:** sin CI, un commit futuro puede romper la compilación msvc
  (la de publicación) sin que nadie lo vea hasta intentar publicar.
- **Opción 1 — GitHub Actions mínimo:** un workflow que en `windows-latest`
  ejecute `cargo fmt --check`, `clippy -D warnings` y `cargo test` con msvc
  (y opcionalmente gnu), sin publicar artefactos. Riesgo: minutos de runner
  y ruido de mantenimiento del YAML; requiere repo público (ver
  `DATOS-PENDIENTES.md`).
- **Opción 2 — Sin CI:** seguir verificando en local. Riesgo: regresiones
  msvc invisibles.
- **Recomendación:** opción 1 mínima en cuanto el repo sea público; es el
  único sitio donde `link.exe` existe hoy para nosotros.
- **Pruebas a añadir antes:** ninguna de código; validar que el workflow
  pasa en verde y que `build-release.ps1` al menos compila en el runner
  (sin publicar artefactos hasta tener decisión de firma, apartado d).
