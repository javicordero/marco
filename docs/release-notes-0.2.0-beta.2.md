Segunda beta de Marco y primera pública. Marco es un visor de imágenes local (Linux y Windows) con OCR español/inglés embebido: abre una captura, amplía la letra pequeña hasta un 3200 % y copia el texto directamente de la imagen.

### Novedades respecto a la beta.1

- Repositorio público y descargas para Windows además de Linux.
- El icono oficial se integra en el instalador, el lanzador y la ventana.
- Misma batería de pruebas (22) y mismo OCR offline; sin cambios de interfaz.

### Descargas

| Plataforma | Archivo |
| --- | --- |
| Windows x64 | `Marco-0.2.0-beta.2-x64-setup.exe` (instalador Inno por usuario, sin firma Authenticode) |
| Debian / Ubuntu amd64 | `marco_0.2.0~beta.2-1_amd64.deb` |
| Linux x86_64 | `Marco-0.2.0-beta.2-x86_64.tar.gz` (por usuario) |
| Linux x86_64 | `Marco-0.2.0-beta.2-x86_64.AppImage` |

`SHA256SUMS` sí existe. Actualización manual: esta pre-release no publica el canal firmado `.bin`/`.update` (reservado al canal estable de futuras versiones).

### Instalación

Windows: ejecuta el instalador (SmartScreen puede avisar al no llevar firma). Instala en `%LOCALAPPDATA%\Programs\marco`, sin administrador ni cambios de asociaciones; el runtime VC++ (`MSVCP140.dll`, `VCRUNTIME140.dll`, `VCRUNTIME140_1.dll`) va junto al ejecutable. Objetivo Windows 11 x64.

Linux: los paquetes de esta release están compilados en Ubuntu 24.04 (glibc 2.39 o posterior). Tarball por usuario con `bash install.sh --register`; `.deb` con `sudo apt install ./marco_0.2.0~beta.2-1_amd64.deb`; AppImage haciendo el archivo ejecutable. Tus imágenes no se mueven.

### Validación y límites

Probado en Arch Linux/KDE Wayland: selección de texto sobre la imagen y copia en memoria, instalación y desinstalación aisladas del tarball, `.deb` válido y AppImage que arranca (`--version`). La CI de Windows compila `marco.exe` y el instalador en `windows-latest` y registra sus dependencias DLL; la primera instalación en un Windows físico queda pendiente de comprobación manual. El OCR puede fallar en fotos con letras pequeñas, inclinadas o de bajo contraste.