# Inventario de optimización (Etapa 1 — sin modificar código)

Línea base real al empezar: **70 pruebas** (3,0 s incremental con
`CARGO_PROFILE_DEV_DEBUG=0`), `fmt --check` ok, `clippy -D warnings` limpio,
release GUI 7.091.200 bytes, `src/` ≈ 15.992 líneas. Disco libre: 7,97 GB.

Riesgo: bajo = mecánico y cubierto por pruebas existentes. Medio = toca
módulos no críticos pero con lógica visible. Alto = módulos críticos
(`mover`, `duplicates`, `journal`, `organize`, `watcher`) o estructuras.

## Duplicación

| # | Ubicación | Hallazgo | Propuesta | Riesgo | Beneficio |
| --- | --- | --- | --- | --- | --- |
| D1 | `ui/mod.rs:1844`, `ui/organizar.rs:62`, `ui/ajustes.rs:334,557` | El mismo «nombre visible de una carpeta» (`file_name().map(...).unwrap_or_else(display)`) repetido 4 veces en UI | Un ayudante `folder_name` en `ui/mod.rs` junto a `data_folder` | Bajo (solo presentación; se verifica capturando Ajustes/Organizar) | −12 líneas aprox., una sola definición |
| D2 | `ui/inicio.rs` (stats) vs `ui/historial.rs` | Totales por lote se calculan en `journal::batch_summaries` una sola vez: **sin duplicación real** | Nada | — | — |
| D3 | `cli.rs` `print_undo` vs aviso de deshacer en GUI | Misma información, presentación distinta por canal; el núcleo (`journal::undo`) ya es común | Nada | — | — |

## Código muerto (verificado por búsqueda, 0 usos fuera de su definición)

| # | Ubicación | Hallazgo | Propuesta | Riesgo | Beneficio |
| --- | --- | --- | --- | --- | --- |
| M1 | `i18n.rs`: claves `TotalOrganized`, `SpaceFreed`, `ActiveRules` | Solo quedan en el enum, `ALL_KEYS` y las traducciones; el piloto retiró las tres tarjetas de Inicio que las usaban | Eliminar clave completa (enum + `ALL_KEYS` + ES/EN). La prueba de cobertura es dinámica | Bajo | −12 líneas; sin textos muertos |
| M2 | `ui/mod.rs:2510` `last_run_label` + `i18n.rs` `last_organized` y clave `LastOrganizeNever` | Cadena muerta desde que Inicio muestra la última organización como métrica con `Key::LastOrganize` | Eliminar las tres piezas | Bajo | −10 líneas aprox. |
| M3 | Dependencias de `Cargo.toml` | Las 18 dependencias tienen uso real en `src/`/`tests/` (conteo por crate ≥2, p. ej. `tray_icon` 2, `winreg` 2) | Nada que eliminar | — | Evidencia negativa |
| M4 | `widgets::folder_chip` | Sospechoso tras quitar los chips de Inicio, pero sigue en uso en la barra superior (`ui/mod.rs:1847`) | Conservar | — | — |

## Complejidad (funciones largas, aprox. por distancia entre firmas)

| # | Ubicación | Líneas | Propuesta | Riesgo |
| --- | --- | --- | --- | --- |
| C1 | `ui/reglas.rs:53` `groups` | ~346 | Partir por bloques (encabezado, lista, formularios) solo si se toca esa pantalla | Medio (UI densa sin pruebas de UI; se verificaría por captura) |
| C2 | `journal.rs:335` `undo` | ~228 | Extraer la parte de papelera (`undo_trash`) como paso previo de caracterización | **Alto** (módulo crítico): diferir salvo prueba de caracterización nueva |
| C3 | `ui/mod.rs:2111` `render_onboarding`, `ui/ajustes.rs:601` `watch`, `ui/duplicados.rs` `show` ~222 | 220–240 | Extracciones locales al tocarlas | Medio |
| C4 | `config.rs:460` `build` (migración de categorías) | ~176 | Sin cambio: es construcción lineal ya cubierta por `tests/config_v2.rs` | Medio si se toca |

## Robustez

- `unwrap`/`expect` fuera de pruebas: solo 3 sitios ya auditados en la S2
  (`mover.rs:135` temporal único, `ui/mod.rs:1374` hijo presente tras
  `is_some`, y el resto en `#[cfg(test)]`). Sin cambios: el manejo actual es
  el comportamiento correcto y cambiarlo no aporta nada medible.
- Índices: los accesos `roots[0]`/`history.first()` usan `first()` o guardas;
  sin hallazgos nuevos.

## Rendimiento (candidatos; se miden en la Etapa 3 antes de tocar nada)

| # | Ubicación | Sospecha | Decisión provisional |
| --- | --- | --- | --- |
| R1 | `duplicates.rs:78,110,136` | Hash parcial y luego completo releen el archivo; `seen` clona cada ruta | Módulo crítico: solo si la medición lo señala de forma clara |
| R2 | `journal.rs` carga (33 `clone()` en el archivo, casi todos en `undo`) | La carga de 6.000 registros ya cuesta 365 ms (medido en S2) | Sin clones en el camino de lectura: no tocar |
| R3 | UI por frame (`ui/mod.rs`) | Iconos nuevos se dibujan en cada repintado normal; egui no repinta en reposo | Verificar con `measure.ps1` (estable visual 0,25 % ya medido en RC) |
| R4 | `scanner.rs` | Ya optimizado en S2 (canonización por carpeta, 778→789 ms estable) | Sin cambios |

## Comentarios

- Sin comentarios obsoletos detectados que contradigan el código en los
  módulos revisados; los de `theme.rs` (foco derivado) y `mod.rs` (zoom de
  ventana) están al día tras el piloto.

## Resumen de la Etapa 2 (bajo riesgo)

Se aplicará: M1 + M2 (muertos verificados, un commit) y D1 (ayudante único de
nombre de carpeta, otro commit si la captura de verificación es limpia).
Todo lo demás queda inventariado para las Etapas 3–4 o diferido.
