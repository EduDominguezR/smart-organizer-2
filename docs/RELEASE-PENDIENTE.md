# Publicación pendiente

## Desfase actual de `dist/`

Los ejecutables de `dist/` (`Smart Organizer.exe` 7.063.040 bytes,
`smart-organizer-cli.exe` 1.846.272 bytes) son **anteriores al rediseño
visual** (piloto + expansión) y a la optimización de código: corresponden al
estado de la sesión 1. **No deben distribuirse** como versión actual hasta
regenerarlos con el procedimiento de abajo. Los hashes publicados en
`dist/SHA256SUMS.txt` siguen siendo válidos para esos binarios antiguos
(verificados coincidentes el 2026-12-14).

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

   El script compila GUI (msvc) y CLI (`--no-default-features --features cli`),
   copia ambos a `dist/`, intenta firmar si hay `signtool` y variables de
   certificado (si no, avisa y deja los binarios sin firmar) y regenera
   `dist/SHA256SUMS.txt` con los SHA-256 de todo lo publicado.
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
6. Archivos de `dist/` que se regeneran: `Smart Organizer.exe`,
   `smart-organizer-cli.exe` y `SHA256SUMS.txt` (contenido: `LEEME.txt`,
   `README.txt` y los dos ejecutables). Nada más debe cambiar a mano.

Un binario gnu verificado (`C:\dev\so-target\release`, 7.090.688 bytes)
**no** sustituye a los de `dist/`: es otra toolchain y no forma parte de la
publicación mientras el procedimiento anterior no se complete.
