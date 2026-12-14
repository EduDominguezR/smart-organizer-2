# Rendimiento medido

Windows 11, `DESKTOP-9U3MDFQ`, 1920x1080 al 125 %. Una muestra por segundo
durante 60 s por estado. CPU en porcentaje de un núcleo lógico; memoria en MB de
conjunto de trabajo. Los números son de la versión final anterior sin firmar
(`opt-level = "s"`, LTO, `codegen-units = 1`, `strip`, `panic = "abort"`). No es
una prueba de batería ni una medida de GPU.

La versión actual cambia a `panic = "unwind"`, añade recuperación del diario y
reinicio supervisado, y ocupa 7.063.040 bytes (compilación anterior de
publicación). La sesión 2 midió la versión actual el 13/12/2026 con el
ejecutable gnu de 7.086.592 bytes: las cifras están en la sección siguiente y
en [`rendimiento-sesion2-despues.md`](rendimiento/rendimiento-sesion2-despues.md). Las
tablas históricas de más abajo no son de la versión actual.

## Versión actual (sesión 2, 13/12/2026)

Misma máquina y método (`scripts/measure.ps1`, 60 muestras por estado). Antes
de optimizar, la GUI minimizada promedió 0,47 % de CPU y 101,8 MB; después de
la optimización del escaneo, los cuatro estados promediaron 0,00 %:

| Estado | CPU media | Memoria media |
| --- | ---: | ---: |
| GUI visible, en reposo | 0,00 % | 97,0 MB |
| GUI minimizada | 0,00 % | 96,7 MB |
| GUI en bandeja + vigilante | 0,00 % | 109,2 MB |
| Vigilante solo (`--watch`) | 0,00 % | 11,1 MB |

Carga de trabajo con [`examples/bench.rs`](../examples/bench.rs) (4.000
archivos, 6.000 registros en el diario), repetida al cerrar la sesión 2:

| Operación | Al inicio de la sesión 2 | Al cerrar la sesión 2 |
| --- | ---: | ---: |
| Escaneo de 4.000 archivos | 1.230 ms | 778 ms |
| Plan completo de organización | 1.416 ms | 950 ms |
| Búsqueda de duplicados (400 pares) | 2.859 ms | 2.371 ms |
| Abrir diario de 6.000 registros | — | 366 ms |
| Guardar ajustes | — | 1,5 ms |
| Cargar ajustes | — | 0,2 ms |

La única optimización aplicada fue canonizar cada carpeta una vez durante el
escaneo en vez de una vez por archivo. No se añadieron cachés ni hilos: las
mediciones de reposo no los justificaban.

El candidato RC se midió el 14/12/2026 con el ejecutable gnu de 7.091.200
bytes tras la evolución visual (`rendimiento-rc.md`): visible 0,25 %/96,2 MB,
minimizada 0,00 %/96,4 MB, bandeja+vigilante 0,00 %/109,3 MB y vigilante solo
0,13 %/11,1 MB. El banco de carga se repitió sin regresión (escaneo 789 ms,
plan 949 ms, duplicados 2.393 ms, diario 365 ms), así que no se optimizó nada
más.

El refinamiento v3 se midió antes y después el mismo día
(`rendimiento-v3-antes.md` y `rendimiento-v3-final.md`, ahora con memoria
privada): GUI visible 0,22 %→0,00 % de CPU y 45,2→45,0 MB de privada;
minimizada 45,4→45,0 MB; bandeja+vigilante 48,0→47,8 MB; vigilante solo
2,2 MB en ambos (11,0 MB de conjunto de trabajo). El banco de carga se
repitió sin cambios (escaneo 818 ms, plan 998 ms, duplicados 2.362 ms,
diario 361 ms; dentro del ruido del ±5 % entre pasadas).

## Antes y después

El estado «antes» es la versión de referencia de 7.941.632 bytes. El estado
«final anterior» es `dist\Smart Organizer.exe`, de 6.545.920 bytes.

| Estado | CPU antes | Mem. antes | CPU final anterior | Mem. final anterior |
| --- | ---: | ---: | ---: | ---: |
| GUI visible, en reposo | 0,12 % | 96,2 MB | 0,00 % | 97,0 MB |
| GUI minimizada | 0,07 % | 96,3 MB | 0,00 % | 97,0 MB |
| GUI en bandeja + vigilante | 0,52 % | 106,5 MB | 0,02 % | 108,8 MB |
| Vigilante solo (`--watch`) | 0,35 % | 10,4 MB | 0,00 % | 10,6 MB |

Los máximos de la versión final anterior fueron 0 % en la GUI visible y en el
vigilante solo, y 1 % en la bandeja con el vigilante. El detalle por segundo está en
`rendimiento/rendimiento-antes-muestras.csv` y `rendimiento/rendimiento-final-muestras.csv`.

La GUI visible y minimizada quedan por debajo del 1 % que muestra el Administrador
de tareas; las diferencias de centésimas con la referencia entran dentro del
ruido de una muestra por segundo. Lo relevante es el cambio en segundo plano:

- El vigilante pasó de un bucle de sondeo fijo a eventos del sistema de archivos
  con debounce. Su CPU bajó de 0,35 % a 0,00 % y quedó con prioridad baja.
- La bandeja con el vigilante en marcha bajó de 0,52 % a 0,02 %.
- El escaneo del vigilante es incremental: solo vuelve a mirar las rutas que
  cambiaron, no el árbol completo.
- `--watch --hidden` no crea contexto OpenGL ni carga fuentes de la interfaz.

La memoria no baja: la GUI se queda en 97 MB, la bandeja en 108,8 MB y el
proceso del vigilante en 10,6 MB. La versión final anterior tiene más funciones;
la reducción importante está en el tamaño y en la CPU de fondo.

## Tamaño del ejecutable

| Compilación | GUI | CLI |
| --- | ---: | ---: |
| `opt-level = 3` | 8.167.936 B | 2.161.664 B |
| `opt-level = "s"`, `panic = "abort"` (final anterior) | 6.545.920 B | 1.675.776 B |
| Ahorro histórico | 1.622.016 B (19,9 %) | 485.888 B (22,5 %) |
| Actual, `panic = "unwind"` | 7.063.040 B | 1.846.272 B |

La comparación de `opt-level` usa la misma cadena de publicación (LTO,
`codegen-units = 1`, `strip`). El cambio a `"s"` no modificó el comportamiento en
reposo; la diferencia de CPU entre ambas compilaciones está dentro del muestreo.

## Método

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\measure.ps1 `
  -Exe ".\dist\Smart Organizer.exe" -Label final
```

El script usa una carpeta portable temporal, crea 80 archivos de prueba y mide
cuatro estados:

1. GUI visible, sin vigilante.
2. GUI minimizada, sin vigilante.
3. GUI oculta en la bandeja con el vigilante hijo en marcha (se suman ambos
   procesos).
4. Solo el proceso oculto `--watch --hidden`.

Cada estado deja pasar el arranque (15 s para la GUI y al menos 8 s tras
minimizar u ocultar), muestrea 60 veces y descarta la medición si no queda ningún
proceso vivo. Los CSV se guardan junto al informe.

## Límites

- CPU es un porcentaje de un núcleo, no del equipo completo.
- La memoria de la bandeja suma GUI y vigilante; la del vigilante solo cuenta ese
  proceso.
- El equipo tenía el escritorio y el navegador abiertos; otros procesos pueden
  añadir ruido.
- Las capturas de pantalla y la documentación no forman parte de la medición.
