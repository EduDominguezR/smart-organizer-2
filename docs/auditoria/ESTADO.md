# ESTADO — Smart Organizer

Actualizado al arrancar el piloto: propuesta aprobada con decisiones y
parada por espacio (decisión 8). La siguiente tarea exacta está al final. No sustituye a `docs/informe-sesion-1.md`/`-2.md`: es el
estado vivo.

## Hecho

- S1 Seguridad: diario con recuperación, vigilante supervisado, duplicados que
  no destruyen la última copia (`docs/informe-sesion-1.md`).
- S2 Rendimiento/calidad (Fases 3–8): escaneo optimizado medido, interfaz
  corregida en pantalla, rutas largas, diario robusto ante cortes sin salto
  final, docs con cifras reales (`docs/informe-sesion-2.md`).
- `VISUAL-PROPUESTA`: esta carpeta — `PROPUESTA-VISUAL.md` (diagnóstico A,
  sistema B, cambios C, contraste D, compatibilidad E) y `contraste/`
  (script Python + `resultado.md`, 156 pares). Sin tocar código.
- Referencia visual guardada intacta en
  `docs/references/smart-organizer-concept.html`
  (SHA-256 `2362004e…f9bb`, idéntica al adjunto de `Downloads`).

## Línea base verificada (hoy)

- Pruebas: **70 en verde** (gnu, `CARGO_TARGET_DIR` fuera de OneDrive).
  `fmt --check` y `clippy --all-targets -- -D warnings` limpios en la S2.
- `dist/` es el binario de la S1 (7.063.040 B); `build-release.ps1` no puede
  regenerarlo aquí (falta `link.exe`, msvc). Hashes verificados intactos.
- **Aviso de espacio (resuelto):** la limpieza de disco de la sesión anterior
  dejó 9,33 GB libres y fijó el target en `C:\dev\so-target` vía
  `%USERPROFILE%\.cargo\config.toml`. El bloqueo de la decisión 8 quedó sin
  efecto; el piloto se ejecutó completo.

## Hallazgos que hereda el piloto

1. Contraste: único fallo de la app actual — relleno morado en oscuro como
   foco/borde (2,52:1 < 3:1). Corrección propuesta: anillo con el acento
   derivado. El `#777777`/`#343434`/`#555555`/`#606060` del concepto no
   cumplen y no se adoptan.
2. `DESIGN.md` desactualizado en 3 puntos (tabla de acentos solo azul,
   anillo de foco fijo, tamaño de ventana). Corregirlos al aprobar el piloto.
3. Inicio repite carpeta/vigilante en varias zonas y el concepto repite lo
   mismo; el piloto aplica la regla «una fuente de verdad por dato», sin
   «espacio movido acumulado» ni columna derecha por obligación.
4. Datos de ejemplo del concepto (24 archivos, 576 KB, «Concepto visual»)
   prohibidos en la app: todo dato saldrá del estado real.

## Aprobaciones

- Propuesta visual: `APROBADA` (con decisiones del dueño, abajo).
- Piloto Inicio: `APROBADA` (ejecutado en esta sesión; ver autocomprobación).

Decisiones del dueño para el piloto (sustituyen los «opcional» de la propuesta):

1. Iconos por pestaña en el lateral: sí, con `egui::Painter` (trazo 1,5 px).
2. Columna derecha de Inicio: eliminar. Una sola columna.
3. Franja «Preparado para revisar»: sí, con tokens de superficie existentes
   (sin azul nuevo) y «Vista previa» como acción primaria.
4. Métricas: solo pendientes de revisión y última organización. Sin espacio
   movido ni «reglas activas».
5. Foco: corrección D.2 (anillo con el acento derivado) en esta fase.
6. Corregir en `DESIGN.md` las 3 discrepancias, con registro de cambios.
7. Nombres del lateral: proponer en el piloto; cambiarlos solo si no rompen
   otras pantallas; si dependen de la expansión, documentarlo.
8. **Antes de compilar: si hay menos de 3 GB libres, parar y avisar.**

### Bloqueo al arrancar el piloto (decisión 8)

Al comprobar el espacio antes de compilar: **1,39 GB libres** en C:
(< 3 GB). Según la decisión 8, el piloto se detiene aquí sin compilar.

