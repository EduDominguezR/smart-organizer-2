# Informe V4.1 — Validación en entorno completo y preparación para publicación

## 1. Resumen ejecutivo

Sin cambios de código: se re-diagnosticaron MSVC y firma (siguen ausentes),
se ejecutó la parte realizable de la matriz manual con evidencia real
(OneDrive con movimiento, teclado completo, recursos limitados por afinidad,
Narrador por UIA, instancia única, solo lectura, rutas largas), se repitió la
medición de memoria y se dejó `dist/` verificado. Clasificación:
**CANDIDATO DE PUBLICACIÓN — REQUIERE PRUEBAS ADICIONALES** (bloqueos
externos: Build Tools + certificado + Windows 10 + escalado del sistema).

## 2. Estado inicial

Git limpio en `eb93af9`; `dist/` gnu verificado por hashes; 70/70 pruebas.
Recomprobado al empezar: sin `link.exe`/`cl.exe`/`signtool.exe`, sin carpeta
de Visual Studio ni de Windows SDK (registro de desinstalados vacío para
esos productos), 0 certificados en los almacenes, sin remoto Git y sin
fichero `LICENSE` — el manifiesto declara `license = "MIT"`, pero eso no es
una licencia publicada. Disco: 12,03 GB libres.

## 3. Entorno y toolchain

`rustup`: `stable-x86_64-pc-windows-msvc` (defecto) y
`stable-x86_64-pc-windows-gnu`, targets de ambos instalados,
`rustc 1.100.0`. `where.exe` para `cl`, `link` y `signtool`: sin resultados.
`vswhere.exe`: ausente. La carpeta `MSBuild` presente es de .NET y no
contiene herramientas MSVC. Sistema: Windows build 26300 (26H2; el registro
reporta «Windows 10 Pro», anomalía conocida de detección).

## 4. Compilación GNU

La de `dist/` (7.085.056 / 1.856.512 bytes) es byte a byte la de
`C:\dev\so-target\release` (hashes idénticos), ejercitada en GUI y CLI
durante la matriz (§7). Suite completa verde (§11).

## 5. Compilación MSVC

**No realizada: no existen las herramientas.** Falta el componente
«Desarrollo de escritorio con C++» de Visual Studio Build Tools (MSVC
x64/x86 + SDK de Windows 10/11, que aportan `link.exe`, `cl.exe` y
`signtool.exe`). No se instaló nada (requiere privilegios) ni se alteró
ninguna variable global. Guía exacta para el propietario:
`docs/RELEASE-PENDIENTE.md` §Diagnóstico V4 (sigue vigente).

## 6. Firma digital

**Sin firmar y bloqueada**: no hay `signtool.exe` ni certificado alguno en
`CurrentUser\My` ni `LocalMachine\My`. `Get-AuthenticodeSignature` sobre el
GUI: `NotSigned`. No se creó ningún autofirmado. Para firmar hacen falta el
SDK (signtool) y un certificado de código válido con su clave privada
accesible (§5 de `RELEASE-PENDIENTE.md`).

## 7. Matriz manual completa

Matriz viva: `docs/prueba-manual-matriz.md`. Ejecutado en V4.1 (2026-12-14,
APROBADO con evidencia en la propia tabla): **OneDrive real** (carpeta de
prueba propia: archivo local y archivo solo-en-la-nube organizados y
deshechos; el de nube se movió **sin descargarse**, sigue `U`),
**teclado** (Tab/Shift+Tab por los controles de la app y Enter cambia de
vista, foco leído por UIA), **recursos limitados por afinidad** (1 núcleo,
prioridad Idle: 2.000 archivos organizados+deshechos en 2,7 s, pico de
privada 5,9 MB). Ya aprobados desde V4: flujo completo, 125 %, rutas largas,
solo lectura por ACL, sin privilegios, Narrador por UIA, instancia única y
copia con cierre forzado. **PENDIENTE:** Windows 10, escalado 100 % (el
override `DPIUNAWARE` no surte efecto con conciencia por monitor; hay que
cambiar la escala global), 150 %, raíz en carpeta del sistema, inicio
automático (tocaría la clave `Run` del usuario: no se hizo sin permiso
explícito), sin aceleración gráfica (la app no expone vía segura), equipo
físico de bajos recursos y captura del menú de bandeja (el dock
personalizado del equipo oculta la bandeja clásica; ver §8).

## 8. Evidencias visuales

Las de v3 siguen vigentes (el código visual no cambió). Limitaciones
actualizadas en `docs/auditoria/visual-final/evaluacion.md`: bandeja sin
captura por el dock; escalados 100/150 % pendientes.

