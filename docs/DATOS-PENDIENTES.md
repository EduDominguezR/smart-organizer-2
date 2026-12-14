# Datos pendientes del titular

Todo dato que falta para publicar, dónde va exactamente y qué debe aportar el
titular. Nada de esto se ha inventado en ninguna sesión.

| Dato necesario | Dónde se insertará | Estado |
| --- | --- | --- |
| Archivo `LICENSE` y titular de los derechos de autor | Fichero `LICENSE` nuevo en la raíz; los TODO se retiran | **PENDIENTE** (README.es.md:436, README.md:425) |
| URL pública de descarga/lanzamiento | Sección de descarga (README.es.md:148, README.md:143) | **PENDIENTE** |
| URL del repositorio público | Sección de contribución/descarga (README.es.md:439, README.md:427) | **PENDIENTE** |
| Contacto de soporte o gestor de incidencias | Sección de soporte (README.es.md:441, README.md:429) | **PENDIENTE** |
| Certificado de firma de código (y `signtool`) | Variables `SIGN_CERT_THUMBPRINT` o `SIGN_CERT_PATH`+`SIGN_CERT_PASSWORD` al ejecutar `build-release.ps1` | **PENDIENTE** (sin él, el script publica sin firmar y avisa) |
| Nombre del titular para `LegalCopyright` | Hoy el `build.rs` pone `MIT`; revisar al crear `LICENSE` | **PENDIENTE** |

Notas:

- Las líneas de los README son las verificadas con `rg -n TODO` el
  2026-12-14; si el documento crece, buscar «TODO» para localizarlas.
- Al aportar cada dato: sustituir la línea TODO correspondiente en **ambos**
  README (es/en) manteniendo la sincronía, y regenerar `dist/` solo si el
  cambio afecta a los binarios publicados.
