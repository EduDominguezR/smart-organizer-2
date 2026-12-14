# Informe de memoria y limpieza de `dist/`

## Resumen

Sin cambios de código: no se encontró ninguna retención de memoria
demostrable que corregir sin arriesgar comportamiento. La medición antes
es la misma que la de después porque el binario no cambió (hash de `dist/`
idéntico al de la compilación validada); la serie v3→v4→mem-antes muestra
la memoria estable entre pasadas, sin crecimiento acumulativo.

## Memoria medida (antes = después, sin cambios)

`scripts/measure.ps1` con la compilación actual
(`docs/rendimiento/rendimiento-mem-antes.md`, 60 muestras/estado):

| Estado | CPU media | Working Set | Privada | Privada (v3-final / v4) |
| --- | ---: | ---: | ---: | ---: |
| GUI visible | 0,00 % | 96,2 MB | 44,9 MB | 45,0 / 45,8 MB |
| GUI minimizada | 0,03 % | 96,2 MB | 44,9 MB | 45,0 / 45,8 MB |
| Bandeja + vigilante | 0,10 % | 109,0 MB | 47,9 MB | 47,8 / 52,6 MB |
| Vigilante solo (`--watch`) | 0,00 % | 11,0 MB | 2,2 MB | 2,2 / 2,2 MB |

El vigilante solo repite 2,2 MB de privada en tres pasadas separadas por
horas: no hay crecimiento acumulativo observable. La GUI se mueve en una
banda de ~1 MB entre pasadas (ruido del asignador y del sistema), no una
retención.

## Auditoría de retenciones (qué se revisó y por qué no se tocó)

- **Plan de organización:** se libera al terminar (`plan = None` en
  `ui/mod.rs` al organizar, escanear de nuevo y deshacer).
- **Duplicados:** los grupos se limpian tras enviar a papelera
  (`duplicates.clear()`) y al cancelar; el clon previo al hilo de papelera
  es necesario para no bloquear la UI y se libera al terminar la operación.
- **Historial/diario:** los resúmenes retenidos son la fuente de la pantalla
  Historial (acotados por el propio diario); el `Journal` completo solo
  vive en operaciones concretas de fondo, no en la GUI residente.
- **Vigilante:** canal acotado a 64 avisos con `try_send` (v3); destinos y
  protegidos se reconstruyen al recargar y los viejos se liberan; la cola
  de eventos se drena tras cada pasada.
- **Hashes/copias:** lectura por bloques con buffer reutilizado (64 KiB en
  duplicados, 512 KiB liberado por archivo en `mover`); sin archivos
  completos en RAM.
- **Clones por frame:** eliminados en v3 (Historial por índices, Inicio por
  referencias). Los clones restantes son por operación (hilos) o de
  cadenas cortas de presentación al cambiar el estado.
- Sin `shrink_to_fit`, sin recortes de Working Set y sin `GC.Collect`
  artificial: el asignador de Rust reutiliza la memoria liberada; forzar su
  devolución inmediata no reduce la privada de forma sostenida y no se hizo.

## Limpieza de `dist/`

Auditoría elemento a elemento de `smart-organizer/dist/` (5 archivos,
8.951.049 bytes en total): **no hay versiones de prueba, duplicados ni
temporales que eliminar**. Se conservan los binarios estables verificados
(GUI 7.085.056 B `20ff6b78…a5a5`, CLI 1.856.512 B `f40cd717…4592`), LEEME,
README y `SHA256SUMS.txt` (las 4 sumas verificadas contra los archivos).
Espacio liberado dentro de `dist/`: **0 bytes** (nada obsoleto que borrar;
sustituir los binarios por los de `target/` sería un no-op byte a byte).

Fuera de `dist/`, la limpieza de esta ejecución se limitó a residuos
propios en `%TEMP%` (`smart-organizer-measure*`, `so-mem-msvc`), ya
retirados. El `debug/` de compilación ya se había borrado en la entrega
anterior. Disco libre: 12,22 GB al empezar → 12,03 GB al cerrar (las
mediciones y compilaciones ocuparon más de lo que la limpieza liberó).

## Validación

- `cargo fmt --check`: limpio. `cargo clippy`: limpio con `-D warnings`.
- `cargo test`: **70/70**.
- `build-release.ps1`: sale **101** (`linker 'link.exe' not found`), sin
  tocar `dist/` (hash idéntico antes y después). La distribución gnu
  verificada se conserva tal cual, sin firmar (ver `RELEASE-PENDIENTE.md`).
- GUI y CLI ejercitados en sesiones anteriores con este mismo binario
  (hash idéntico); sin procesos propios residuales al cerrar.

## Conclusión

Consumo medido y estable, sin fugas ni acumulaciones demostrables que
corregir, y `dist/` limpio con solo los cinco artefactos vigentes.
Cualquier ganancia adicional exigiría evidencia nueva (p. ej. un pico
durante hashes de corpus grandes), no más recortes a ciegas.
