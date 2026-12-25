# Marco 0.2.0-beta.3

Marco ya funciona en más distribuciones de Linux, desde Ubuntu 22.04, y
estrena ventana de ajustes. El OCR no cambia respecto a la beta.2.

## Cambios desde la beta.2

- **Ventana de ajustes:** el botón del engranaje reúne el tema (Sistema,
  Oscuro o Claro) y el idioma de la interfaz, que antes eran dos botones de
  la barra. Conserva las preferencias guardadas.
- **Más distribuciones:** los paquetes de Linux requieren glibc 2.35 en
  lugar de 2.39.
- **X11:** el AppImage incluye `libxkbcommon-x11` para los sistemas que no
  la tienen; sin ella Marco se cerraba al arrancar. El `.deb` declara todas
  las bibliotecas de X11 que necesita.
- **AppImage actualizable:** desde esta versión, AppImageUpdate puede
  actualizar el archivo sin descargarlo a mano.
- El lanzador es válido también para los escritorios más antiguos.

| Platform | Direct download |
| --- | --- |
| Windows x64 | [Installer (.exe)](https://github.com/javicordero/marco/releases/download/v0.2.0-beta.3/Marco-0.2.0-beta.3-x64-setup.exe) |
| Debian / Ubuntu amd64 | [Package (.deb)](https://github.com/javicordero/marco/releases/download/v0.2.0-beta.3/marco_0.2.0.beta.3-1_amd64.deb) |
| Linux x86_64 | [Per-user install (.tar.gz)](https://github.com/javicordero/marco/releases/download/v0.2.0-beta.3/Marco-0.2.0-beta.3-x86_64.tar.gz) |
| Linux x86_64 | [AppImage](https://github.com/javicordero/marco/releases/download/v0.2.0-beta.3/Marco-0.2.0-beta.3-x86_64.AppImage) |

[SHA256SUMS](https://github.com/javicordero/marco/releases/download/v0.2.0-beta.3/SHA256SUMS)

Abre una imagen con **Abrir** o soltando el archivo sobre la ventana. Pulsa
**Texto** (`Ctrl+T`) y arrastra sobre las palabras para copiarlas con
`Ctrl+C` o el clic derecho; «Copiar todo» conserva la selección y «Ver
texto» abre la transcripción completa. Las flechas recorren la carpeta sin
importarla.

## Elige una descarga

Cierra Marco antes de actualizar.

- **Windows x64:** ejecuta `Marco-0.2.0-beta.3-x64-setup.exe` para una
  instalación por usuario en `%LOCALAPPDATA%\Programs\marco`, sin
  administrador. El instalador no lleva firma Authenticode: SmartScreen
  puede avisar. Windows 11 es el objetivo; 32 bits está bloqueado. El
  runtime VC++ necesario va junto al ejecutable.
- **Linux x86_64, por usuario:** verifica `SHA256SUMS`, extrae
  `Marco-0.2.0-beta.3-x86_64.tar.gz` y ejecuta `bash install.sh
  --register` (conserva tu visor predeterminado) o `bash install.sh` (te
  selecciona además como predeterminado). Queda en `~/.local/bin/marco`.
- **Debian/Ubuntu amd64:** `sudo apt install ./marco_0.2.0.beta.3-1_amd64.deb`.
  Es instalación de sistema: actualiza con tu gestor de paquetes.
- **Linux x86_64, AppImage:** descarga
  `Marco-0.2.0-beta.3-x86_64.AppImage`, dale permiso con
  `chmod +x Marco-0.2.0-beta.3-x86_64.AppImage` y ejecútalo. Para
  desinstalar, borra el archivo.

Los paquetes de Linux están compilados en Ubuntu 22.04: requieren glibc
2.35 o posterior, un controlador Vulkan y el portal de archivos del
escritorio. El OCR y sus datos van dentro del binario; no hace falta ningún
`tesseract` del sistema. Tus imágenes no se mueven.

## Verificación y actualización

Compara la descarga con `SHA256SUMS` de esta release. En Linux,
`sha256sum --check --ignore-missing SHA256SUMS` en el directorio de
descarga. En Windows, compara
`Get-FileHash .\Marco-0.2.0-beta.3-x64-setup.exe -Algorithm SHA256` con la
entrada del instalador. Si el hash no coincide, detente.

Esta es una pre-release: se publica sin el canal firmado `.bin`/`.update`
(reservado al canal estable), así que se actualiza a mano descargando la
versión nueva. La AppImage puede usar además AppImageUpdate.
