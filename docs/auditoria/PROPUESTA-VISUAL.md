# Propuesta visual — Smart Organizer (VISUAL-PROPUESTA)

Sin código modificado. Referencia: `docs/references/smart-organizer-concept.html`
(copia intacta del adjunto del dueño, SHA-256
`2362004ea5ac397a8d4daae1792937bb3d9133367d93368f949d7bd0abd1f9bb`).
Contraste medido con `docs/auditoria/contraste/contraste.py` →
`resultado.md` (156 pares). Línea base real: **70 pruebas** (la cifra 66 del
encargo es de la sesión 1; la sesión 2 añadió 4).

Clasificación: **[defecto]** real y corregible · **[inconsistencia]** dos
criterios conviviendo · **[mejora]** opcional justificable · **[conservar]**.

## A. Diagnóstico por pantalla

### Inicio (`src/ui/inicio.rs`)

- **[defecto]** La información se repite: carpeta activa aparece en el
  encabezado (chips), en el selector de la barra superior y en la barra de
  estado; el estado del vigilante, en la tarjeta de auto-organización, en el
  lateral (si lo hubiera) y en la barra inferior. El concepto también lo
  repite (chips + «Espacio activo» + barra inferior). Debe quedar una única
  fuente visible por dato (lo desarrolla el piloto).
- **[defecto]** «Espacio movido acumulado» no ayuda a decidir nada: es un
  contador histórico sin acción asociada. Fuera.
- **[inconsistencia]** El título usa 24 px; `DESIGN.md` fija títulos de sección
  a 22 px. El concepto sube a 25–30 px con `clamp`. Un solo tamaño: 22 px.
- **[mejora]** La tabla de actividad reciente del concepto envuelve destinos en
  varias líneas y la fila crece. La app ya resuelve esto en Historial con
  píldoras; en Inicio basta «N destinos» + detalle al abrir Historial.
- **[conservar]** Jerarquía sobria: título con el estado («9 archivos
  listos»), última organización, acciones a la derecha, actividad reciente.
  Nada del concepto la empeora; su franja de métricas y su columna derecha son
  prescindibles si la información ya está en portada (piloto lo decide con
  regla A/C del encargo).
- **[conservar]** «Organizar ahora» no es la acción primaria en portada cuando
  hay revisión pendiente: primero Vista previa (filosofía del producto y de
  `DESIGN.md`). El concepto lo pone como primario permanente en la barra
  superior: no se adopta.

### Vista previa (`src/ui/vista_previa.rs`)

- **[conservar]** Tabla densa con destino y tamaño, selección por fila y filtro
  por nombre. Es la pantalla de trabajo; velocidad de lectura manda.
- **[mejora]** Destino y ruta se truncan sin tooltip completo en todas las
  filas; unificar al patrón ya corregido en Ajustes (truncar + texto completo
  al pasar el ratón, solo cuando se recorta).
- **[inconsistencia]** Alturas de fila ligadas a densidad (32/42 px) conviven
  con filas fijas de 128 px en Historial: cada módulo tiene su función, pero
  el criterio debe ser «una fila = una línea lógica» en ambas.

### Historial (`src/ui/historial.rs`)

- **[conservar]** Píldoras por lote (archivos, bytes, papelera, deshecho,
  revisión) y «Deshacer este lote»: dice la verdad sin adornos.
- **[defecto]** (corregido en la sesión 2) un lote en revisión podía no mostrar
  su etiqueta si el diario quedaba sin salto final. Cerrado con prueba.
- **[mejora]** La etiqueta de revisión ya existe; el piloto no toca Historial.

### Organizar (`src/ui/organizar.rs`) y Reglas (`src/ui/reglas.rs`)

- **[inconsistencia]** La pestaña «Organizar» reutiliza el editor de reglas
  titulado «Avanzado», duplicando Ajustes > Reglas especiales. Es decisión
  diferida conocida (informe S2, H): en la expansión se propone renombrar o
  unificar, sin inventar módulos nuevos.
- **[conservar]** Grupos con carpeta, tipos y conmutador «Activo»; el menú de
  acciones por grupo resuelve sin botones permanentes.

### Duplicados (`src/ui/duplicados.rs`, sección de Ajustes)

- **[conservar]** «Conservar» preseleccionado por antigüedad, rutas completas
  legibles, confirmación antes de enviar a la papelera. El flujo es el correcto.
- **[mejora]** El resumen «1 grupos» ya se corrigió a «1 grupo» (sesión 2).

### Ajustes (`src/ui/ajustes.rs`)

- **[conservar]** Índice lateral con secciones y tarjetas por tema; es la
  pantalla más densa y funciona en 900x560.