Lo que ocupa nuestro rastro en `%TEMP%`: `so-target` 6,22 GB (caché de
compilación gnu), `so-target-msvc` 49 MB (intento fallido de la S2) y unos
50 MB en carpetas de prueba `so-*`. Nada se borró sin orden del dueño.
Para desbloquear hacen falta ~1,7 GB más libres en C: — por ejemplo liberar
ficheros propios o autorizar borrar `so-target` asumiendo una reconstrucción
completa (y ajustada de espacio) en el siguiente arranque.

## Autocomprobación — Piloto Inicio (2026-12-14)

- 70 pruebas pasan (más 0 nuevas en el piloto); `fmt --check` y
  `clippy -D warnings` limpios. Evidencia: salida de esta sesión.
- Sin cambios en lógica de archivos, diario, vigilante ni formatos
  (`git diff` del piloto: solo UI, `i18n.rs`, `DESIGN.md`, docs).
- Sin datos de ejemplo ni elementos prohibidos del concepto en la app.
- Sin información repetida en Inicio: fuera chips de carpeta y subtítulo con
  la última organización (ahora métrica única en su tarjeta).
- Textos nuevos ES/EN: `PendingReview` y `destinations_summary` (la prueba de
  cobertura de claves pasa).
- Contraste regenerado (172 pares): texto ≥4,5:1 en todos los pares de la app;
  foco y borde primario ≥3:1 con el tono derivado. Fallos restantes: solo
  colores del concepto no adoptados y el par informativo relleno/fondo.
- Foco por teclado: anillo de 2 px con `palette.focus` en `nav_entry` y
  controles existentes; verificación visual por Tab manual pendiente (S3).
- `DESIGN.md` coincide con el código tras las 3 correcciones registradas.
- Sin repintado continuo en reposo: no se añadió ningún temporizador.
- Espacio libre tras el piloto: 8,00 GB (antes 9,33 GB; limpieza de fase no
  necesaria al superar 6 GB).

## Autocomprobación — Expansión visual (2026-12-14)

- 70 pruebas pasan; `fmt --check` y `clippy -D warnings` limpios.
- Sin cambios en lógica de archivos, diario, vigilante ni formatos.
- Sin datos de ejemplo ni elementos prohibidos; textos nuevos: ninguno en
  esta fase salvo el renombrado de pestaña (misma clave, ES/EN actualizados).
- Sin información repetida: Historial acota destinos a 3 + «+N» con tooltip;
  la pestaña avanzada se titula «Reglas especiales» como su contenido.
- Contraste: sin pares nuevos; el anillo de foco derivado y el borde primario
  se aplican a todas las pantallas (tabla de la fase piloto sigue vigente).
- Foco/accesibilidad: detectado al capturar que la entrada lateral con icono
  perdía el nombre accesible; corregido con `WidgetInfo::selected`
  (UIA encuentra ahora Inicio/Vista previa/Historial/Reglas especiales/
  Ajustes por nombre).
- Verificado en GUI real: Historial con lote de 5 destinos («+2»), Vista
  previa (ya truncaba con tooltip, sin cambios), Reglas especiales y lateral
  principal. Bandeja: menú del sistema operativo, sin superficie visual
  propia que cambiar.
- `DESIGN.md` actualizado con el registro de la expansión.
- Espacio libre al cerrar la fase: registrado en el commit (objetivo > 6 GB
  para no borrar el incremental).

## Autocomprobación — Rendimiento/calidad (2026-12-14)

- 70 pruebas pasan; `fmt --check` y `clippy -D warnings` limpios.
- Sin cambios de lógica en esta fase (solo medición y documentación).
- Banco de carga (release, 4.000 archivos): escaneo 789 ms, plan 949 ms,
  duplicados 2.393 ms, diario 6.000 registros 365 ms — sin regresión frente a
  la sesión 2 (778/950/2.371/366 ms); no se optimizó nada más por falta de
  evidencia.
- Reposo RC (`docs/rendimiento/rendimiento-rc.md`, `measure.ps1`): visible 0,25 % de
  media (máx. 1 %), minimizada 0 %, bandeja+vigilante 0 %, vigilante 0,13 %;
  memorias 96,2/96,4/109,3/11,1 MB.
- Heredadas verificadas por nombre: `same_size_foreign_destination_is_accepted_as_completed`
  y `ambiguous_trash_names_are_reported_for_manual_review` pasan; CLI
  organiza y deshace con el binario RC.
- Compatibilidad ejercida: rutas largas, portable, oscuro/claro, texto
  grande, siempre en esta máquina (Windows 11). Pendiente con procedimiento:
  Windows 10, OneDrive real, sin aceleración gráfica (sesión 3 manual).
