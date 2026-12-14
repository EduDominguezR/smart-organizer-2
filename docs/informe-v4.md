# Informe V4 — Cierre de publicación y validación final

## 1. Resumen ejecutivo

V4 no añadió funcionalidades ni retocó código estable: verificó el estado
heredado, diagnosticó con exactitud los bloqueos externos (MSVC y firma),
ejecutó la parte realizable de la matriz manual con evidencia, repitió las
mediciones de memoria y dejó `dist/` íntegro y actualizado con la compilación
gnu ya validada. Resultado: **CANDIDATO DE PUBLICACIÓN — REQUIERE PRUEBAS
ADICIONALES**.

## 2. Estado inicial de V3 (recomprobado)

- Git limpio en `a595140`; `dist/` con 5 archivos gnu (hashes coincidentes
  con `SHA256SUMS.txt` y con `C:\dev\so-target\release`).
- 70/70 pruebas, fmt/clippy limpios (repetidos en §11).
- Sin `CLAUDE.md` en el repo (existe el de usuario, ya aplicado).

## 3. Cambios realizados durante V4

Solo documentación y evidencia: diagnóstico MSVC/firma, matriz actualizada
con resultados reales, capturas de bandeja intentadas, medición `v4`,
decisiones a–e resueltas documentalmente e informe. Cero cambios de código.

## 4. Estado de compilación GNU y MSVC

- **GNU:** compila y se ejercitó (GUI y CLI, §11). Binario en `dist/`:
  GUI 7.085.056 B, CLI 1.856.512 B, PE x86-64 (machine `0x8664`).
- **MSVC: bloqueado.** Existen los targets de Rust, pero no hay
  `link.exe`/`cl.exe` (sin Visual Studio, sin Build Tools, sin Windows SDK;
  `vswhere.exe` ausente). `build-release.ps1` sale **101** con
  `error: linker 'link.exe' not found`, sin tocar `dist/`. No se instaló
  nada ni se elevó privilegio alguno; el paso exacto está en
  `docs/RELEASE-PENDIENTE.md`.

## 5. Estado de firma digital

**Sin firmar.** No hay `signtool.exe` (componente del SDK ausente) ni
ningún certificado en `CurrentUser\My`/`LocalMachine\My`.
`Get-AuthenticodeSignature` sobre el GUI de `dist/`: `NotSigned`.
No se creó autofirmado alguno. Limitación aceptada y documentada:
SmartScreen puede avisar en el primer arranque.

## 6. Resultado de la matriz manual

Matriz viva en `docs/prueba-manual-matriz.md` (17 escenarios). Ejecutados
y **APROBADO** el 2026-12-14: flujo completo Windows (build 26300),
escalado 125 %, rutas largas (341 caracteres), solo lectura por ACL,
sin privilegios (sesión estándar), Narrador por UIA (nombres presentes;
escucha no evaluada), instancia única y copia real con cierre forzado y
deshacer. **PENDIENTE:** Windows 10 (equipo distinto), escalado 100/150 %,
OneDrive con movimiento real (la detección en seco de un archivo solo-en-la-
nube sí quedó verificada), carpetas protegidas como raíz, teclado a mano,
pocos recursos, sin aceleración gráfica e inicio automático.

## 7. Evidencias visuales

`docs/auditoria/visual-final/` (antes/después de v3, vigentes: el código
visual no cambió en V4) + `evaluacion.md` actualizado: la bandeja no se pudo
capturar por el dock personalizado del equipo (procedimiento en la matriz);
las capturas de bandeja existentes son anteriores y así están marcadas.

## 8. Resolución de decisiones a–e

Detalle y recomendación en `docs/auditoria/DECISIONES-PENDIENTES.md` (sin
cambios en V4, como manda el congelamiento de alcance):

- **a) Ctrl+Z y papelera:** comportamiento actual confirmado en código
  (`ui/mod.rs`, filtro `files > trashed`). Sin requisito explícito en
  `DESIGN.md`/README que lo resuelva → **decisión externa pendiente**;
  recomendación: avisar antes de unificar.
- **b) Revisión ambigua sin persistir:** sin cambio de formato posible sin
  decisión de producto (regla de cierre de la revisión) → **pendiente
  externa**; viable sin migración cuando se decida.
- **c) Grupos sin traducir:** el modelo ya separa `name`/`folder`; la
  respuesta no está en los requisitos → **pendiente externa** con
  recomendación (traducir solo la etiqueta de fábrica).
