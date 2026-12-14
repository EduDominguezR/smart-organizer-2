# Informe v3 — Refinamiento, memoria, seguridad y distribución

## 1. Evaluación general

**Requiere pruebas adicionales** (no Release Candidate formal): el código
está verificado (70/70, fmt/clippy limpios, GUI+CLI gnu compilan y se
ejercitaron), `dist/` contiene la compilación gnu actual verificada por
orden del usuario, pero la publicación msvc sigue sin poder generarse aquí
(falta `link.exe`) y la matriz manual está entera en PENDIENTE.

## 2. Cambios visuales

- Barra superior sin nombre ni versión repetidos (ya están en la barra del
  sistema); la carpeta activa ocupa la izquierda.
- Jerarquía contextual: «Organizar ahora» solo se destaca tras revisar el
  lote en Vista previa (`reviewed_batch`); «Añadir carpeta» pasa a secundaria
  en Inicio. «Vista previa» sigue siendo la primaria de la franja.
- Inicio con secciones abiertas (métricas, actividad reciente y gráfico con
  divisores) en vez de tarjetas para todo; la tarjeta de control del
  vigilante y la franja de revisión se conservan por su función.
- Iconografía verificada consistente (pestañas 18 px con `Painter`, carpeta y
  acciones existentes); sin librería nueva. Registro en `DESIGN.md`.

## 3. Comparación de capturas

En `docs/auditoria/visual-final/`: antes (RC) y después (v3) de Inicio,
incluida la vuelta desde Vista previa que activa el destacado de
«Organizar ahora». Evaluación por pantalla en `evaluacion.md` de esa carpeta.

## 4. Correcciones de seguridad

Ninguna nueva: la auditoría de invariantes (destino único sin sobrescribir
vía `unique_path`, copia verificada antes de borrar el origen, archivos
bloqueados detectados, `settle` a revisión ante origen+destino, instancia
única) sigue intacta y cubierta por las 70 pruebas. Sin cambios en formato
de diario ni de configuración.

## 5. Optimización de RAM

- **Vigilante acotado:** el canal de eventos pasa de `mpsc::channel`
  (ilimitado) a `sync_channel(64)` con `try_send` en todos los envíos: una
  ráfaga durante una pasada larga ya no puede acumular memoria sin límite;
  descartar un aviso es seguro porque tras la pasada se comprueba qué llegó
  (`drain_after`). Sin cambios de comportamiento observable.
- **Historial sin clon por frame:** la lista de lotes ya no se clona en cada
  frame (índices + identificador al pulsar «Deshacer este lote»).
- **Inicio sin clon por frame:** la actividad reciente itera referencias en
  vez de clonar los 5 lotes.
- El resto de estructuras ya era correcto y medido: hashes por bloques con
  buffer reutilizado de 64 KiB (`duplicates`), copia verificada con buffer
  de 512 KiB liberado por archivo (`mover`), resultados de escaneo y plan
  sustituidos (no acumulados) entre operaciones. Sin `shrink_to_fit`
  indiscriminado: no había evidencia de retenciones que lo justificaran.

## 6. Mediciones de CPU

Reposo (`docs/rendimiento/rendimiento-v3-antes.md` → `-final.md`, mismo
método): visible 0,22 %→0,00 %, minimizada 0,12 %→0,02 %,
bandeja+vigilante 0,52 %→0,05 %, vigilante solo 0 %→0 %. Banco de carga:
escaneo 789→818 ms, plan 949→998 ms, duplicados 2.393→2.362 ms, diario
365→361 ms (ruido entre pasadas ±5 %).

## 7. Memoria privada y Working Set

| Estado | Privada antes | Privada después | Working Set antes → después |
| --- | ---: | ---: | ---: |
| GUI visible | 45,2 MB | 45,0 MB | 100,4 → 96,3 MB |
| GUI minimizada | 45,4 MB | 45,0 MB | 96,7 → 96,3 MB |
| Bandeja + vigilante | 48,0 MB | 47,8 MB | 109,1 → 109,0 MB |
| Vigilante solo | 2,2 MB | 2,2 MB | 11,1 → 11,0 MB |

Sin crecimiento acumulativo observable y sin trucos de Working Set: la
reducción viene de no clonar ni retener de más, no de forzar al sistema.

