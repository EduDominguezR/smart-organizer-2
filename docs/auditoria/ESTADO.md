# ESTADO — Smart Organizer

Actualizado al terminar `VISUAL-PROPUESTA` (esta sesión). La siguiente tarea
exacta está al final. No sustituye a `docs/informe-sesion-1.md`/`-2.md`: es el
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

- Propuesta visual: `PENDIENTE`
- Piloto Inicio: `PENDIENTE`

## Siguiente tarea exacta

`VISUAL-PILOTO` — solo con la propuesta aprobada: implementar únicamente la
pantalla Inicio, con capturas antes/después en
`docs/auditoria/visual-pilot/`, sin tocar el resto de pantallas ni
`docs/screenshots/`. Al terminar, parar a esperar aprobación de nuevo.
