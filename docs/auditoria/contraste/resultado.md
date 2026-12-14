# Contraste medido — Smart Organizer (script: contraste.py)

Fórmula WCAG 2.x (misma que `theme.rs`). Texto normal ≥ 4,5:1; texto grande
y componentes/foco ≥ 3:1. Los pares de texto de la app deben pasar 4,5:1.

Gris terciario propuesto: oscuro `#888888`, claro `#757575` (mínimo que supera 4,6:1 sobre la superficie de su tema; el `#777777` del concepto no llega).

## Fallos

| Tema | Acento | Par | Texto | Fondo | Ratio | Umbral |
| --- | --- | --- | --- | --- | ---: | ---: |
| oscuro | morado | relleno/fondo (componente) | #6d28d9 | #171717 | 2.52 | 3.0 |
| oscuro | morado | relleno/superficie (componente) | #6d28d9 | #1f1f1f | 2.32 | 3.0 |
| concepto | - | subtle #777/fondo | #777777 | #171717 | 4.00 | 4.5 |
| concepto | - | subtle #777/superficie | #777777 | #1f1f1f | 3.68 | 4.5 |
| concepto | - | separador #606060/fondo | #606060 | #171717 | 2.85 | 4.5 |
| concepto | - | linea #343434/fondo | #343434 | #171717 | 1.44 | 3.0 |
| concepto | - | linea-fuerte #555555/fondo | #555555 | #171717 | 2.40 | 3.0 |

## Tabla completa