- Calidad: auditoría de pánicos sin cambios (3 `expect` justificados de la
  S2); clippy sin avisos; sin código muerto nuevo.
- Contraste y `DESIGN.md`: vigentes desde el piloto (sin pares nuevos).
- Espacio libre al cerrar: ver commit; limpieza de fase solo del
  `debug\incremental` si bajó de 6 GB.

## Autocomprobación — RC (2026-12-14)

- 70 pruebas pasan; `fmt --check` y `clippy -D warnings` limpios; release gnu
  compilado (7.091.200 bytes medidos).
- `build-release.ps1` falla con `error: linker 'link.exe' not found`
  (salida 101); `dist/` intacto, hashes idénticos antes/después.
- Capturas reales regeneradas (6 pantallas × ES oscuro/EN claro + primer
  arranque); bandeja no regenerada (menú del SO, código intacto).
- Contraste vigente: texto ≥4,5:1, foco/borde ≥3:1 (172 pares).
- Evaluación: **Listo para pruebas adicionales** (no RC: sin binario msvc ni
  matriz manual completa). Detalle en `docs/informe-final.md`.
- Limpieza SALIDA ejecutada al cerrar: residuos `%TEMP%` de esta ejecución
  borrados; proyecto sano tras la limpieza (git limpio, fmt y test).

## Autocomprobación — Optimización Etapa 1+2 (2026-12-14)

- Inventario en `docs/auditoria/OPTIMIZACION-INVENTARIO.md` (D1–D3, M1–M4,
  C1–C4, R1–R4) antes de tocar código. Commit `92310e2`.
- 70 pruebas pasan tras cada commit; `fmt --check` y `clippy -D warnings`
  limpios. Commits: muertos (`0ace1d0`, −31 líneas) y `folder_name`
  (`d72ecec`, −9 neto).
- Sin cambios de comportamiento: las eliminaciones eran símbolos sin usos
  (búsqueda en todo el repo, 0 referencias fuera de la definición) y
  `folder_name` es la misma expresión en un solo sitio.
- Sin dependencias nuevas ni retiradas (las 18 tienen uso demostrado).
- Espacio libre al cerrar la Etapa 2: >7 GB (sin limpieza de fase).

## Autocomprobación — Optimización Etapa 3 (2026-12-14)

- 70 pruebas pasan; `fmt --check` y `clippy -D warnings` limpios.
- Mediciones con el mismo método (`docs/rendimiento/rendimiento-opt.md`,
  `scripts/measure.ps1`, banco release): escaneo 787 ms, plan 957 ms,
  duplicados 2.338 ms, diario 368 ms; reposo 0 % en los cuatro estados,
  memorias 96,4/96,3/109,3/11,1 MB. Todo dentro del ruido frente a la Fase C
  (789/949/2.393/365 ms; RC visible 0,25 %) y la S2.
- Ninguna optimización de velocidad aplicada: el único candidato claro
  (reusar el hash parcial en archivos ≤64 KiB, `duplicates.rs`) costaría
  microsegundos por archivo en el banco y no es medible; por la regla
  «sin medición no hay optimización» queda diferido a la Etapa 4.
- Binario release: 7.090.688 bytes (−512 frente a RC por el código muerto).
- Espacio libre al cerrar: >7 GB (sin limpieza de fase).

## Autocomprobación — Optimización Etapa 4 (2026-12-14)

- Sin cambios de código en esta etapa: los candidatos de riesgo medio/alto
  (`journal::undo` 228 líneas, `reglas::groups` 346, `duplicados::show` 222,
  reusar hash parcial en `duplicates.rs`) quedan **diferidos** con propuesta
  en `docs/informe-optimizacion.md` §H. Motivo común: tocarlos sin beneficio
  medible para el usuario arriesga regresiones en rutas críticas o sin
  red de pruebas de UI; las pruebas existentes de `journal` cubren el
  comportamiento pero no justifican por sí solas el refactor.
- 70 pruebas pasan; `fmt --check` y `clippy -D warnings` limpios (sin cambios
  desde la Etapa 3).
- Espacio libre al cerrar: >7 GB; limpieza SALIDA al terminar el informe.

## Autocomprobación — Mejoras Etapa 1: higiene (2026-12-14)

- `.gitattributes` añadido y renormalizado en commit aislado (`bc84079`):
  `git diff --cached --ignore-cr-at-eol` vacío salvo el propio archivo
  (ningún contenido cambió).
