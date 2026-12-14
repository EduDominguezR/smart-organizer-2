# Evaluación visual final (v3)

Capturas reales antes/después en esta carpeta (`antes-inicio.es.png` de la
compilación RC; `despues-inicio.es.png` y `despues-inicio-tras-revisar.es.png`
de la compilación v3, más `despues-vista.es.png`). Criterio: solo se conserva
lo que mejora objetivamente.

| Pantalla | Jerarquía | Claridad | Espaciado | Consistencia | Accesibilidad | Veredicto |
| --- | --- | --- | --- | --- | --- | --- |
| Inicio | «Organizar ahora» discreto antes de revisar y destacado al volver de Vista previa; «Añadir carpeta» secundaria; la franja manda con «Vista previa» | Métricas abiertas sin tarjetas; actividad y gráfico como secciones con divisor | Sin cambios de escala (4–32) | Misma paleta/tipografía; iconos laterales de 18 px | Nombre accesible restaurado en el piloto; foco derivado | **Conservar** (capturas después) |
| Barra superior | Carpeta activa a la izquierda; acciones a la derecha | Fuera nombre+versión repetidos de la barra del sistema | Altura sin cambios | Chip de carpeta existente reutilizado | Iconos compactos con tooltip conservados | **Conservar** |
| Vista previa | «Organizar ahora (N)» sigue siendo primaria dentro de la pantalla de revisión | Destino truncado con tooltip ya existente | Sin cambios | Sin cambios | Sin cambios | **Sin cambios** (verificado) |
| Historial | «Deshacer este lote» secundaria por fila | Máx. 3 destinos + «+N» sin envolver | Filas de una línea lógica | Píldoras existentes | Tooltip con el detalle completo | **Conservar** (ya aplicado en expansión) |
| Reglas especiales | Título honesto con su contenido | Sin cambios estructurales | Sin cambios | Icono de pestaña de sliders | Sin cambios | **Sin cambios** |
| Duplicados | «Conservar» preseleccionado; enviar a papelera en rojo discreto | Sin cambios | Sin cambios | Sin cambios | Sin cambios | **Sin cambios** |
| Ajustes / Apariencia | Índice con el mismo margen que el lateral principal | Aviso AA de acento conservado | Unificado | Unificado | Foco derivado en todos los controles | **Conservar** |
| Bandeja | Menú del sistema operativo | — | — | — | — | **Sin cambios** (capturas pendientes de regenerar, ver matriz manual) |

Descartado en esta fase por no mejorar objetivamente: más iconos nuevos,
animaciones de transición, tarjetas adicionales y cualquier cambio de tokens
de `DESIGN.md` distinto de la barra superior y las superficies de Inicio.

## Actualización V4 (2026-12-14)

- Las capturas de Inicio/Vista previa de esta carpeta siguen representando el
  producto: el código visual no cambió desde entonces.
- **Bandeja:** no se pudo capturar el menú en este equipo (el dock
  personalizado del usuario oculta la bandeja clásica del sistema). Sí se
  verificó el comportamiento: al cerrar la ventana con `background = true`
  la app permanece en bandeja con su vigilante (2 procesos propios), y el
  procedimiento exacto de captura queda en `docs/prueba-manual-matriz.md`.
  Las capturas `bandeja.*.png` de `docs/screenshots/` siguen siendo las
  anteriores al rediseño (el menú del sistema y su código no cambiaron).
- **Escalado:** el equipo está al 125 % (todas las capturas). Al 100 % y 150 %
  queda **pendiente** cambiar la escala del sistema y repetir (la ventana ya
  estaba verificada con texto grande/mínimo en la sesión 2).

## Actualización V4.1 (2026-12-14)

- **Bandeja:** nuevo intento con el escritorio visible (dock personalizado
  del usuario en vez de la barra clásica de Windows): el icono de la app no
  es alcanzable en esa superficie. El comportamiento sí se verificó (al
  cerrar con `background = true` la GUI y su vigilante siguen vivos); la
  captura del menú sigue **pendiente** con el procedimiento de la matriz.
- **Escalado 100 %:** intentado con override por aplicación `DPIUNAWARE`
  sobre la copia de prueba: sin efecto (conciencia por monitor del binario);
  el valor del registro se retiró. Sigue pendiente cambiar la escala global.
- **Teclado:** verificado con foco real (Tab/Shift+Tab/Enter por UIA) — ver
  `docs/prueba-manual-matriz.md` fila 12.
