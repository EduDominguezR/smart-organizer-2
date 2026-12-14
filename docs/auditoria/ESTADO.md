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
- **Aviso de espacio:** disco C: con **1,40 GB libres** (< 3 GB pedidos).
  Compilar con el target ya existente en `%TEMP%\so-target`; liberar espacio
  antes de cualquier compilación desde cero.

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
- Piloto Inicio: `PENDIENTE` (tarea actual, **bloqueada por espacio**, ver abajo).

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

## Siguiente tarea exacta

Parada por la decisión 8 (espacio < 3 GB). Al liberarse espacio en C:,
reanudar `VISUAL-PILOTO` — implementar únicamente la pantalla Inicio con las
decisiones 1–7 de arriba, capturas antes/después en
`docs/auditoria/visual-pilot/`, sin tocar el resto de pantallas ni
`docs/screenshots/`. Al terminar, parar a esperar aprobación de nuevo.
