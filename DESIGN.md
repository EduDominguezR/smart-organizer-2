# Dirección visual

Sale de las dos capturas que entregó el dueño del producto. Este archivo solo
transcribe esa dirección: no inventa identidad ni agrega elementos nuevos.

```
Dial: ENERGY 1 / RHYTHM 1 / MOTION 1
```

## Identidad

Herramienta de escritorio para alguien que descarga archivos al escritorio y
quiere que se ordenen sin miedo a perder nada. No es un panel de administración:
es una ventana que dice la verdad sobre lo que va a pasar y deja deshacer.

Personalidad: sobria, directa, sin adornos. La app no celebra ni anima; informa y
confirma. Cuando algo falla, explica qué pasó, qué se hizo para proteger los
archivos y qué puede hacer la persona.

## Por qué los diales en 1

La tarea principal es escanear listas y confirmar movimientos. La uniformidad
entre pantallas hace que la segunda visita no requiera reaprender dónde está cada
cosa. ENERGY 1 y RHYTHM 1 son una decisión, no un descuido: en una utilidad que se
abre por segundos, mover la jerarquía de sitio cuesta más de lo que aporta.

MOTION 1 significa estados de hover y foco, nada más. Sin pulsos, sin bucles, sin
animaciones de entrada. El repintado ocurre cuando llega un evento o cuando la
persona interactúa.

## Paleta

Los ratios están calculados con la fórmula WCAG 2.x, no estimados a ojo. Todos los
pares de texto pasan AA (4,5:1) y los bordes de control pasan 3:1. El color de
acento se puede cambiar; el texto del acento se calcula contra la superficie más
clara del tema para no bajar de 4,5:1.

| Rol | Oscuro | Claro | Ratio |
| --- | --- | --- | --- |
| Fondo de app | `#171717` | `#f7f7f8` | |
| Superficie (tarjeta, tabla) | `#1f1f1f` | `#ffffff` | |
| Superficie alternativa | `#262626` | `#efeff1` | |
| Texto principal | `#e8e8e8` | `#171717` | 14,63 / 16,75 |
| Texto secundario | `#a3a3a3` | `#525252` | 6,53 / 7,81 |
| Acento, relleno | el elegido, con texto blanco u oscuro segun contraste | igual | ≥ 4,5 (sobre-acento) |
| Acento, texto y enlaces | tono derivado por acento (tabla siguiente) | tono derivado | ≥ 4,5 |

El tono de texto del acento no es fijo: se deriva mezclando el relleno hacia
blanco (oscuro) o negro (claro) hasta llegar a 4,5:1 contra la superficie
alternativa del tema. Valores medidos:

| Acento | Relleno | Texto oscuro | Texto claro |
| --- | --- | --- | --- |
| Azul | `#2563eb` | `#5c8af0` | `#2563eb` |
| Verde | `#15803d` | `#50a06e` | `#147a3a` |
| Morado | `#6d28d9` | `#a77ee8` | `#6d28d9` |
| Ámbar | `#b45309` | `#c77e46` | `#ab4f09` |
| Error, texto | `#f87171` | `#b91c1c` | 5,96 / 6,47 |
| Éxito, texto | `#22c55e` | `#15803d` | 7,23 / 5,02 |
| Borde de control | `#8a8a8a` | `#737373` | 4,38 / 4,13 |
| Anillo de foco | tono derivado del acento | igual | ≥ 3:1 (componente) |

Dos ajustes sobre las capturas, obligados por contraste: el azul `#2563eb` sirve
como relleno pero no como texto, y el rojo de texto sube a `#f87171` porque
`#dc2626` no llega a AA.

Uso del acento: botón primario, pestaña activa y barra de progreso. Nada más. Si
el acento aparece en todos los bordes, deja de señalar el siguiente paso. Los
colores de categoría son solo para el gráfico y la leyenda; no cambian el color
de los botones.

## Tipografía

Tipografía del sistema. En Windows se carga Segoe UI desde `C:\Windows\Fonts`; si
no está, egui usa su fuente incluida. En macOS y Linux se usa la que resuelva el
entorno. Razón: la app tiene que verse nativa en la máquina donde vive, y una
familia empaquetada suma peso al binario sin mejorar la lectura de tablas densas.

Tamaño base 13 px, títulos de sección 22 px, encabezados de tarjeta 18 px,
etiquetas de tabla 12 px. Las micro-etiquetas de sección van en mayúsculas a
11 px, sin tracking amplio. Sin monoespaciada decorativa; la monoespaciada solo
aparece en rutas y datos técnicos.

