# Piloto visual — Inicio (justificación y evidencia)

Cambios, decisión a decisión. Solo Inicio y el lateral `nav_bar`; sin tocar
lógica de archivos, diario ni vigilante.

1. **Iconos por pestaña (Painter, 1,5 px):** `widgets::TabIcon` con glifos
   propios (casa, vista previa, historial, reglas, ajustes) dibujados en
   `nav_entry`. Sin fuente de iconos ni dependencias.
2. **Una sola columna:** Inicio no tenía columna derecha en la app; se
   confirma que no se crea. La carpeta activa deja de repetirse (fuera los
   chips del encabezado; la fuente visible es el selector de la barra superior
   y el conteo de la barra de estado).
3. **Franja «Preparado para revisar»:** superficie alternativa existente
   (`surface_alt`), sin azul nuevo, con «Vista previa» como botón primario.
   «Organizar ahora» sigue en la barra superior pero no se presenta antes de
   revisar en Inicio.
4. **Métricas de decisión:** fuera «Espacio movido» y «Reglas activas»; quedan
   «Pendientes de revisión» y «Última organización» (su etiqueta sale de
   `Key::LastOrganize`, ya existente). El gráfico por grupo se conserva: ayuda
   a decidir reglas y no es relleno.
5. **Foco D.2:** `palette.focus = accent_text` (derivado) y borde de 1 px del
   botón primario con el mismo tono. Contraste regenerado:
   `docs/auditoria/contraste/` (172 pares; fallos restantes solo en colores
   del concepto no adoptados y en el par informativo relleno/fondo morado,
   cuyo identificador real es ahora el borde derivado ≥3:1).
6. **`DESIGN.md`:** corregidas acentos derivados, anillo de foco y tamaño de
   ventana; añadido el registro de cambios visuales.
7. **Nombre del lateral:** la pestaña avanzada pasa a llamarse «Reglas
   especiales» (`TabOrganize`): su contenido es el editor de reglas. El orden
   no cambia (Inicio, Vista previa, Historial, Reglas especiales, Ajustes) y
   ningún otro flujo se rompe (el enlace desde Ajustes usa la misma clave).
8. Título de página a 22 px; actividad reciente en una línea («N destinos»,
   tooltip de fila truncada vía `Label::truncate`); fuera la flecha de texto
   «→» del estado vacío.

## Capturas (reales, GUI en vivo)

- Antes: `antes-inicio.es.png`, `antes-inicio.en.png` (de `docs/screenshots/`).
- Después: `despues-inicio.es.png` (oscuro ES, acento azul por defecto) y
  `despues-inicio.en.png` (claro EN, texto grande, densidad compacta, acento
  morado, ventana lógica 900x560). Datos sembrados en carpeta portable
  temporal (nada del perfil real del usuario).
- Matriz no capturada (documentada): los otros acentos y tamaños se cubren
  con la tabla de contraste calculada (4 acentos × 2 temas) y con la matriz
  GUI de la sesión 2; el foco por teclado usa el anillo derivado (código y
  contraste), pendiente de Tab manual en la sesión 3.
