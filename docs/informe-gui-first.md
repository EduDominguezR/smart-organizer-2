# Informe GUI-first — distribución solo GUI y CLI opcional

## 1. Arquitectura encontrada

Libro `smart_organizer` (lib) + dos binarios: GUI (`src/main.rs`, requiere
la feature `gui`) y CLI (`src/bin/smart-organizer-cli.rs`, requiere `cli`).
La GUI usa directamente la biblioteca compartida (organización, diario,
duplicados, vigilante); el vigilante oculto es el **propio ejecutable GUI**
relanzado con `--watch` (`spawn_watcher` usa `current_exe()`), así que la
GUI no invoca ni necesita ningún proceso CLI externo. Verificado además
por ejecución (§6).

## 2. Dependencias entre GUI, CLI y biblioteca

- `default = ["gui", "cli"]`; `gui` añade `eframe`/`rfd`; `cli` no añade
  dependencias. Sin cambios en el grafo de features.
- La CLI comparte `journal`/`organize`/`scanner`/`mover` vía la lib; la GUI
  no referencia el binario CLI en ninguna ruta funcional (solo el escáner
  protege por nombre un hipotético `smart-organizer-cli.exe` en la carpeta
  organizable, inocuo, se conserva).

## 3. Cambios realizados

- `build-release.ps1`: compila y publica **solo la GUI** (fuera la segunda
  compilación `--features cli`, la copia del CLI a `dist/` y su firma).
  Sintaxis verificada; sigue saliendo 101 por `link.exe` en este equipo.
- `dist/`: eliminado `smart-organizer-cli.exe`; textos `LEEME.txt`/
  `README.txt` sin CLI y con el SHA-256 actual de la GUI (el impreso era el
  antiguo de la sesión 1); `SHA256SUMS.txt` regenerado (3 entradas).
- README (es/en): la descarga ya no lista la CLI; hashes actualizados a la
  compilación vigente; «57 pruebas» y tamaños antiguos corregidos a 70 y
  7.085.056 bytes; los ejemplos de CLI se mueven a la sección técnica
  «CLI opcional (desarrollo)» con su comando de compilación manual.
- `docs/RELEASE-PENDIENTE.md`: pasos y estado acordes a la distribución
  solo-GUI (el script regenera GUI + sumas).

El código fuente de la CLI y sus pruebas se conservan intactos.

## 4. Estado de la CLI como herramienta opcional

Compila sola sin la GUI, verificado:
`cargo build --release --no-default-features --features cli` →
`smart-organizer-cli.exe` 1.855.488 bytes, `--version` OK. Sigue cubierta
por la suite con las features por defecto (`cargo test`, 70/70). No se
publica en `dist/` ni se presenta como producto para usuarios normales.

## 5. Contenido final de `dist/`

| Archivo | Bytes |
| --- | ---: |
| `Smart Organizer.exe` | 7.085.056 |
| `LEEME.txt` | 4.710 |
| `README.txt` | 4.345 |
| `SHA256SUMS.txt` | 242 |
| **Total** | **7.094.353** |

Antes ocupaba 8.951.049 bytes: la limpieza libera 1.856.696 bytes dentro de
`dist/` (el CLI retirado) además de los textos editados.

## 6. Pruebas y compilación

- `cargo fmt --check` limpio; `cargo clippy --all-targets -- -D warnings`
  limpio; `cargo test` **70/70** (features por defecto, incluye GUI y CLI).
- `.\build-release.ps1`: sale **101** por `link.exe` (msvc ausente, §3 del
  diagnóstico en `RELEASE-PENDIENTE.md`); no tocó `dist/` (hash idéntico
  antes/después del script).
- Independencia real: copia de solo `dist\Smart Organizer.exe` en carpeta
  temporal con `portable/` (sin CLI al lado): arrancó, y con vigilancia
  activa hubo 2 procesos desde ese mismo exe (GUI 45,0 MB privada y su
  vigilante hijo 2,3 MB). Cerrados ambos al terminar; 0 residuales.
- CLI opcional compilada y ejecutada (§4).

## 7. Mediciones de memoria y espacio

El ejecutable GUI es byte a byte el mismo de las mediciones `mem-antes`
(hash idéntico), así que las cifras vigentes son las de
`docs/rendimiento/rendimiento-mem-antes.md`: privada GUI 44,9 MB,
Working Set 96,2 MB, vigilante solo 2,2 MB de privada / 11,0 MB de
conjunto, CPU en reposo 0 %. No se repitió la medición porque el binario
no cambió y repetirla solo habría aportado ruido. Las optimizaciones de
v3 siguen presentes (canal del vigilante acotado a 64 con `try_send`, sin
clones de colecciones por frame): sin cambios dedicados en esta etapa.

Espacio en disco: 12,22 GB libres al empezar; la limpieza de `dist/`
libera 1,86 MB allí dentro y los residuos temporales propios de la
validación se retiraron al cerrar.

## 8. Hashes de la distribución

```
850a3a7be6ee94cac47f68075a7d7e67b25eac798643ed231bd25d66ce892fed  LEEME.txt
d4bdcbef45ee28838a2655dbfbf3b15294b2b569f693aab297ed6c15b347fb52  README.txt
20ff6b78b753982cb3cc53a0c23e53cdfe75d9c07c7954543cb62507f6a9a3a5  Smart Organizer.exe
```

Las tres sumas se verificaron contra los archivos tras regenerarlas.

## 9. Posibles limitaciones

- `build-release.ps1` sigue sin poder generar el binario msvc en este
  equipo (`link.exe` ausente); cuando se ejecute con Build Tools producirá
  solo la GUI, como manda esta etapa.
- La CLI retirada de `dist/` ya no se distribuye: quien la necesite debe
  compilarla (§4). Es una decisión de producto, no una pérdida de capacidad.
- La GUI sigue sin firmar: SmartScreen puede avisar (documentado en
  `dist/README.txt` y `LEEME.txt`, con el hash correcto ya impreso).

## 10. Commits y estado final de Git

- `ec9ca7c` — GUI-first: el script de publicación solo compila/publica la GUI.
- Este informe y la documentación/distribución GUI-first (commit de cierre).
- Árbol limpio al terminar; ninguna prueba eliminada ni debilitada.