- **d) Firma:** bloqueada por ausencia de certificado y de `signtool`
  (§5); estado «sin firmar» aceptado y documentado como limitación.
- **e) CI:** sin repo público aún (`DATOS-PENDIENTES.md` sigue TODO) →
  **pendiente justificado**; recomendado mínimo en `windows-latest`.

## 9. Auditoría de seguridad

Reverificadas sin cambios las invariantes: destino único sin sobrescribir
(`unique_path`), copia verificada antes de retirar el origen, archivos
bloqueados detectados, `settle` a revisión ante origen+destino, protección
de la última copia en duplicados, instancia única (`main.rs`) y diario
recuperable tras cierre forzado (ejercitado en la matriz #17). Sin
regresiones: las 70 pruebas pasan.

## 10. Mediciones de memoria y CPU

`docs/rendimiento/rendimiento-v4.md` (mismo método que v3):

| Estado | CPU | Working Set | Privada |
| --- | ---: | ---: | ---: |
| GUI visible | 0,07 % | 98,6 MB | 45,8 MB |
| GUI minimizada | 0,02 % | 98,5 MB | 45,8 MB |
| Bandeja + vigilante | 0,00 % | 115,4 MB | 52,6 MB |
| Vigilante solo | 0,00 % | 11,0 MB | 2,2 MB |

Frente a v3-final (45,0/45,0/47,8/2,2 MB de privada): variación entre
pasadas, sin crecimiento acumulativo; el vigilante solo repite 2,2 MB.
Sin recortes artificiales de Working Set.

## 11. Pruebas automatizadas

`cargo fmt --check` limpio; `cargo clippy --all-targets -- -D warnings`
limpio; `cargo test` **70/70**; `build-release.ps1` sale 101 por
`link.exe` (registrado, no maquillado). GUI/CLI ejercitados en la matriz
(§6) con códigos de salida comprobados (0 en éxito, 1 en solo-lectura
denegada, 2 en argumento inválido).

## 12. Validación de GUI y CLI

CLI: `--version`/`--help` (0), `--dry-run` sin mover, organizar y
`--undo-last` restaurando, argumento inválido (2). GUI: flujo completo con
confirmaciones, rearranque tras cierre forzado, instancia única y bandeja
funcional (sin captura del menú, §7). Sin procesos residuales propios al
cerrar (verificado por ruta).

## 13. Estado de `dist/` y verificación de hashes

Cinco archivos (GUI 7.085.056 B `20ff6b78…a5a5`, CLI 1.856.512 B
`f40cd717…4592`, LEEME, README y `SHA256SUMS.txt`); las cuatro sumas se
verificaron contra los archivos tras la copia. Tamaño total ≈ 8,9 MB.
Sin artefactos de prueba dentro de `dist/`.

## 14. Commits realizados

Solo documentación en V4 (sin commits de código): matriz y diagnóstico
(ver `git log` de la sesión), este informe y la actualización de
`ESTADO.md`. El árbol queda limpio.

## 15. Limitaciones y riesgos conocidos

- Publicación msvc y firma bloqueadas por entorno (§4–5), no por defectos.
- Matriz manual parcial (§6): Windows 10, escalados 100/150 %, OneDrive con
  movimiento real, teclado/Narrador a oído, recursos limitados y sin
  aceleración gráfica quedan pendientes con procedimiento.
- Captura de bandeja pendiente por el dock personalizado del equipo.
- Sin repo público, LICENSE ni contacto: publicación externa aún no viable
  legalmente (`DATOS-PENDIENTES.md`).

## 16. Recomendación final de publicación

Tratar esta compilación como **candidata para pruebas adicionales**: se
puede distribuir internamente o a evaluadores informados del aviso de
SmartScreen («sin firmar»), pero no declararla versión publicada estable
hasta regenerar con Build Tools (§4), firmar si se decide (§5) y completar
la matriz en un Windows 10 real y con escalado 100/150 %.

## 17. Criterio de aceptación aplicado

Ningún requisito crítico de seguridad o integridad está sin cumplir; los
bloqueos son externos y están clasificados (técnico MSVC, falta de
certificado, falta de entorno de prueba). Por la regla de V4 («sin matriz
completa no hay LISTO»), la clasificación es **CANDIDATO DE PUBLICACIÓN —
REQUIERE PRUEBAS ADICIONALES**. Una suite verde no se ha confundido con una
publicación validada.
