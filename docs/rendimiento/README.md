# Mediciones de rendimiento

Índice de los informes generados con
[`scripts/measure.ps1`](../../scripts/measure.ps1) (60 muestras de CPU y
memoria por estado, 1 por segundo). El informe interpretado y vigente es
[`../rendimiento.md`](../rendimiento.md); esta carpeta guarda la evidencia
por medición. Ningún archivo se elimina al medir de nuevo: se añade otro con
su etiqueta.

| Archivo | Qué mide | Ejecutable |
| --- | --- | --- |
| `rendimiento-antes.md` (+ CSV) | Versión de referencia histórica (antes del `opt-level = "s"`) | 7.941.632 B |
| `rendimiento-final.md` (+ CSV) | Final anterior publicado en `dist/` | 6.545.920 B |
| `rendimiento-despues.md` (+ CSV) | Después de la optimización histórica de tamaño/CPU de fondo | — |
| `rendimiento-sesion2-antes.md` (+ CSV) | Inicio de la sesión 2 técnica, antes de optimizar el escaneo | 7.084.544 B (gnu) |
| `rendimiento-sesion2-despues.md` (+ CSV) | Tras canonizar carpetas una vez en el escaneo | 7.086.592 B (gnu) |
| `rendimiento-rc.md` (+ CSV) | Candidato RC tras la evolución visual (piloto + expansión) | 7.091.200 B (gnu) |
| `rendimiento-opt.md` (+ CSV) | Tras la limpieza de código de la Etapa 2 de optimización | 7.090.688 B (gnu) |
| `rendimiento-v3-antes.md` (+ CSV) | Antes del refinamiento v3 (con memoria privada) | 7.090.688 B (gnu) |
| `rendimiento-v3-final.md` (+ CSV) | **Vigente:** tras el refinamiento visual v3 y la liberación acotada de memoria | 7.085.056 B (gnu) |
| `rendimiento-mem-antes.md` (+ CSV) | Auditoría de memoria: misma compilación que v3-final (sin cambios de código) | 7.085.056 B (gnu) |

Para medir una compilación nueva (deja `rendimiento-<etiqueta>.md` y su CSV
en esta carpeta):

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\measure.ps1 `
  -Exe "C:\dev\so-target\release\smart-organizer.exe" -Label <etiqueta>
```