- `ESTADO.md`: un solo encabezado «Siguiente tarea exacta» (antes 3
  repetidos), historial de autocomprobaciones intacto.
- Los 14 `docs/rendimiento-*` viven en `docs/rendimiento/` con índice
  `README.md` (vigente: `rendimiento-opt`); enlaces actualizados en README,
  informes, checklist, `ESTADO.md` y destino por defecto de
  `scripts/measure.ps1`. Ninguna medición eliminada.
- `CHANGELOG.md` creado solo con hechos de `git log`/tags; versión 0.1.0 sin
  publicar. Enlaces internos: 60 comprobados, 0 rotos (capturadas las dos
  pantallas que faltaban: `inicio-vacio.es.png`, `ajustes-apariencia.es.png`).
- 70 pruebas pasan (sin cambios de código en esta etapa); `fmt --check` OK.
- Espacio libre al cerrar: 7,94 GB; RAM libre registrada al inicio:
  6.399 MB de 16.113 MB.

## Autocomprobación — Mejoras Etapa 2: publicación y matriz (2026-12-14)

- `build-release.ps1`: **falla** con `error: linker 'link.exe' not found`,
  salida 101; hashes de `dist/` idénticos antes/después
  (`77cf5bb7…`, `8e31eee2…`, `32facba3…`); sin `target/` en el repo.
- `docs/RELEASE-PENDIENTE.md` con pasos exactos (Build Tools → script →
  hashes → prueba de exe) y aviso de desfase de `dist/`.
- `docs/prueba-manual-matriz.md`: 17 escenarios, todos `PENDIENTE`, con
  pasos y esperado; procedimiento de captura de bandeja incluido.
- `docs/DATOS-PENDIENTES.md`: TODO localizados por línea en ambos README más
  firma y titular de `LegalCopyright`.
- 70 pruebas pasan; `fmt --check` OK; sin cambios de código en esta etapa.
- Espacio libre al cerrar: ≥7,9 GB; sin procesos propios vivos (verificado
  por ruta al cerrar la ejecución completa).

## Autocomprobación — Mejoras Etapa 3 y cierre v6 (2026-12-14)

- `docs/auditoria/DECISIONES-PENDIENTES.md` creado (a–e) sin implementar
  ninguna; refactors de `reglas::groups`/`duplicados::show` diferidos (sin
  equivalencia píxel a píxel demostrable) y `journal::undo` intacto.
- 70 pruebas pasan; `fmt --check` y `clippy -D warnings` limpios; sin cambios
  en `dist/`, textos, `DESIGN.md` ni dependencias. Enlaces: 60/60 válidos.
- Disco: 7,97 GB inicial → 7,97 GB final. RAM libre: 6.399 → 6.378 MB
  (varianza normal). Procesos propios cerrados al terminar: ninguno vivo
  (comprobado por ruta en `%TEMP%`/`C:\dev\so-target` y `cargo`/`rustc`).
  Residuos buscados: sin entradas en `HKCU\...\Run` ni tareas programadas.
- Informe de cierre: `docs/informe-mejoras.md`. Evaluación: listo para
  pruebas adicionales (no RC: `dist/` sin regenerar y matriz manual
  pendiente).

## Autocomprobación — Refinamiento v3 (2026-12-14)

- 70 pruebas pasan; `fmt --check` y `clippy -D warnings` limpios.
- Visual: barra superior sin marca repetida, jerarquía contextual verificada
  por captura (antes/después en `docs/auditoria/visual-final/`), secciones
  abiertas en Inicio. Sin elementos prohibidos ni cambios de tokens salvo el
  registro en `DESIGN.md`.
- Memoria: canal del vigilante acotado (64) con `try_send`; Historial e
  Inicio ya no clonan colecciones por frame. Privada medida antes→después:
  GUI 45,2→45,0 MB, vigilante 2,2→2,2 MB; sin crecimiento acumulativo.
- Seguridad: `settle`, destino único, copia verificada y instancia única
  intactos (70 pruebas, incluida recuperación del diario).
- `dist/` auditado: 5 archivos, sin artefactos de prueba. `build-release.ps1`
  sale 101 (`link.exe`) sin tocarlo; después se copiaron los binarios gnu
  verificados de esta ejecución por orden del usuario y se regeneraron las
  sumas (verificadas las cuatro).
