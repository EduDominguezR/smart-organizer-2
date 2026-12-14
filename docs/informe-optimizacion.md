# Informe de optimización — Smart Organizer

## A. Estado

- Inicial (línea base real): 70 pruebas (3,0 s incrementales con
  `CARGO_PROFILE_DEV_DEBUG=0`), `fmt --check` y `clippy -D warnings` limpios,
  release GUI 7.091.200 bytes, `src/` ≈ 15.992 líneas, disco 7,97 GB libres.
- Final: 70 pruebas pasando, fmt/clippy limpios, release GUI 7.090.688 bytes
  (−512), `src/` ≈ 15.954 líneas netas, disco ≈ 8,0 GB libres (ver §J).
- Inventario previo en `docs/auditoria/OPTIMIZACION-INVENTARIO.md`; cada etapa
  con autocomprobación en `docs/auditoria/ESTADO.md`.

## B. Duplicación eliminada

- `folder_name` (`src/ui/mod.rs`): el «nombre visible de una carpeta raíz»
  estaba copiado en cuatro sitios (`mod.rs`, `organizar.rs`, dos en
  `ajustes.rs`). Ahora una sola función; −9 líneas netas. Misma expresión,
  sin cambio observable (commit `d72ecec`).
- Verificado sin duplicación real: totales del diario (una sola fuente en
  `journal::batch_summaries`) y núcleo de deshacer compartido GUI/CLI.

## C. Código muerto y dependencias

- Eliminados (0 referencias fuera de su definición, verificado por búsqueda
  en todo el repo): claves i18n `TotalOrganized`, `SpaceFreed`,
  `ActiveRules` (las tarjetas de Inicio del piloto las retiraron) y la cadena
  `last_run_label` → `i18n::last_organized` → clave `LastOrganizeNever`.
  −31 líneas (commit `0ace1d0`).
- Dependencias: las 18 de `Cargo.toml` tienen uso real (conteo por crate en
  el inventario); no se retiró ninguna. Sin dependencias nuevas.

## D. Robustez

- Sin cambios: los tres `expect` fuera de pruebas ya estaban auditados
  (`mover.rs:135` temporal creado una sola vez; `ui/mod.rs` hijo del
  vigilante presente tras comprobar `is_some`). Cambiarlos no aportaba nada
  medible y arriesgaba alterar mensajes de error visibles.

## E. Rendimiento

Método: `examples/bench.rs` (4.000 archivos, 6.000 registros) y
`scripts/measure.ps1` (60 muestras/estado), mismo equipo
(`DESKTOP-9U3MDFQ`, Windows 11). Corpus en `%TEMP%`, borrados al terminar.

| Operación | Fase C / RC | Tras Etapa 2 (`opt`) |
| --- | ---: | ---: |
| Escaneo 4.000 archivos | 789 ms | 787 ms |
| Plan completo | 949 ms | 957 ms |
| Duplicados (400 pares) | 2.393 ms | 2.338 ms |
| Diario 6.000 registros | 365 ms | 368 ms |
| Reposo visible | 0,25 % / 96,2 MB | 0 % / 96,4 MB |
| Reposo minimizada | 0 % / 96,4 MB | 0 % / 96,3 MB |
| Bandeja + vigilante | 0 % / 109,3 MB | 0 % / 109,3 MB |
| Vigilante solo | 0,13 % / 11,1 MB | 0 % / 11,1 MB |

Detalle en `docs/rendimiento/rendimiento-rc.md` (antes) y `docs/rendimiento/rendimiento-opt.md`
(después), con CSV de muestras. Diferencias dentro del ruido de ±2 % del
banco y de 1 muestra/s en reposo. **Optimizaciones revertidas/descartadas:**
reusar el hash parcial como completo en archivos ≤64 KiB
(`duplicates.rs`) — en el banco son archivos de ~14 bytes, ahorro de
microsegundos no medible; no se aplicó por la regla «sin medición no hay
optimización». Ningún commit de velocidad se mantuvo porque ninguno se
justificó.

## F. Pruebas

- Existentes: 70, todas pasando tras cada commit (46 de librería e
  integración según la salida de `cargo test`).
