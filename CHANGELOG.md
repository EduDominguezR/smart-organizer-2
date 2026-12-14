# Registro de cambios

Hechos verificables del historial Git (sin fechas de publicación ni versiones
inventadas). La versión del paquete es `0.1.0` (`Cargo.toml`); los
ejecutables de `dist/` corresponden aún al estado inicial de la sesión 1.

## Sin publicar — evolución visual, rendimiento y optimización

- Piloto de Inicio y expansión visual aprobados (tags `fase-piloto`,
  `fase-expansion`): Inicio de una sola columna con iconos laterales,
  métricas de decisión, franja de revisión, foco accesible con el tono
  derivado del acento, Historial con «+N» destinos y pestaña
  «Reglas especiales».
- Rendimiento y calidad (tag `fase-s2`): escaneo optimizado medido en la
  sesión 2 (canonización por carpeta), rutas largas >260 verificadas,
  diario robusto ante cortes sin salto final y medición RC.
- Documentación y candidato (tag `fase-rc`): capturas reales regeneradas y
  tablas de recursos con mediciones reales en ambos README.
- Optimización de código (tags `opt-etapa-2`…`4`): inventario, eliminación
  de código muerto (−31 líneas) y unificación de `folder_name`; medición
  `opt` sin regresión, sin cambios de velocidad aplicados.
- Higiene de repositorio: `.gitattributes` con CRLF para `.ps1` y binarios
  para `.exe`/`.png`/`.ico`; mediciones movidas a `docs/rendimiento/`.

## 0.1.0 — estado inicial (sesión 1)

- Seguridad de archivos, diario con recuperación, vigilante supervisado y
  duplicados que no destruyen la última copia válida (primer commit
  `0f95ccf`, 66 pruebas en su línea base).
- Correcciones de la sesión 2 técnica sobre esa base: riesgo `settle` con
  destino del mismo tamaño cubierto por prueba, reciclados ambiguos como
  revisión manual visible, interfaz corregida en pantalla y documentación
  con mediciones reales.
