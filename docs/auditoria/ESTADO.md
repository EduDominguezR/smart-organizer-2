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

## Siguiente tarea exacta

`VISUAL-EXPANSION` — extender el sistema del piloto al resto de pantallas
(ver `PROPUESTA-VISUAL.md` §A) y cerrar con tag `fase-expansion`.