| Tema | Acento | Par | Texto | Fondo | Tipo | Ratio | Estado |
| --- | --- | --- | --- | --- | --- | ---: | --- |
| oscuro | azul | texto/fondo | #e8e8e8 | #171717 | texto | 14.63 | OK |
| oscuro | azul | texto/superficie | #e8e8e8 | #1f1f1f | texto | 13.45 | OK |
| oscuro | azul | texto/superficie-alt | #e8e8e8 | #262626 | texto | 12.35 | OK |
| oscuro | azul | secundario/fondo | #a3a3a3 | #171717 | texto | 7.11 | OK |
| oscuro | azul | secundario/superficie | #a3a3a3 | #1f1f1f | texto | 6.53 | OK |
| oscuro | azul | secundario/sup-alt | #a3a3a3 | #262626 | texto | 6.00 | OK |
| oscuro | azul | error/fondo | #f87171 | #171717 | texto | 6.48 | OK |
| oscuro | azul | error/superficie | #f87171 | #1f1f1f | texto | 5.96 | OK |
| oscuro | azul | exito/fondo | #22c55e | #171717 | texto | 7.87 | OK |
| oscuro | azul | exito/superficie | #22c55e | #1f1f1f | texto | 7.23 | OK |
| oscuro | azul | acento-texto/fondo | #5c8af0 | #171717 | texto | 5.42 | OK |
| oscuro | azul | acento-texto/superficie | #5c8af0 | #1f1f1f | texto | 4.98 | OK |
| oscuro | azul | acento-texto/sup-alt | #5c8af0 | #262626 | texto | 4.58 | OK |
| oscuro | azul | sobre-acento/relleno | #ffffff | #2563eb | texto | 5.17 | OK |
| oscuro | azul | relleno/fondo (componente) | #2563eb | #171717 | componente | 3.47 | OK |
| oscuro | azul | relleno/superficie (componente) | #2563eb | #1f1f1f | componente | 3.19 | OK |
| oscuro | azul | foco=acento-derivado/fondo | #5c8af0 | #171717 | componente | 5.42 | OK |
| oscuro | azul | foco=acento-derivado/superficie | #5c8af0 | #1f1f1f | componente | 4.98 | OK |
| oscuro | azul | borde-primario/fondo | #5c8af0 | #171717 | componente | 5.42 | OK |
| oscuro | verde | texto/fondo | #e8e8e8 | #171717 | texto | 14.63 | OK |
| oscuro | verde | texto/superficie | #e8e8e8 | #1f1f1f | texto | 13.45 | OK |
| oscuro | verde | texto/superficie-alt | #e8e8e8 | #262626 | texto | 12.35 | OK |
| oscuro | verde | secundario/fondo | #a3a3a3 | #171717 | texto | 7.11 | OK |
| oscuro | verde | secundario/superficie | #a3a3a3 | #1f1f1f | texto | 6.53 | OK |
| oscuro | verde | secundario/sup-alt | #a3a3a3 | #262626 | texto | 6.00 | OK |
| oscuro | verde | error/fondo | #f87171 | #171717 | texto | 6.48 | OK |
| oscuro | verde | error/superficie | #f87171 | #1f1f1f | texto | 5.96 | OK |
| oscuro | verde | exito/fondo | #22c55e | #171717 | texto | 7.87 | OK |
| oscuro | verde | exito/superficie | #22c55e | #1f1f1f | texto | 7.23 | OK |
| oscuro | verde | acento-texto/fondo | #50a06e | #171717 | texto | 5.63 | OK |
| oscuro | verde | acento-texto/superficie | #50a06e | #1f1f1f | texto | 5.18 | OK |
| oscuro | verde | acento-texto/sup-alt | #50a06e | #262626 | texto | 4.75 | OK |
| oscuro | verde | sobre-acento/relleno | #ffffff | #15803d | texto | 5.02 | OK |
| oscuro | verde | relleno/fondo (componente) | #15803d | #171717 | componente | 3.57 | OK |
| oscuro | verde | relleno/superficie (componente) | #15803d | #1f1f1f | componente | 3.29 | OK |
| oscuro | verde | foco=acento-derivado/fondo | #50a06e | #171717 | componente | 5.63 | OK |
| oscuro | verde | foco=acento-derivado/superficie | #50a06e | #1f1f1f | componente | 5.18 | OK |
| oscuro | verde | borde-primario/fondo | #50a06e | #171717 | componente | 5.63 | OK |
| oscuro | morado | texto/fondo | #e8e8e8 | #171717 | texto | 14.63 | OK |
| oscuro | morado | texto/superficie | #e8e8e8 | #1f1f1f | texto | 13.45 | OK |
| oscuro | morado | texto/superficie-alt | #e8e8e8 | #262626 | texto | 12.35 | OK |
| oscuro | morado | secundario/fondo | #a3a3a3 | #171717 | texto | 7.11 | OK |
| oscuro | morado | secundario/superficie | #a3a3a3 | #1f1f1f | texto | 6.53 | OK |
| oscuro | morado | secundario/sup-alt | #a3a3a3 | #262626 | texto | 6.00 | OK |
| oscuro | morado | error/fondo | #f87171 | #171717 | texto | 6.48 | OK |
| oscuro | morado | error/superficie | #f87171 | #1f1f1f | texto | 5.96 | OK |
| oscuro | morado | exito/fondo | #22c55e | #171717 | texto | 7.87 | OK |
| oscuro | morado | exito/superficie | #22c55e | #1f1f1f | texto | 7.23 | OK |
| oscuro | morado | acento-texto/fondo | #a77ee8 | #171717 | texto | 5.80 | OK |
| oscuro | morado | acento-texto/superficie | #a77ee8 | #1f1f1f | texto | 5.33 | OK |
| oscuro | morado | acento-texto/sup-alt | #a77ee8 | #262626 | texto | 4.90 | OK |
| oscuro | morado | sobre-acento/relleno | #ffffff | #6d28d9 | texto | 7.10 | OK |
| oscuro | morado | relleno/fondo (componente) | #6d28d9 | #171717 | componente | 2.52 | FALLO |
| oscuro | morado | relleno/superficie (componente) | #6d28d9 | #1f1f1f | componente | 2.32 | FALLO |
| oscuro | morado | foco=acento-derivado/fondo | #a77ee8 | #171717 | componente | 5.80 | OK |
| oscuro | morado | foco=acento-derivado/superficie | #a77ee8 | #1f1f1f | componente | 5.33 | OK |
| oscuro | morado | borde-primario/fondo | #a77ee8 | #171717 | componente | 5.80 | OK |
| oscuro | ambar | texto/fondo | #e8e8e8 | #171717 | texto | 14.63 | OK |
| oscuro | ambar | texto/superficie | #e8e8e8 | #1f1f1f | texto | 13.45 | OK |
| oscuro | ambar | texto/superficie-alt | #e8e8e8 | #262626 | texto | 12.35 | OK |
| oscuro | ambar | secundario/fondo | #a3a3a3 | #171717 | texto | 7.11 | OK |
| oscuro | ambar | secundario/superficie | #a3a3a3 | #1f1f1f | texto | 6.53 | OK |
| oscuro | ambar | secundario/sup-alt | #a3a3a3 | #262626 | texto | 6.00 | OK |
| oscuro | ambar | error/fondo | #f87171 | #171717 | texto | 6.48 | OK |
| oscuro | ambar | error/superficie | #f87171 | #1f1f1f | texto | 5.96 | OK |
| oscuro | ambar | exito/fondo | #22c55e | #171717 | texto | 7.87 | OK |
| oscuro | ambar | exito/superficie | #22c55e | #1f1f1f | texto | 7.23 | OK |
| oscuro | ambar | acento-texto/fondo | #c77e46 | #171717 | texto | 5.55 | OK |
| oscuro | ambar | acento-texto/superficie | #c77e46 | #1f1f1f | texto | 5.10 | OK |
| oscuro | ambar | acento-texto/sup-alt | #c77e46 | #262626 | texto | 4.69 | OK |
| oscuro | ambar | sobre-acento/relleno | #ffffff | #b45309 | texto | 5.02 | OK |
| oscuro | ambar | relleno/fondo (componente) | #b45309 | #171717 | componente | 3.57 | OK |
| oscuro | ambar | relleno/superficie (componente) | #b45309 | #1f1f1f | componente | 3.28 | OK |
| oscuro | ambar | foco=acento-derivado/fondo | #c77e46 | #171717 | componente | 5.55 | OK |
| oscuro | ambar | foco=acento-derivado/superficie | #c77e46 | #1f1f1f | componente | 5.10 | OK |
| oscuro | ambar | borde-primario/fondo | #c77e46 | #171717 | componente | 5.55 | OK |
| oscuro | - | borde-control/fondo | #8a8a8a | #171717 | componente | 5.19 | OK |
| oscuro | - | borde-control/superficie | #8a8a8a | #1f1f1f | componente | 4.77 | OK |
| oscuro | - | hairline/superficie (decorativo) | #333333 | #1f1f1f | decorativo | 1.30 | n/a |
| claro | azul | texto/fondo | #171717 | #f7f7f8 | texto | 16.75 | OK |
| claro | azul | texto/superficie | #171717 | #ffffff | texto | 17.93 | OK |
| claro | azul | texto/superficie-alt | #171717 | #efeff1 | texto | 15.61 | OK |
| claro | azul | secundario/fondo | #525252 | #f7f7f8 | texto | 7.30 | OK |
| claro | azul | secundario/superficie | #525252 | #ffffff | texto | 7.81 | OK |
| claro | azul | secundario/sup-alt | #525252 | #efeff1 | texto | 6.80 | OK |
| claro | azul | error/fondo | #b91c1c | #f7f7f8 | texto | 6.04 | OK |
| claro | azul | error/superficie | #b91c1c | #ffffff | texto | 6.47 | OK |
| claro | azul | exito/fondo | #15803d | #f7f7f8 | texto | 4.68 | OK |
| claro | azul | exito/superficie | #15803d | #ffffff | texto | 5.02 | OK |
| claro | azul | acento-texto/fondo | #2563eb | #f7f7f8 | texto | 4.83 | OK |
| claro | azul | acento-texto/superficie | #2563eb | #ffffff | texto | 5.17 | OK |
| claro | azul | acento-texto/sup-alt | #2563eb | #efeff1 | texto | 4.50 | OK |
| claro | azul | sobre-acento/relleno | #ffffff | #2563eb | texto | 5.17 | OK |
| claro | azul | relleno/fondo (componente) | #2563eb | #f7f7f8 | componente | 4.83 | OK |
| claro | azul | relleno/superficie (componente) | #2563eb | #ffffff | componente | 5.17 | OK |
| claro | azul | foco=acento-derivado/fondo | #2563eb | #f7f7f8 | componente | 4.83 | OK |
| claro | azul | foco=acento-derivado/superficie | #2563eb | #ffffff | componente | 5.17 | OK |
| claro | azul | borde-primario/fondo | #2563eb | #f7f7f8 | componente | 4.83 | OK |
| claro | verde | texto/fondo | #171717 | #f7f7f8 | texto | 16.75 | OK |
| claro | verde | texto/superficie | #171717 | #ffffff | texto | 17.93 | OK |
| claro | verde | texto/superficie-alt | #171717 | #efeff1 | texto | 15.61 | OK |
| claro | verde | secundario/fondo | #525252 | #f7f7f8 | texto | 7.30 | OK |
| claro | verde | secundario/superficie | #525252 | #ffffff | texto | 7.81 | OK |
| claro | verde | secundario/sup-alt | #525252 | #efeff1 | texto | 6.80 | OK |
| claro | verde | error/fondo | #b91c1c | #f7f7f8 | texto | 6.04 | OK |
| claro | verde | error/superficie | #b91c1c | #ffffff | texto | 6.47 | OK |
| claro | verde | exito/fondo | #15803d | #f7f7f8 | texto | 4.68 | OK |
| claro | verde | exito/superficie | #15803d | #ffffff | texto | 5.02 | OK |
| claro | verde | acento-texto/fondo | #147a3a | #f7f7f8 | texto | 5.06 | OK |
| claro | verde | acento-texto/superficie | #147a3a | #ffffff | texto | 5.42 | OK |
| claro | verde | acento-texto/sup-alt | #147a3a | #efeff1 | texto | 4.72 | OK |
| claro | verde | sobre-acento/relleno | #ffffff | #15803d | texto | 5.02 | OK |
| claro | verde | relleno/fondo (componente) | #15803d | #f7f7f8 | componente | 4.68 | OK |
| claro | verde | relleno/superficie (componente) | #15803d | #ffffff | componente | 5.02 | OK |
| claro | verde | foco=acento-derivado/fondo | #147a3a | #f7f7f8 | componente | 5.06 | OK |
| claro | verde | foco=acento-derivado/superficie | #147a3a | #ffffff | componente | 5.42 | OK |
| claro | verde | borde-primario/fondo | #147a3a | #f7f7f8 | componente | 5.06 | OK |
| claro | morado | texto/fondo | #171717 | #f7f7f8 | texto | 16.75 | OK |
| claro | morado | texto/superficie | #171717 | #ffffff | texto | 17.93 | OK |
| claro | morado | texto/superficie-alt | #171717 | #efeff1 | texto | 15.61 | OK |
| claro | morado | secundario/fondo | #525252 | #f7f7f8 | texto | 7.30 | OK |
| claro | morado | secundario/superficie | #525252 | #ffffff | texto | 7.81 | OK |
| claro | morado | secundario/sup-alt | #525252 | #efeff1 | texto | 6.80 | OK |
| claro | morado | error/fondo | #b91c1c | #f7f7f8 | texto | 6.04 | OK |
| claro | morado | error/superficie | #b91c1c | #ffffff | texto | 6.47 | OK |
| claro | morado | exito/fondo | #15803d | #f7f7f8 | texto | 4.68 | OK |
| claro | morado | exito/superficie | #15803d | #ffffff | texto | 5.02 | OK |
| claro | morado | acento-texto/fondo | #6d28d9 | #f7f7f8 | texto | 6.64 | OK |
| claro | morado | acento-texto/superficie | #6d28d9 | #ffffff | texto | 7.10 | OK |
| claro | morado | acento-texto/sup-alt | #6d28d9 | #efeff1 | texto | 6.19 | OK |
| claro | morado | sobre-acento/relleno | #ffffff | #6d28d9 | texto | 7.10 | OK |
| claro | morado | relleno/fondo (componente) | #6d28d9 | #f7f7f8 | componente | 6.64 | OK |
| claro | morado | relleno/superficie (componente) | #6d28d9 | #ffffff | componente | 7.10 | OK |
| claro | morado | foco=acento-derivado/fondo | #6d28d9 | #f7f7f8 | componente | 6.64 | OK |
| claro | morado | foco=acento-derivado/superficie | #6d28d9 | #ffffff | componente | 7.10 | OK |
| claro | morado | borde-primario/fondo | #6d28d9 | #f7f7f8 | componente | 6.64 | OK |
| claro | ambar | texto/fondo | #171717 | #f7f7f8 | texto | 16.75 | OK |
| claro | ambar | texto/superficie | #171717 | #ffffff | texto | 17.93 | OK |
| claro | ambar | texto/superficie-alt | #171717 | #efeff1 | texto | 15.61 | OK |
| claro | ambar | secundario/fondo | #525252 | #f7f7f8 | texto | 7.30 | OK |
| claro | ambar | secundario/superficie | #525252 | #ffffff | texto | 7.81 | OK |
| claro | ambar | secundario/sup-alt | #525252 | #efeff1 | texto | 6.80 | OK |
| claro | ambar | error/fondo | #b91c1c | #f7f7f8 | texto | 6.04 | OK |
| claro | ambar | error/superficie | #b91c1c | #ffffff | texto | 6.47 | OK |
| claro | ambar | exito/fondo | #15803d | #f7f7f8 | texto | 4.68 | OK |
| claro | ambar | exito/superficie | #15803d | #ffffff | texto | 5.02 | OK |
| claro | ambar | acento-texto/fondo | #ab4f09 | #f7f7f8 | texto | 5.09 | OK |
| claro | ambar | acento-texto/superficie | #ab4f09 | #ffffff | texto | 5.45 | OK |
| claro | ambar | acento-texto/sup-alt | #ab4f09 | #efeff1 | texto | 4.75 | OK |
| claro | ambar | sobre-acento/relleno | #ffffff | #b45309 | texto | 5.02 | OK |
| claro | ambar | relleno/fondo (componente) | #b45309 | #f7f7f8 | componente | 4.69 | OK |
| claro | ambar | relleno/superficie (componente) | #b45309 | #ffffff | componente | 5.02 | OK |
| claro | ambar | foco=acento-derivado/fondo | #ab4f09 | #f7f7f8 | componente | 5.09 | OK |
| claro | ambar | foco=acento-derivado/superficie | #ab4f09 | #ffffff | componente | 5.45 | OK |
| claro | ambar | borde-primario/fondo | #ab4f09 | #f7f7f8 | componente | 5.09 | OK |
| claro | - | borde-control/fondo | #737373 | #f7f7f8 | componente | 4.43 | OK |
| claro | - | borde-control/superficie | #737373 | #ffffff | componente | 4.74 | OK |
| claro | - | hairline/superficie (decorativo) | #e5e5e5 | #ffffff | decorativo | 1.26 | n/a |
| concepto | - | subtle #777/fondo | #777777 | #171717 | texto | 4.00 | FALLO |
| concepto | - | subtle #777/superficie | #777777 | #1f1f1f | texto | 3.68 | FALLO |
| concepto | - | eyebrow #929292/fondo | #929292 | #171717 | texto | 5.76 | OK |
| concepto | - | th #929292/superficie | #929292 | #1f1f1f | texto | 5.30 | OK |
| concepto | - | atajos #888/barra #191919 | #888888 | #191919 | texto | 4.96 | OK |
| concepto | - | separador #606060/fondo | #606060 | #171717 | texto | 2.85 | FALLO |
| concepto | - | kicker #8b8b8b/fondo | #8b8b8b | #171717 | texto | 5.26 | OK |
| concepto | - | nav #b2b2b2/#191919 | #b2b2b2 | #191919 | texto | 8.29 | OK |
| concepto | - | nav-activa #f2f5fb/#202b3e | #f2f5fb | #202b3e | texto | 13.02 | OK |
| concepto | - | icono-activo #8db8ff/#202b3e | #8db8ff | #202b3e | componente | 7.07 | OK |
| concepto | - | ready-copia #aebed4/#1d2633 | #aebed4 | #1d2633 | texto | 8.07 | OK |
| concepto | - | ready-titulo #e6edf8/#1d2633 | #e6edf8 | #1d2633 | texto | 12.95 | OK |
| concepto | - | linea #343434/fondo | #343434 | #171717 | componente | 1.44 | FALLO |
| concepto | - | linea-fuerte #555555/fondo | #555555 | #171717 | componente | 2.40 | FALLO |

Nota: `hairline` es un separador decorativo (borde al 19 % sobre la
superficie); no lleva información por sí solo y queda exento de umbral.
El foco de teclado es el tono derivado del acento (correccion D.2:
el relleno morado en oscuro no llegaba a 3:1); se mide como
componente contra fondo y superficie. El borde de 1 px del boton
primario usa ese mismo tono; los pares relleno/fondo se conservan
como informacion (el relleno no es el unico identificador: hay
texto encima y borde derivado).