## 9. OneDrive real

Resultado en §7: detección, movimiento real y deshacer sobre carpeta de
prueba propia dentro de la cuenta OneDrive disponible, con un archivo
marcado `U` (solo en la nube) que se conserva así tras mover y deshacer
(renombrado sin leer el contenido). La carpeta de prueba se borró al
terminar; ningún archivo personal se tocó.

## 10. Teclado y accesibilidad

Foco real por UIA: Tab recorre «Organizar ahora» → Inicio → Vista previa →
Historial → Ajustes → separador; Shift+Tab retrocede; Enter sobre
«Vista previa» cambia la vista. Narrador: arrancado solo para la prueba,
árbol UIA con nombres en todos los controles clave, proceso detenido al
terminar. El foco visible usa el anillo derivado (contraste ya medido).

## 11. Rendimiento y memoria

`docs/rendimiento/rendimiento-v4.md`, mismo método que v3. Privada:
GUI 45,8 MB (v3: 45,0), bandeja+vigilante 52,6 MB (v3: 47,8; el vigilante
solo repite 2,2 MB en ambas pasadas — variación entre ejecuciones, sin
crecimiento acumulativo). CPU en reposo ≤0,07 % en todos los estados.
Las mejoras de v3 siguen presentes en código (canal acotado a 64 con
`try_send`; sin clones de colecciones por frame en Inicio/Historial),
verificado por lectura.

## 12. Seguridad y regresiones

Sin cambios de código y sin defectos reproducibles: se reejercitaron
destino único sin sobrescribir, copia verificada, ruta inaccesible
(solo-lectura ACL: nada movido, error claro), `settle` tras cierre forzado
(rearranque limpio con el diario intacto) e instancia única. Suite completa
verde.

## 13. Decisiones a–e

Clasificación V4.1 en `docs/auditoria/DECISIONES-PENDIENTES.md`: (a), (b) y
(c) requieren decisión del propietario (ninguna respuesta explícita en
`DESIGN.md`/README que las cierre); (d) firma bloqueada por dependencia
externa (certificado + signtool ausentes); (e) CI bloqueada por la ausencia
de repo público. No se implementó ninguna, como exige el congelamiento.

## 14. Licencia y datos de publicación

Sin cambios posibles sin el propietario: no hay `LICENSE` (aunque el
manifiesto declara MIT), ni URL de descarga/repo (sin remoto Git en local),
ni contacto. Lista exacta y líneas en `docs/DATOS-PENDIENTES.md`. El
proyecto **no** se declara open source ni publicable hasta resolverlos.

## 15. Distribución y hashes

`dist/` sin cambios en V4.1 (no hubo compilación nueva): 5 archivos,
GUI 7.085.056 B (`20ff6b78…a5a5`), CLI 1.856.512 B (`f40cd717…4592`),
`SHA256SUMS.txt` verificado contra los archivos al cerrar. Sin artefactos
de prueba dentro de `dist/`; los temporales de la matriz en `%TEMP%` y la
carpeta OneDrive de prueba se borraron.

## 16. Commits

Solo documentación en V4.1 (matriz, diagnóstico, este informe y `ESTADO.md`);
ver `git log` de la sesión. Árbol limpio al cerrar.

## 17. Bloqueos externos

1. Instalar Visual Studio Build Tools (C++ x64 + SDK) — acción del
   propietario con privilegios.
2. Certificado de firma de código válido y accesible.
3. Equipo o VM con Windows 10 y escalado 100/150 % para cerrar la matriz.
4. Datos de publicación (licencia, titular, URL, contacto) y repo público.

## 18. Riesgos conocidos

- SmartScreen en el primer arranque (binario gnu sin firmar).
- La compatibilidad declarada hoy es Windows build 26300 al 125 %; el resto
  de la matriz (§7) está pendiente, no aprobada.
- El dock personalizado del equipo impide capturar la bandeja clásica; el
  comportamiento de bandeja sí está verificado funcionalmente.

## 19. Recomendación final

**CANDIDATO DE PUBLICACIÓN — REQUIERE PRUEBAS ADICIONALES.** Distribuible
solo a evaluadores informados (sin firmar, gnu). Para declarar versión
estable publicada: completar MSVC/firma con el entorno del propietario y
cerrar la matriz en Windows 10 y 100/150 %. La evidencia reunida (70/70,
seguridad intacta, memoria estable, hashes verificados) sostiene el
candidato; no se rebajan los criterios.
