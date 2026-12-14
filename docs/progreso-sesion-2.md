# Progreso — Sesión 2

Estado por fase. Se actualiza al terminar cada una.

## Preparación

- `git init` y commit `0f95ccf` con el estado de la Sesión 1 (sin historial
  previo en el zip).
- Medición «antes» con los binarios de la Sesión 1:
  `docs/rendimiento/rendimiento-sesion2-antes.md` (release gnu, 7.084.544 bytes).
- Equipo: Windows 11, `DESKTOP-9U3MDFQ`, i5-1145G7, 1920x1080 al 125 %.

## Fase 3 — Rendimiento

[x] Medir «antes»: reposo ok (measure.ps1).
[x] Medir carga de trabajo: escaneo, hashes, duplicados, historial, ajustes.
[x] Optimizar solo lo medido: canonizar cada carpeta una vez en el escaneo
    (1.230 -> 778 ms en 4.000 archivos). Sin cachés ni hilos.
[x] Medir «después»: 0,00 % de CPU en los cuatro estados; GUI 97,0 MB.

## Fase 4 — Interfaz

[x] Auditoría de pantallas y correcciones demostrables: aviso de revisión con
    envoltura y rutas, margen del índice de Ajustes, rutas truncadas con
    tooltip, hint de Apariencia, zoom de ventana con texto grande y textos de
    confirmación/duplicados corregidos.

## Fase 5 — Compatibilidad

[x] Ejecutar lo posible, documentar el resto como pendiente: rutas >260
    organizadas y deshechas por CLI, CLI completo, GUI oscuro/claro ES/EN,
    modo portable. OneDrive real y otros SO quedan para la sesión 3.

## Fase 6 — Calidad

[x] Revisión de duplicación, errores, pánicos evitables, código muerto.
    Hallazgo: el diario sin salto final perdía registros al anexar; corregido
    con prueba. fmt y clippy `-D warnings` limpios; 70 pruebas.

## Fase 7 — Documentación

[x] README es/en, docs, mediciones reales, TODO respetados: tablas de recursos
    rellenadas con la sesión 2 en ambos README, `docs/rendimiento.md` y
    `docs/checklist-pruebas.md`. URL/LICENSE/contacto siguen TODO, sin inventar.

## Fase 8 — Validación

[x] fmt, clippy, test, build-release.ps1, integridad. `build-release.ps1`
    falla con `linker link.exe not found` (msvc sin Build Tools, salida 101);
    `dist/` y `SHA256SUMS.txt` intactos y verificados por hash.

## Pendientes heredados de la Sesión 1

[x] Prueba y documentación del riesgo `settle` con destino ajeno del mismo tamaño.
[x] Comprobar que la UI lista como revisión manual los reciclados ambiguos.

Informe final: `docs/informe-sesion-2.md` (secciones A–I; H, decisiones diferidas).
