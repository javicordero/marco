# Instalación y distribución

## Paquetes de la beta 0.2.0-beta.3

Descarga los artefactos y `SHA256SUMS` de la
[versión preliminar](https://github.com/javicordero/marco/releases/tag/v0.2.0-beta.3).
Son las mismas cuatro descargas de usuario que publica Capturador; las
pre-releases no llevan el canal firmado de actualización (`.bin`/`.update`),
reservado al canal estable, así que esta beta se actualiza a mano.

| Plataforma | Artefacto |
| --- | --- |
| Windows x64 | `Marco-0.2.0-beta.3-x64-setup.exe` (instalador Inno por usuario) |
| Debian / Ubuntu amd64 | `marco_0.2.0.beta.3-1_amd64.deb` |
| Linux x86_64 | `Marco-0.2.0-beta.3-x86_64.tar.gz` (por usuario) |
| Linux x86_64 | `Marco-0.2.0-beta.3-x86_64.AppImage` (portable) |

Los paquetes de Linux de la release están compilados en Ubuntu 22.04:
requieren **glibc 2.35 o posterior**. Necesitas una sesión Wayland o X11,
controladores Vulkan, Bash y Python 3, y un portal de archivos operativo.
El binario enlaza directamente solo libc, libstdc++ y libgcc_s; Rune carga
libxkbcommon, libwayland-client, libxcb y Vulkan en ejecución. El motor OCR
y sus datos en español e inglés van embebidos: no hace falta ningún
`tesseract` del sistema.

### Windows x64

Descarga el instalador y `SHA256SUMS`, verifica el hash y ejecútalo. No
lleva firma Authenticode, así que SmartScreen puede mostrar un aviso
(«Más información → Ejecutar de todas formas»). Instala para tu usuario en
`%LOCALAPPDATA%\Programs\marco`, sin administrador y sin cambios de PATH ni
asociaciones de archivos: si quieres que Marco abra las imágenes por
defecto, ajústalo en Configuración → Aplicaciones → Aplicaciones
predeterminadas. Bloquea Windows de 32 bits; el objetivo es Windows 11 x64.

El ejecutable importa el runtime C/C++ de Microsoft (`MSVCP140.dll`,
`VCRUNTIME140.dll`, `VCRUNTIME140_1.dll`) porque el OCR enlaza C++ con
`/MD`; el instalador deja esas DLL junto a `marco.exe`, así que no hace
falta instalar el VC++ Redistributable. Al desinstalar quedan tus datos en
`%LOCALAPPDATA%\marco` (caché OCR y preferencias).

### Linux tarball (por usuario)

Desde el directorio de descarga, sin sudo:

```sh
sha256sum -c SHA256SUMS
tar -xzf Marco-0.2.0-beta.3-x86_64.tar.gz
cd Marco-0.2.0-beta.3-x86_64
bash install.sh --register
~/.local/bin/marco --version
```

`--register` conserva las asociaciones explícitas. Sin esa opción, el
instalador selecciona además Marco como visor predeterminado para PNG,
APNG, JPEG, WebP, GIF, BMP, TIFF, ICO y Netpbm. Para desinstalarla ejecuta
`bash install.sh uninstall` desde el mismo directorio (con el mismo
`PREFIX` si lo cambiaste). Tus imágenes se quedan donde están.

### Linux .deb (Debian/Ubuntu)

```sh
sudo apt install ./marco_0.2.0.beta.3-1_amd64.deb
marco --version
```

Es una instalación de sistema (`/usr/bin/marco`): la actualza el gestor de
paquetes, no el actualizador propio. Declara en `Depends` las bibliotecas
de ejecución (con el suelo de glibc derivado del binario) y recomienda un
controlador Vulkan, el portal de archivos del escritorio y `zenity|kdialog`.

### Linux AppImage

```sh
chmod +x Marco-0.2.0-beta.3-x86_64.AppImage
./Marco-0.2.0-beta.3-x86_64.AppImage --version
./Marco-0.2.0-beta.3-x86_64.AppImage
```

Sin instalación: borrar el archivo lo desinstala. Se actualiza con
AppImageUpdate o descargando la versión nueva (no usa el actualizador firmado). Puede empaquetar las
bibliotecas con `linuxdeploy`, pero si falta alguna usa las del sistema; en
Ubuntu 24.04 puede hacer falta `libfuse2t64` para ejecutarlo sin
`--appimage-extract-and-run`.

## Compilación desde el repositorio

Requisitos probados en Arch x86_64: Git, Bash, Rust/Cargo estable, compilador
C/C++ y enlazador, CMake (solo compila el OCR embebido; en ejecución no hace
falta ningún `tesseract` del sistema), `pkgconf`, Python 3, `desktop-file-utils`, `xdg-utils`, `wayland`,
`libxkbcommon`, Mesa con Vulkan para Intel, D-Bus de usuario y
`xdg-desktop-portal` con `xdg-desktop-portal-kde`. Usa el controlador Vulkan que
corresponda a tu GPU. Cargo descarga las fuentes de Rune y los crates en la
primera compilación. El visor funciona sin red. La vía asistida ya no
necesita acceso privado: el repositorio es público.

El suelo de glibc de un binario compilado desde el código depende de la
distro que compila (en Arch, glibc 2.44 o posterior); los paquetes de la
release se compilan en Ubuntu 22.04 (glibc 2.35) para llegar a más sistemas.

Según [Rune a32440d](https://github.com/anomalyco/rune/blob/a32440d3cf787e90bb9eafcf6618ea1b67eadfac/crates/rune/README.md#linux-system-packages),
en Debian/Ubuntu las bibliotecas de ejecución se llaman `libxkbcommon0` y
`libwayland-client0`, y en Fedora `libxkbcommon` y `wayland-client`. Usa el
backend de portal de tu escritorio. No se han certificado esas distribuciones,
musl ni X11 en Wayland salvo lo indicado (X11 queda sin certificar).

```sh
cargo build --locked --release
bash scripts/install.sh
~/.local/bin/marco --version
desktop-file-validate "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
~/.local/bin/marco docs/assets/desktop-es.png
```

La instalación por usuario crea o sustituye `~/.local/bin/marco` y el lanzador
`io.github.javicordero.marco.desktop` en el directorio XDG de aplicaciones,
actualiza la caché MIME y selecciona Marco como predeterminado para
PNG, APNG, JPEG, WebP, GIF, BMP, TIFF, ICO y Netpbm (PBM, PGM, PPM y PNM).
Ejecuta `xdg-mime default` para el usuario incluso en reinstalaciones.
En Plasma 6 actualiza la caché con `kbuildsycoca6` si está disponible.
`--default` es un alias de instalación. Para conservar preferencias explícitas,
usa `bash scripts/install.sh --register`. La desinstalación no restaura elecciones
explícitas anteriores; elige otro visor si quieres sustituir esa preferencia. Comprueba la elección con `xdg-mime query default image/png`. Si necesitas ejecutar `marco` por nombre, incluye
`$HOME/.local/bin` en el PATH de tu shell. El lanzador usa la ruta absoluta y
`-- %f` para recibir un archivo local. Si Plasma conserva un menú anterior,
ejecuta `kbuildsycoca6`. El instalador copia el icono oficial (`assets/icon.png`) a `icons/hicolor/32x32/apps/io.github.javicordero.marco.png` y el lanzador lo referencia con `Icon=io.github.javicordero.marco`; la ventana también lo usa como icono propio (Rune `set_app_icon`).

Para generar los paquetes de la release desde el código (los mismos que
publica el workflow por etiqueta):

```sh
bash packaging/linux/build-tarball.sh
bash packaging/linux/build-deb.sh --skip-build
bash packaging/linux/build-appimage.sh --skip-build
```

quedan en `packaging/linux/out/` con sus `.sha256` laterales locales (la
release publica un único `SHA256SUMS` consolidado). El AppImage necesita
`linuxdeploy` y `appimagetool` en el `PATH` o en `LINUXDEPLOY`/`APPIMAGETOOL`.

En Windows, tras `cargo build --release --locked`:

```powershell
.\packaging\build-installer.ps1
```

Para quitar el ejecutable y el lanzador y regenerar la caché:

```sh
bash scripts/install.sh uninstall
```

Usa el mismo `HOME` y `XDG_DATA_HOME`. El historial de archivos del portal y
las cachés de GPU pertenecen al sistema. La aplicación no tiene catálogo,
miniaturas persistentes ni historial propio. La desinstalación conserva las preferencias de tema e idioma, los datos OCR en caché,
las imágenes, las fuentes y los artefactos de Cargo (`cargo clean` los elimina).

## First launch

On Arch Linux use Git, Bash, current stable Rust/Cargo, a C/C++ toolchain,
pkgconf, Python 3, desktop-file-utils, xdg-utils, Wayland, libxkbcommon, your Vulkan
driver, a session bus and the desktop's XDG file chooser portal. The commands
above install the executable and desktop entry for the current user. Select
**Open With → Marco** for a local picture. Use **Other Application** if needed.
Installation sets Marco as the default viewer for all listed types. Use `--register` to preserve explicit choices. Rebuild and reinstall to update.
Run the uninstall command above with the same XDG paths. Your pictures stay
where they are.