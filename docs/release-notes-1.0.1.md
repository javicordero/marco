# Marco 1.0.1

Actualización de mantenimiento de Marco: renueva el entorno de interfaz y
reduce el tamaño del binario en Linux, manteniendo intactas las funciones del
visor de imágenes local para Linux y Windows.

## Novedades

- **Actualización de Rune (`a32440d` → `fe9b5cf`):** se actualiza la
  dependencia de interfaz con las características mínimas que usa Marco y se
  eliminan los parches de `[patch.crates-io]` obsoletos.
- **Binario más pequeño en Linux:** el ejecutable `release` baja de
  `55 740 128 B` a `50 514 912 B` (−4,98 MiB, −9,37 %).
- **Actualizaciones firmadas conservadas:** la instalación de Windows y la de
  Linux por usuario (`.tar.gz`) mantienen el canal firmado para comprobar e
  instalar versiones nuevas desde la propia aplicación.

| Platform | Direct download |
| --- | --- |
| Windows x64 | [Installer (.exe)](https://github.com/javicordero/marco/releases/download/v1.0.1/Marco-1.0.1-x64-setup.exe) |
| Debian / Ubuntu amd64 | [Package (.deb)](https://github.com/javicordero/marco/releases/download/v1.0.1/marco-image-viewer_1.0.1-1_amd64.deb) |
| Fedora / openSUSE x86_64 | [Package (.rpm)](https://github.com/javicordero/marco/releases/download/v1.0.1/marco-image-viewer-1.0.1-1.x86_64.rpm) |
| Linux x86_64 | [Per-user install (.tar.gz)](https://github.com/javicordero/marco/releases/download/v1.0.1/Marco-1.0.1-x86_64.tar.gz) |
| Linux x86_64 | [AppImage](https://github.com/javicordero/marco/releases/download/v1.0.1/Marco-1.0.1-x86_64.AppImage) |

[SHA256SUMS](https://github.com/javicordero/marco/releases/download/v1.0.1/SHA256SUMS)

Abre una imagen con **Abrir** o soltando el archivo sobre la ventana. Pulsa
**Texto** (`Ctrl+T`) y arrastra sobre las palabras para copiarlas con
`Ctrl+C` o el clic derecho; «Copiar todo» conserva la selección y «Ver
texto» abre la transcripción completa. Las flechas recorren la carpeta sin
importarla.

## Elige una descarga

Cierra Marco antes de actualizar.

- **Windows x64:** ejecuta `Marco-1.0.1-x64-setup.exe` para una
  instalación por usuario en `%LOCALAPPDATA%\Programs\marco`, sin
  administrador. El instalador no lleva firma Authenticode: SmartScreen
  puede avisar. Windows 11 es el objetivo; 32 bits está bloqueado. El
  runtime VC++ necesario va junto al ejecutable.
- **Linux x86_64, por usuario:** verifica `SHA256SUMS`, extrae
  `Marco-1.0.1-x86_64.tar.gz` y ejecuta `bash install.sh
  --register` (conserva tu visor predeterminado) o `bash install.sh` (te
  selecciona además como predeterminado). Queda en `~/.local/bin/marco`.
- **Debian/Ubuntu amd64:** `sudo apt install ./marco-image-viewer_1.0.1-1_amd64.deb`.
  Es instalación de sistema, en `/usr/bin/marco`. Sustituye al paquete
  `marco` de las betas y es incompatible con el `marco` de MATE.
- **Fedora:** `sudo dnf install ./marco-image-viewer-1.0.1-1.x86_64.rpm`.
- **openSUSE:** `sudo zypper install --allow-unsigned-rpm
  ./marco-image-viewer-1.0.1-1.x86_64.rpm`.
- **Linux x86_64, AppImage:** descarga
  `Marco-1.0.1-x86_64.AppImage`, dale permiso con
  `chmod +x Marco-1.0.1-x86_64.AppImage` y ejecútalo. Para
  desinstalar, borra el archivo.

Los paquetes de Linux están compilados en Ubuntu 22.04: requieren glibc
2.35 o posterior, un controlador Vulkan y el portal de archivos del
escritorio. El OCR y sus datos van dentro del binario; no hace falta ningún
`tesseract` del sistema. Tus imágenes no se mueven.

## Verificación y actualización

Compara la descarga con `SHA256SUMS` de esta release. En Linux,
`sha256sum --check --ignore-missing SHA256SUMS` en el directorio de
descarga. En Windows, compara
`Get-FileHash .\Marco-1.0.1-x64-setup.exe -Algorithm SHA256` con la
entrada del instalador. Si el hash no coincide, detente.

El `.deb` y el `.rpm` se actualizan descargando el paquete nuevo y la AppImage, con
AppImageUpdate o descargando el archivo nuevo.
