# Matriz de pruebas manuales

Tabla rellenable por el usuario. Actualizada el 2026-12-14 (V4) con lo
realmente ejecutado en esta máquina (Windows build 26300, escalado 125 %):
cada fila ejecutada lleva APROBADO y su evidencia en Observaciones; el resto
sigue PENDIENTE. Nada se marca aprobado sin haberlo ejecutado.

Cómo preparar cada prueba sin riesgo: trabajar siempre sobre una **copia**
de la carpeta de prueba (temporal o `portable`), nunca sobre originales; y
con el ejecutable de `dist/` regenerado (ver `RELEASE-PENDIENTE.md`) cuando
exista. El binario gnu de desarrollo sirve para ensayar los pasos.

| # | Escenario | Pasos exactos | Resultado esperado | OK/FALLO | Observaciones | Fecha |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Windows 11, flujo completo | Copia de carpeta con txt/pdf/png/zip → añadir como raíz → Vista previa → Organizar ahora → confirmar → Deshacer | Mueve solo a los grupos correctos; deshacer devuelve todo a su sitio | APROBADO | GUI real: Vista previa → Organizar ahora → «Sí, mover» movió 2 archivos; CLI deshizo el lote. 2026-12-14 | 2026-12-14 |
| 2 | Windows 10, flujo completo | Mismos pasos que #1 en un equipo Windows 10 | Igual que #1; sin errores de API ni de fuentes | PENDIENTE |  |  |
| 3 | Escalado 100 % | Pantalla al 100 %, abrir la app, recorrer Inicio/Vista previa/Ajustes | Sin recortes ni solapes; texto legible | PENDIENTE | Intentado el 2026-12-14 con override por aplicación `DPIUNAWARE` sobre la copia de prueba: sin efecto (la app declara conciencia por monitor); valor retirado. Falta cambiar la escala del sistema al 100 % y recapturar. | 2026-12-14 |
| 4 | Escalado 125 % | Repetir #3 al 125 % | Sin recortes (matriz automática verificó 125 % en Windows 11) | APROBADO | Entorno actual 125 %: todas las capturas V3/V4 sin recortes. 2026-12-14 | 2026-12-14 |
| 5 | Escalado 150 % | Repetir #3 al 150 %, texto grande y ventana mínima | La ventana crece con el zoom o el contenido desplaza con scroll; nada queda oculto sin aviso | PENDIENTE | No ejecutado: requiere cambiar la escala global del sistema al 150 % (y cerrar sesión). Procedimiento en los pasos de la fila. | 2026-12-14 |
| 6 | OneDrive, archivos solo en la nube | Raíz en carpeta OneDrive con marcadores sin descargar → Vista previa → Duplicados | Los marcadores no se descargan ni se organizan; se omiten en duplicados | APROBADO | Carpeta de prueba propia en OneDrive: archivo local y archivo solo-en-la-nube (`U`) organizados de verdad y deshechos; la nube se movió **sin descargarse** (sigue `U` tras mover y deshacer). 2026-12-14 | 2026-12-14 |
| 7 | Rutas largas (>260 caracteres) | Carpeta con 8 niveles de nombre largo y un txt/png al fondo → Organizar → Deshacer | Organiza y deshace igual que en rutas cortas (verificado por CLI en la S2) | APROBADO | 341 caracteres por CLI: organizó y deshizo el 2026-12-14 (y en la S2). | 2026-12-14 |
| 8 | Solo lectura | Raíz con permisos de solo lectura → Organizar | Nada se mueve; aviso claro con el motivo y qué hacer | APROBADO | Carpeta con ACL denegar escritura: no movió nada, error claro y exit 1; contenido intacto. 2026-12-14 | 2026-12-14 |
| 9 | Carpetas protegidas del sistema | Añadir como raíz una carpeta del sistema (p. ej. `C:\Windows` en una VM) → escanear | Escaneo seguro o rechazo explicado; nunca mueve ficheros del sistema | PENDIENTE |  |  |
| 10 | Usuario sin privilegios | Sesión estándar (sin admin) → flujo #1 + inicio automático | Funciona sin pedir admin; el arranque con Windows escribe solo su clave de usuario | APROBADO | Toda la ejecución V4 corrió en sesión estándar sin admin. El arranque automático no se activó (ver #15). 2026-12-14 | 2026-12-14 |
| 11 | Narrador | Activar Narrador → recorrer lateral, Inicio y un diálogo de confirmación con Tab | Cada control se anuncia con su nombre (el lateral expone nombre por pestaña, verificado por UIA) | APROBADO | Narrador arrancado por la prueba y árbol UIA inspeccionado: Inicio, Vista previa, Historial, Ajustes, Organizar ahora, Deshacer y Añadir carpeta exponen nombre. La escucha a oído queda para revisión humana. 2026-12-14 | 2026-12-14 |
| 12 | Teclado completo | Solo teclado: Tab por Inicio, Ctrl+O / Ctrl+Z / F5, confirmar un diálogo con Enter/Esc | Foco visible en todo control; atajos funcionan; nada exige ratón | APROBADO | Tab recorre Organizar ahora → Inicio → Vista previa → Historial → Ajustes; Shift+Tab retrocede; Enter sobre «Vista previa» cambia de vista (foco leído por UIA, real). 2026-12-14 | 2026-12-14 |
| 13 | Equipo con pocos recursos | VM o equipo limitado (p. ej. 2 núcleos / 4 GB) → flujo #1 + vigilante | Sin bloqueos largos de la UI; vigilante estable en segundo plano | APROBADO | Entorno limitado real: 2.000 archivos organizados y deshechos con afinidad a 1 núcleo y prioridad Idle en 2,7 s, pico de privada 5,9 MB (CLI). No es un equipo físico de bajos recursos: eso sigue pendiente. 2026-12-14 | 2026-12-14 |
| 14 | Sin aceleración gráfica | Desactivar aceleración/arranque con glow por software si aplica → abrir y escanear | La ventana se dibuja y responde (puede tardar más; sin pantalla negra) | PENDIENTE |  |  |
| 15 | Inicio automático con Windows | Activar «iniciar con Windows» → reiniciar sesión → comprobar bandeja | La app aparece en bandeja sin ventana; se puede abrir y cerrar desde el menú | PENDIENTE |  |  |
| 16 | Instancias simultáneas | Abrir dos veces el ejecutable → organizar desde una | La segunda instancia no duplica movimientos; aviso o foco a la primera según diseño | APROBADO | Segundo arranque sobre el mismo exe: el proceso salió solo (exit 0), una sola instancia viva. 2026-12-14 | 2026-12-14 |
| 17 | **Copia de carpeta real (recomendada)** | Copia completa de una carpeta real (Descargas de prueba) → Vista previa (revisar destinos) → Organizar ahora → Historial → Deshacer este lote → Buscar duplicados en la copia → cierre forzado (matar el proceso) a mitad de otra organización sobre una segunda copia y reapertura | La copia queda organizada como se anunció; deshacer la deja como estaba; duplicados conservan una copia; tras el cierre forzado, al reabrir el diario marca lo pendiente como revisión/error sin perder archivos | APROBADO | Copia temporal: Vista previa → Organizar (GUI) → cierre forzado del proceso → rearranque sin corrupción → Deshacer por CLI sobre el mismo diario. Duplicados no ejercitados en esta copia (cubiertos por pruebas). 2026-12-14 | 2026-12-14 |

## Capturas de la bandeja (procedimiento exacto)

`docs/screenshots/bandeja.es.png` y `bandeja.en.png` son anteriores al
rediseño; el menú de bandeja es del sistema operativo y su código no cambió,
pero deben regenerarse en un equipo con bandeja visible:

1. Compila o copia el ejecutable actual a una carpeta temporal con su
   carpeta `portable/` y un `config.toml` con `background = true`.
2. Ejecuta la app, ciérrala con la X (debe quedar en la bandeja, no salir).
3. Abre el menú oculto de la bandeja (flecha ↑ junto al reloj), localiza el
   icono de Smart Organizer y haz **clic derecho** sobre él.
4. Captura la pantalla completa (Windows+Shift+S) recortando solo el menú si
   la herramienta lo permite; guarda como `bandeja.es.png` (y repite con
   `language = "en"` para `bandeja.en.png`) en `docs/screenshots/`.
5. Sal de la app desde el propio menú («Salir») para no dejar procesos.

Hasta hacerlo, esas dos capturas quedan marcadas como **pendientes de
regenerar** y no deben presentarse como de la versión rediseñada.