## 8. Problemas de rendimiento corregidos

- Acumulación potencialmente ilimitada de eventos en el vigilante durante
  pasadas largas (canal acotado).
- Clonado completo del historial y de los lotes recientes en cada frame.
- Lo demás medido no mostró cuellos nuevos; el escaneo ya estaba optimizado.

## 9. Archivos modificados

`src/ui/mod.rs` (barra superior contextual y `reviewed_batch`),
`src/ui/inicio.rs` (secciones abiertas, jerarquía, sin clon reciente),
`src/ui/historial.rs` (sin clon por frame), `src/watcher.rs` (canal acotado),
`scripts/measure.ps1` (memoria privada en las mediciones), `DESIGN.md`
(registro), README (cifras v3), `docs/rendimiento.md` e índice,
`docs/rendimiento/rendimiento-v3-*.md`, `docs/auditoria/visual-final/`,
`docs/auditoria/ESTADO.md`, este informe y `dist/` (ver §12).

## 10. Versiones de prueba eliminadas

En esta ejecución, fuera de `dist/`: `C:\dev\so-target\debug` ya se había
borrado en la entrega anterior; aquí se borraron los residuos temporales
`so-v3`, `so-v3-msvc` y las carpetas de medición de `%TEMP%` (~8 MB).
La limpieza SALIDA de la ejecución anterior ya había retirado el resto.

## 11. Espacio liberado en disco

C: 13,38 GB al entrar → ~12 GB tras medir y compilar (los residuos de medición se
borraron al cerrar; el `debug/` nuevo de las pruebas ocupó y se limpió en
las fases). `dist/` no ganó ni perdió tamaño neto (sustitución 1:1).

## 12. Contenido final de `dist/`

Exactamente cinco archivos, sin carpetas de prueba ni versiones viejas:

| Archivo | Bytes | SHA-256 |
| --- | ---: | --- |
| `LEEME.txt` | 4.757 | `0ba45bf6…60c0` |
| `README.txt` | 4.391 | `91fa10f2…5baf2` |
| `Smart Organizer.exe` | 7.085.056 | `20ff6b78…a5` |
| `smart-organizer-cli.exe` | 1.860.608 | `f40cd717…92` |
| `SHA256SUMS.txt` | 333 | (sumas de los anteriores) |

Auditado elemento a elemento: no hay ejecutables de prueba, duplicados,
logs ni carpetas `test`/`beta`/`old`. La GUI y la CLI son la compilación gnu
verificada de esta ejecución (por orden expresa del usuario de aplicar los
cambios a `dist/`); `build-release.ps1` sigue fallando por `link.exe` y el
script no tocó nada (verificado antes de copiar).

## 13. Pruebas ejecutadas

- `cargo fmt --check`: limpio. `cargo clippy --all-targets -- -D warnings`:
  limpio. `cargo test`: **70/70** tras cada cambio.
- Banco de carga y `scripts/measure.ps1` antes/después (§6–7).
- GUI real: capturas antes/después (§3) y navegación por UIA (nombres
  accesibles de pestañas presentes).
- `build-release.ps1`: salida 101, `linker 'link.exe' not found`, sin tocar
  `dist/` (hash idéntico antes/después del script).

## 14. Problemas pendientes

- Publicación msvc y firma (SmartScreen): ver `RELEASE-PENDIENTE.md` y
  `DATOS-PENDIENTES.md`.
- Matriz manual completa en PENDIENTE (`docs/prueba-manual-matriz.md`):
  Windows 10, OneDrive real, escalado 100/150 %, Narrador y teclado a mano,
  usuario sin privilegios, sin aceleración gráfica.
- Capturas de bandeja por regenerar (procedimiento en la matriz).
- Decisiones a–e sin implementar (`DECISIONES-PENDIENTES.md`).

## 15. Estado de publicación

**Requiere pruebas adicionales.** Evidencia a favor: suite completa verde,
sin regresiones medidas, seguridad intacta, `dist/` limpio con hashes
verificados y binarios funcionando. Bloqueos formales: no hay binario msvc
ni firma, y la matriz manual no se ha ejecutado. No se declara
«Listo para publicación» ni 10/10 sin esa matriz.