- **[defecto]** (corregidos en la sesión 2) índice pegado al contenido, rutas
  de Avanzado desbordando la tarjeta, subtítulo de Apariencia repetido.
- **[inconsistencia]** El índice de Ajustes lleva margen derecho interior de
  18 px añadido en la S2; el lateral principal usa otro criterio. Unificar el
  espaciado lateral en la expansión.

### Primer arranque / bandeja / diálogos

- **[conservar]** Asistente inicial breve, bandeja sin ventana propia y
  diálogos de confirmación centrados con Cancelar a la izquierda. El `toast`
  flotante del concepto no se adopta: `DESIGN.md` anuncia el éxito en la barra
  de estado, sin emergentes.

## B. Sistema de diseño propuesto

Casi todo ya existe y está medido; la propuesta **consolida**, no reinventa.
Token = valor actual de `theme.rs` salvo donde se indica.

### Paleta (conservar, ya pasa AA)

| Rol | Oscuro | Claro |
| --- | --- | --- |
| Fondo | `#171717` | `#f7f7f8` |
| Superficie | `#1f1f1f` | `#ffffff` |
| Superficie alternativa | `#262626` | `#efeff1` |
| Texto | `#e8e8e8` (14,63/fondo) | `#171717` (16,75 aprox.) |
| Secundario | `#a3a3a3` (6,53/superficie) | `#525252` (7,81 aprox.) |
| Error (texto) | `#f87171` (5,96) | `#b91c1c` |
| Éxito (texto) | `#22c55e` (7,23) | `#15803d` |
| Borde de control | `#8a8a8a` (4,38/fondo) | `#737373` (4,13) |

El concepto usa exactamente esta paleta oscura: acierto suyo y nuestro. Su
tema claro no existe; no se deriva del concepto, se conserva el actual, que ya
pasa AA en los 156 pares medidos salvo el punto siguiente.

### Acentos (derivar, no fijar)

Hoy hay 4 acentos y `accent_pair` ya deriva el tono de texto/acento hasta
4,5:1 contra `#262626` (oscuro) o `#efeff1` (claro). Valores medidos:

| Acento | Relleno | Texto oscuro | Texto claro | Sobre relleno |
| --- | --- | --- | --- | --- |
| Azul | `#2563eb` | `#5c8af0` | `#2563eb` | blanco (5,17) |
| Verde | `#15803d` | `#50a06e` | `#147a3a` | blanco |
| Morado | `#6d28d9` | `#a77ee8` | `#6d28d9` | blanco |
| Ámbar | `#b45309` | `#c77e46` | `#ab4f09` | blanco |

`DESIGN.md` solo documenta el azul fijo (`#60a5fa`/`#1d4ed8`): desactualizado
frente al código. La propuesta es documentar la **derivación** (como en la
tabla), no cuatro hexadecimales nuevos.

### Correcciones de contraste que exige la medición

1. **Sin gris `subtle` para texto.** `#777777` del concepto: 4,00:1 sobre
   `#171717` y 3,68:1 sobre `#1f1f1f` — no llega a AA. Textos secundarios y
   leyendas usan `muted` (6,53:1). Si alguna vez hace falta un tercer nivel,
   el mínimo medido es `#888888` (oscuro, 4,65:1) y `#757575` (claro, 4,61:1);
   se propone **no crear ese token** y vivir con dos niveles de texto.
2. **Foco visible con el tono derivado, no con el relleno.** Hoy
   `focus = accent`; con el morado en oscuro el relleno da 2,52:1 contra el
   fondo y 2,32:1 contra la superficie (no llega a 3:1 como componente). El
   tono de texto derivado (`#a77ee8`) sí supera 3:1 con holgura. Propuesta:
   el anillo de foco usa el acento derivado en ambos temas; el relleno no
   cambia. Es el único par de la app actual que no cumple.
3. **Líneas del concepto fuera.** `#343434` (1,44:1) y `#555555` (2,40:1)
   como borde de control no llegan a 3:1. Se conservan el borde de control
   medido (≥4,13:1) y la `hairline` decorativa al 19 %, que nunca es el único
   indicador de nada. El separador `#606060` entre textos (2,85:1) se sustituye
   por el `muted` existente o por espacio, nunca por ese gris.
4. Resto del concepto medido y válido: `#929292` en encabezados (5,30–5,76:1),
   atajos `#888888` sobre `#191919` (4,96:1) y la franja «ready»
   (`#aebed4`/`#e6edf8` sobre `#1d2633`, 8,07/12,95:1) — aunque su fondo
   azulado es un tono nuevo de superficie a aprobar expresamente, no por
   defecto (ver C).

