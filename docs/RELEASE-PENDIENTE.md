# Publicación pendiente

## Desfase actual de `dist/`

Actualizado en la etapa GUI-first: `dist/` contiene únicamente la GUI
actual (`Smart Organizer.exe`, compilación gnu verificada de la evolución
visual y la optimización), sin el ejecutable CLI (herramienta opcional de
desarrollo, no distribuida). Sigue **sin firmar** y la publicación msvc
regenerada con el script sigue pendiente por el error de abajo; los hashes
de `dist/SHA256SUMS.txt` corresponden a los archivos actuales (verificados
el 2026-12-14).

## Error exacto al intentar publicar en este equipo

```
> .\build-release.ps1
...
error: linker `link.exe` not found
  |
  = note: program not found

note: the msvc targets depend on the msvc linker but `link.exe` was not found

note: please ensure that Visual Studio 2017 or later, or Build Tools for Visual Studio were installed with the Visual C++ option
error: could not compile `quote` (build script) due to 1 previous error
```

Salida del script: **101**. `dist/` y `SHA256SUMS.txt` quedaron intactos
(hashes idénticos antes y después, comprobados en esta ejecución).

## Diagnóstico V4 (2026-12-14): qué falta exactamente

Comprobado con `rustup show`, `rustc -Vv`, `where.exe`, `vswhere.exe` y el
registro de certificados:

- Rust: `stable-x86_64-pc-windows-msvc` (por defecto) y
  `stable-x86_64-pc-windows-gnu` instalados; targets msvc y gnu presentes.
- **`link.exe`, `cl.exe` y `signtool.exe`: no existen en el sistema**
  (`where.exe` sin resultados; no hay carpeta de Visual Studio ni de
  Windows SDK en `Program Files`, y `vswhere.exe` tampoco está).
- **Certificados:** ningún certificado en `Cert:\CurrentUser\My` ni en
  `Cert:\LocalMachine\My`; sin `signtool` tampoco hay con qué firmar, y no
  se crea ningún autofirmado.
- Componente externo necesario: **Visual Studio Build Tools con la carga
  «Desarrollo de escritorio con C++»** (aporta MSVC `link.exe`/`cl.exe` y el
  Windows SDK con `signtool.exe`), más un certificado de firma de código
  válido para firmar. Hasta entonces los binarios de `dist/` permanecen
  **sin firmar** (SmartScreen puede avisar en el primer arranque) — verificado
  con `Get-AuthenticodeSignature`: `NotSigned`.

## Pasos exactos para regenerar `dist/`

1. Instalar **Visual Studio Build Tools** (o Visual Studio) con la carga de
   trabajo «Desarrollo de escritorio con C++» (incluye `link.exe` y el SDK de
   Windows 10/11). VS Code solo **no** basta.
2. Abrir PowerShell en la raíz del repo y ejecutar:

   ```powershell
   powershell -ExecutionPolicy Bypass -File .\build-release.ps1
   ```

   El script compila solo la GUI (msvc), la copia a `dist/`, intenta firmar
   si hay `signtool` y variables de certificado (si no, avisa y deja el
   binario sin firmar) y regenera `dist/SHA256SUMS.txt` con los SHA-256 de
   todo lo publicado. La CLI opcional no se publica (ver README).
3. Verificar la salida: el script lista los archivos de `dist/` con tamaño y
   fecha; debe terminar sin el error de `link.exe`.
4. Comprobar los hashes a mano:

   ```powershell
   Get-FileHash dist\*.exe -Algorithm SHA256
   Get-Content dist\SHA256SUMS.txt
   ```

   Cada hash de la tabla debe coincidir con `SHA256SUMS.txt`.
5. Probar los `.exe` generados (carpeta aparte, sin tocar el perfil real):
   copia `dist\Smart Organizer.exe` a una carpeta temporal, crea la carpeta
   `portable` al lado, añade una carpeta de prueba con archivos variados y
   ejecuta Vista previa → Organizar ahora → Deshacer una vez por idioma.
6. Archivos de `dist/` que se regeneran: `Smart Organizer.exe` y
   `SHA256SUMS.txt` (contenido: `LEEME.txt`, `README.txt` y el ejecutable
   GUI). Nada más debe cambiar a mano.

Nota de estado: por decisión expresa del propietario, `dist/` contiene hoy
la compilación gnu verificada más reciente (7.085.056 bytes) en lugar del
binario msvc antiguo; sigue sin firmar. Regenerar con msvc (pasos 1–5)
sustituirá ese archivo cuando el entorno lo permita.