- RAM libre: 6.399 MB al entrar en v6 → 4.464 MB al entrar en v3 (sistema
  cargado) → medida al cerrar en la tabla de la ejecución. Sin procesos
  propios vivos (verificado por ruta).
- Evaluación v3: listo para pruebas adicionales. Pendiente: publicación msvc
  firmada y matriz manual completa.

## Autocomprobación — V4 cierre de publicación (2026-12-14)

- MSVC diagnosticado: sin `link.exe`/`cl.exe`/`signtool.exe`, sin Visual
  Studio/SDK (vswhere ausente); `build-release.ps1` sale 101 sin tocar
  `dist/` (hash idéntico). Firma: `NotSigned`, sin certificados en los
  almacenes. Ambos bloqueos externos documentados en
  `docs/RELEASE-PENDIENTE.md`.
- Matriz ejecutada donde el entorno permite: flujo GUI/CLI, rutas largas,
  solo lectura por ACL, instancia única, copia con cierre forzado, Narrador
  por UIA y detección OneDrive en seco — todo APROBADO con evidencia en
  `docs/prueba-manual-matriz.md`. Pendiente: Windows 10, escalado 100/150 %,
  movimiento real en OneDrive, teclado a mano, pocos recursos, sin
  aceleración gráfica e inicio automático.
- Bandeja: comportamiento verificado (vive oculta con su vigilante); la
  captura del menú no fue posible con el dock personalizado del equipo —
  procedimiento en la matriz.
- 70/70 pruebas; fmt/clippy limpios; sin cambios de código en V4 salvo
  documentación. Memoria v4 repetida: privada GUI 45,8 MB, vigilante 2,2 MB.
- `dist/`: 5 archivos, hashes verificados; binarios gnu actuales (los de la
  orden del usuario en la entrega anterior), sin firmar.
- Informe: `docs/informe-v4.md`. Clasificación: CANDIDATO DE PUBLICACIÓN —
  REQUIERE PRUEBAS ADICIONALES.

## Autocomprobación — V4.1 validación completa (2026-12-14)

- MSVC re-diagnosticado: sin `link.exe`/`cl.exe`/`signtool.exe`, sin Visual
  Studio/SDK ni `vswhere` (confirmado también en registro de desinstalados);
  firma `NotSigned` y 0 certificados. Bloqueos externos, sin instalar nada.
- Matriz: APROBADO además en V4.1 — OneDrive real (movimiento sin descargar
  el archivo `U`), teclado completo por UIA (Tab/Shift+Tab/Enter) y recursos
  limitados por afinidad (2.000 archivos, 2,7 s, pico 5,9 MB). Pendiente:
  Windows 10, 100/150 % (override DPI sin efecto, retirado), raíz del sistema,
  inicio automático, sin aceleración gráfica y captura de bandeja (dock
  personalizado; comportamiento sí verificado).
- Memoria v4 repetida: privada GUI 45,8 MB, vigilante 2,2 MB (2ª pasada).
- 70/70 pruebas; fmt/clippy limpios; sin cambios de código salvo
  `scripts/measure.ps1` (medición) heredado de v3. `dist/` intacto y con
  hashes coincidentes con la compilación en `C:\dev\so-target\release`.
- Informe: `docs/informe-v4.1.md`. Clasificación sin cambios: CANDIDATO —
  REQUIERE PRUEBAS ADICIONALES.

## Siguiente tarea exacta

Etapa 3 de mejoras v6 — Decisiones de producto y mantenibilidad:
`docs/auditoria/DECISIONES-PENDIENTES.md` (a–e) y refactors solo con
equivalencia demostrada. Cierre anterior: publicación pendiente documentada
y matriz manual en `PENDIENTE`.

Ejecución V4 cerrada (`docs/informe-v4.md`): candidato de publicación.
Siguiente paso humano: instalar Build Tools (requisito en
`docs/RELEASE-PENDIENTE.md`), regenerar y firmar si se decide, y ejecutar el
resto de `docs/prueba-manual-matriz.md` (Windows 10, 100/150 %, OneDrive con
movimiento, teclado/Narrador a oído).

Ejecución V4.1 cerrada (`docs/informe-v4.1.md`): candidato de publicación.
Siguiente paso humano: instalar Build Tools con C++ x64 + SDK, aportar
certificado y datos de `DATOS-PENDIENTES.md`, y ejecutar la matriz pendiente
(Windows 10, escalado 100/150 %, inicio automático, captura de bandeja).