- Nuevas: ninguna. No hizo falta caracterización porque los cambios
  aplicados eran eliminaciones sin usos y una unificación de presentación
  con la misma expresión; la cobertura existente (incluida la prueba
  dinámica de cobertura i18n ES/EN) los ejercita.

## G. Archivos modificados

| Archivo | Cambio | Commit |
| --- | --- | --- |
| `src/i18n.rs` | −4 claves muertas y `last_organized` | `0ace1d0` |
| `src/ui/mod.rs` | −`last_run_label`; +`folder_name` y sus usos | `0ace1d0`, `d72ecec` |
| `src/ui/organizar.rs`, `src/ui/ajustes.rs` | Usan `folder_name` | `d72ecec` |
| `docs/auditoria/OPTIMIZACION-INVENTARIO.md` | Inventario Etapa 1 | `92310e2` |
| `docs/rendimiento/rendimiento-opt.md` + CSV | Medición Etapa 3 | `2af1084` |
| `docs/auditoria/ESTADO.md` | Autocomprobaciones por etapa | varios |
| `docs/informe-optimizacion.md` | Este informe | cierre |

Tags: `opt-etapa-2` (`197b190`), `opt-etapa-3` (`2af1084`), `opt-etapa-4`
(este informe).

## H. Decisiones diferidas

1. **`journal::undo` (~228 líneas):** partir la ruta de papelera en una
   función propia daría legibilidad, pero es el módulo más crítico y el
   beneficio para el usuario es cero hoy. Propuesta: hacerlo solo junto a un
   cambio funcional en deshacer, con la batería actual de `journal` como red.
2. **`reglas::groups` (~346) y otras funciones de UI largas**
   (`render_onboarding`, `ajustes::watch`, `duplicados::show`): partirlas es
   seguro solo con capturas antes/después por pantalla; se difiere a cuando
   se toque esa pantalla por otro motivo.
3. **Reusar hash parcial en duplicados:** propuesta lista (si
   `size <= PARTIAL`, el hash parcial es el completo), pero el banco actual
   no puede medirla (archivos diminutos). Medible solo con un corpus de
   duplicados grandes repetidos; sin esa evidencia no se toca `duplicates.rs`.
4. **`seen.insert(clone)` en `duplicates::find`:** clona la ruta de cada
   candidato; el ahorro sería prescindible frente al coste de hash/IO y
   exige reestructurar el bucle en un módulo crítico.

## I. Cómo revertir

- Etapa 2: `git revert 0ace1d0` y/o `git revert d72ecec`, o
  `git checkout opt-etapa-2~1` para volver al estado previo a la limpieza.
- Etapa 3: sin código que revertir (`opt-etapa-3` solo añade mediciones).
- Etapa 4: sin código (`opt-etapa-4` solo documenta lo diferido).
- Global: `git checkout fase-rc` restaura el estado anterior a optimizar.

## J. Disco

- Entrada: 7,97 GB libres (sin limpieza de entrada). Salida: ≈8,0 GB libres.
- Liberado por la limpieza SALIDA: residuos propios en `%TEMP%`
  (`smart-organizer-measure*` del `measure.ps1`, ~7 MB de copias) — el
  `debug\incremental` se conservó al superar los 5 GB libres.
- **Confirmación PROTEGIDO:** no se tocó `src/` fuera de los commits de la
  Etapa 2, ni `tests/`, `docs/` (solo se añadieron informe, inventario y
  mediciones `opt`), `assets/`, `scripts/`, `dist/`, `.git/`, `Cargo.toml`,
  `Cargo.lock`, `build.rs`, `build-release.ps1`, `DESIGN.md`, README, datos
  reales de la app ni la Papelera. Los únicos borrados fueron temporales
  propios en `%TEMP%`.

## K. Evaluación

**Mejoras menores.** Justificado solo con resultados medidos: −40 líneas
entre código muerto y duplicación eliminada, −512 bytes de binario release,
y rendimiento/repo­so sin regresión (banco y `measure.ps1` dentro del ruido).
Las ganancias grandes no existían: el código ya estaba limpio de clippy, sin
dependencias muertas y con el único cuello real (escaneo) optimizado y
medido en sesiones anteriores.