### Tipografía, espacio y forma

- **Tipografía:** Segoe UI del sistema (ya instalada por `install_system_fonts`),
  base 13 px, título de página 22 px en todas las pantallas (hoy Inicio usa
  24 px: se unifica), tarjeta 13–15 px, tabla 12 px, micro-etiquetas 11 px en
  mayúsculas **sin** tracking amplio (el tracking de 0,8 px del concepto se
  descarta: complica la lectura en español). Monoespaciada solo para rutas.
- **Espaciado:** escala actual 4/8/12/16/24/32. Nada nuevo.
- **Radios:** 4 px general, 6 px solo botón primario (`DESIGN.md`). Se
  descartan el 8 px de ventana, el 5 px de marca, el 3 px de etiqueta y el 2 px
  de barra activa del concepto: un radio por rol, no por pieza.
- **Bordes:** 1 px. Sin sombras (ya es así; el concepto tampoco las usa).

### Componentes y estados

- **Botones:** primario (relleno de acento, radio 6) solo cuando hay algo que
  confirmar; secundario con borde de control; enlace de texto en acento
  derivado. Sin «Organizar ahora» primario permanente: con revisión pendiente
  manda Vista previa.
- **Campos y selects:** superficie alternativa, borde de control ≥3:1, foco con
  anillo derivado. El selector de carpeta del concepto no existe como tal en
  la app (las carpetas son chips y lista en Ajustes): no se crea.
- **Tablas:** una línea por fila, rutas truncadas con texto completo accesible,
  «N destinos» cuando haya varios, alineación tabular. Filas de 32/42 px según
  densidad.
- **Navegación:** lateral con etiquetas de texto primero (Inicio, Vista previa,
  Historial, Organizar, Ajustes); iconos `Painter` solo donde ya hay glifo
  (carpeta, deshacer, papelera). El icono por pestaña del concepto es
  **[mejora]** opcional del piloto — si se adopta, se dibuja con `Painter` en
  trazo 1,5 px, sin fuente de iconos. Separador entre espacio de trabajo y
  ajustes: aceptable como línea `hairline`, sin etiqueta «Espacio de trabajo»
  en 10 px (redundante con las propias etiquetas).
- **Estados:** hover = cambio de relleno (sin desplazamiento), foco = anillo
  2 px derivado, deshabilitado = texto secundario + motivo en la barra de
  estado o tooltip, error = texto de error + frase «qué pasó y qué hacer»,
  éxito = aviso en barra de estado. Sin `toast` flotante.
- **Progreso:** la barra de actividad existente en escaneo/búsqueda; sin
  repintado continuo en reposo (ya es el comportamiento: repintar al cambiar
  estado).
- **Animación:** MOTION 1 se conserva: solo hover/foco instantáneos. Las
  transiciones CSS del concepto (0,12 s) no se replican; en egui equivalen a
  parpadeo innecesario en una utilidad que se abre por segundos.

## C. Tabla de cambios

| Elemento actual | Propuesta | Motivo |
| --- | --- | --- |
| Paleta oscura/clara de `theme.rs` | **No modificar** | Ya pasa AA en 156 pares; el concepto confirma la oscura y la clara es suya |
| Gris de texto secundario `#a3a3a3`/`#525252` | **No modificar**; no crear token `subtle` | El `#777777` del concepto no llega a AA (4,00/3,68) |
| Acentos azul/verde/morado/ámbar con derivación | Documentar la derivación por acento y tema (tabla B) | `DESIGN.md` solo cubre el azul fijo; el código ya deriva |
| Anillo de foco = relleno de acento | Anillo = acento derivado (≥3:1 siempre) | Morado en oscuro: 2,52:1 como componente, no cumple |
| Radios 4/6 px actuales | **No modificar**; rechazar 2/3/5/8 del concepto | Un radio por rol; el 8 px ablanda la ventana |
| Título de Inicio a 24 px | Unificar a 22 px en todas las pantallas | Escala de `DESIGN.md`; el `clamp` 25–30 del concepto encarece el mínimo 900x560 |
| Info repetida (carpeta, vigilante) en Inicio | Una única aparición visible por dato | Defecto real; lo concreta el piloto, prohibido repetir por decoración |
| «Espacio movido acumulado» y métricas de relleno | Eliminar/no adoptar | Sin pregunta del usuario detrás; el concepto las trae de ejemplo |
| Columna derecha «Espacio activo/Configuración» | No adoptar por defecto; el piloto decide con datos reales | Duplica chips e índice; dos columnas no son obligación |
| Franja «Preparado para revisar» (`#1d2633`) | **[mejora]** opcional: reutilizarla solo si el piloto la necesita, con tokens de superficie actuales | Introduciría una superficie azulada nueva sin función distinta de la tarjeta de aviso existente |
| Tabla de actividad con destinos envolventes | «N destinos» + detalle en Historial | Filas de una línea; sin ocultar información (Historial es la consulta) |
| `toast` flotante del concepto | No adoptar | `DESIGN.md`: el éxito se anuncia en la barra de estado |
| Transiciones 0,12 s del concepto | No adoptar (cambio instantáneo) | MOTION 1: la app informa, no anima |
| Icono por pestaña (SVG en el concepto) | **[mejora]** opcional del piloto, dibujado con `Painter` 1,5 px | Consistencia con la iconografía existente; nada de fuentes nuevas |
| Etiqueta «Concepto visual» (9 px) | **Prohibida en la app** | Es metadato del mockup, no de la aplicación |
| Datos de ejemplo (24 archivos, 576 KB, fechas) | **Prohibidos en la app** | Todo dato saldrá del estado real; el concepto solo habla de composición |
| Ventana mínima 900x560 y escalado por zoom (S2) | **No modificar** | Con texto grande la ventana crece en píxeles físicos; el concepto no define ventana mínima |
| Temas, 4 acentos, 3 tamaños de texto, 2 densidades | **No simplificar ni quitar** | Opciones vigentes del producto; el concepto solo pinta el caso oscuro/azul/13 px |
| Lógica de organización, diario, vigilante, papelera | **Intacta en toda la evolución** | mandato del encargo; lo visual no toca el comportamiento |