## Forma y espacio

Radio de 4 px en tarjetas, campos, píldoras y botones; 6 px solo en el botón
primario. Un solo radio en todo produciría el efecto pastilla que se ve en
cualquier plantilla. Bordes de 1 px, sin sombras: la jerarquía la hace el color de
superficie, no la elevación.

Escala de espacio 4, 8, 12, 16, 24, 32. Las filas de tabla miden 32 px en densidad
compacta y 42 px en cómoda. La ventana abre a 1180 x 720 y no baja de 900 x 560
(puntos lógicos; ambos se multiplican por el factor de zoom del tamaño de texto
para que el texto grande no recorte el contenido).

## Estados

- Hover: cambia el relleno de la superficie, no el tamaño.
- Foco: anillo visible de 2 px, también con teclado.
- Deshabilitado: texto secundario y sin relleno de acento. Nunca se oculta una
  acción que existe; se explica por qué no está disponible.
- Error: texto rojo, borde de 1 px y una frase con qué pasó y qué hacer. No se
  usan iconos de alerta ni animaciones.
- Éxito: se anuncia en la barra de estado, sin ventanas emergentes.

## Iconos

Glifos dibujados con `egui::Painter` en trazo de 1,5 px. Sin fuente de emoji y sin
librería externa. Solo aparecen donde reemplazan una palabra repetida (papelera,
carpeta, deshacer); el resto del texto va sin icono.

## Decisiones tomadas con el dueño

- Carpetas destino con tilde: `Imagenes` pasa a `Imágenes`, `Musica` a `Música`.
  Las variantes sin tilde se aceptan como alias al leer configuración vieja.
- La flecha de la barra inferior se quita: `Ver detalle` ya lleva al mismo sitio.
- El tema oscuro es el de por defecto porque la app se abre muchas veces al día
  junto a otras ventanas oscuras, y no porque lo oscuro se vea técnico. El tema
  claro existe y se verifica con la misma tabla de contraste.
- El selector de idioma cambia toda la interfaz, incluidos avisos y errores, y se
  guarda en `config.toml`.
- El tamaño de texto y la densidad son globales; no se mezclan tamaños distintos
  en la misma pantalla.
- El botón primario solo aparece cuando hay algo que confirmar. Si la vista previa
  está vacía, se muestra deshabilitado y con el motivo en la barra de estado.

## Registro de cambios visuales

- 2026-12-14 — Refinamiento v3: la barra superior deja de repetir nombre y
  versión (ya están en la barra del sistema) y muestra a la izquierda la
  carpeta activa; «Organizar ahora» solo se destaca tras revisar el lote en
  Vista previa (antes, discreto pero accionable) y «Añadir carpeta» pasa a
  secundaria en Inicio; Actividad reciente, Archivos por grupo y las métricas
  de decisión son secciones abiertas con divisores en vez de tarjetas. La
  franja de revisión y el resto de tokens no cambian.
- 2026-12-14 — Piloto de Inicio (propuesta visual aprobada): iconos por pestaña
  dibujados con `egui::Painter` (trazo 1,5 px), Inicio a una sola columna sin
  repetir carpeta activa ni quitar métricas útiles (solo pendientes de revisión
  y última organización; fuera «espacio movido» y «reglas activas»), franja de
  revisión pendiente con la superficie alternativa existente y Vista previa como
  acción primaria, título de página a 22 px, actividad reciente en una línea con
  «N destinos», anillo de foco con el tono derivado del acento (corrección D.2:
  el relleno morado en oscuro no llegaba a 3:1) y corrección de las tres
  discrepancias entre este documento y el código (acentos derivados, foco y
  tamaño de ventana). La pestaña avanzada se renombra a «Reglas especiales» en
  el lateral: su contenido es el editor de reglas, no la acción de organizar.
- 2026-12-14 — Expansión visual: Historial muestra como máximo tres destinos por
  lote y el resto como «+N» con el detalle en tooltip (una fila por lote, sin
  envolver); la pantalla avanzada pasa a titularse «Reglas especiales» y el
  índice de Ajustes usa el mismo margen lateral que la navegación principal.
  Vista previa ya truncaba con tooltip al recortar (verificado, sin cambios).
- 2026-12-13 — Sesión 2 técnica: aviso de revisión con rutas, truncado de rutas
  largas en Ajustes, margen del índice lateral, hint de Apariencia, textos de
  confirmación y ventana escalada con el zoom de texto. Sin tocar este contrato.