## D. Contraste medido

Script `docs/auditoria/contraste/contraste.py`, tabla completa en
`resultado.md` (156 pares: 2 temas × 4 acentos × pares de texto/componente,
más los colores propios del concepto). Umbrales: texto 4,5:1; grande y
componentes 3:1.

Resumen de los 8 únicos fallos:

| Par | Ratio | Umbral | Corrección propuesta |
| --- | ---: | ---: | --- |
| Relleno morado `#6d28d9` sobre fondo oscuro (foco/borde) | 2,52 | 3,0 | Foco con acento derivado `#a77ee8` |
| Relleno morado sobre superficie oscura | 2,32 | 3,0 | Ídem |
| (duplicado foco) morado/fondo | 2,52 | 3,0 | Ídem |
| `#777777` subtle sobre `#171717` | 4,00 | 4,5 | Sin token subtle; usar `muted` |
| `#777777` sobre `#1f1f1f` | 3,68 | 4,5 | Ídem (si terciario: `#888888`, 4,65) |
| Separador `#606060` sobre fondo | 2,85 | 4,5 | Texto `muted` o espacio |
| Línea `#343434` sobre fondo | 1,44 | 3,0 | Borde de control medido |
| Línea fuerte `#555555` sobre fondo | 2,40 | 3,0 | Ídem |

Todo lo demás de la app actual pasa AA en ambos temas y con los cuatro
acentos, incluidos texto sobre relleno de acento (blanco, 5,17:1 en azul) y
los tonos derivados de texto de acento (mínimo medido: azul en oscuro sobre
superficie alternativa, 4,58:1).

## E. Compatibilidad con DESIGN.md

Se conservan sus principios: identidad sobria sin adornos, diales
ENERGY/RHYTHM/MOTION en 1, paleta como fuente de verdad, acento con uso
restringido, tipografía del sistema, radios 4/6, espacio 4–32, estados sin
animación, iconos `Painter` de 1,5 px y las decisiones ya tomadas con el
dueño (tildes en destinos, oscuro por defecto, botón primario solo al
confirmar). Ningún principio se contradice en esta propuesta.

Discrepancias detectadas entre `DESIGN.md` y el código — se proponen
corregir **al aprobar el piloto**, nunca en silencio ni ahora:

1. La tabla de paleta solo documenta el acento azul fijo; el código deriva el
   tono por acento y tema. Sustituirla por la tabla de derivación de la
   sección B.
2. El anillo de foco documentado (`#93c5fd`) ya no es el del código
   (`focus = accent`). Con la corrección D.2, documentar «anillo = acento
   derivado».
3. `DESIGN.md` cita ventana 1100x600 y mínimo 860x520; el código usa
   1180x720 por defecto y mínimo 900x560 (multiplicado por el zoom de texto
   desde la sesión 2). Alinear el documento con el código al aprobar el piloto.

**Parada.** Esta tarea no modifica código. Siguiente tarea exacta:
`VISUAL-PILOTO`, solo si la propuesta queda aprobada.
