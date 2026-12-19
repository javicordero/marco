# Instalación y escritorio Linux

## Paquete de la beta para Linux x86_64

Descarga el archivo `Marco-0.2.0-beta.1-x86_64.tar.gz` y `SHA256SUMS` de la
[versión preliminar](https://github.com/javicordero/marco/releases/tag/v0.2.0-beta.1).
Desde el directorio de descarga, sin sudo:

```sh
sha256sum -c SHA256SUMS
tar -xzf Marco-0.2.0-beta.1-x86_64.tar.gz
cd Marco-0.2.0-beta.1-x86_64
bash install.sh --register
~/.local/bin/marco --version
```

La beta usa actualización manual y conserva las asociaciones explícitas.
Para desinstalarla ejecuta `bash install.sh uninstall` desde el mismo directorio.
Incluye el ejecutable y los datos OCR. Necesitas Bash, Python 3, desktop-file-utils
y las bibliotecas de ejecución indicadas abajo. Esta build requiere glibc 2.44 o posterior. Probado en Arch Linux x86_64.

## Compilación desde el repositorio

Requisitos probados en Arch x86_64: Git, Bash, Rust/Cargo 1.100.1, compilador
C/C++ y enlazador, CMake (solo compila el OCR embebido; en ejecución no hace
falta ningún `tesseract` del sistema), `pkgconf`, Python 3, `desktop-file-utils`, `xdg-utils`, `wayland`,
`libxkbcommon`, Mesa con Vulkan para Intel, D-Bus de usuario y
`xdg-desktop-portal` con `xdg-desktop-portal-kde`. Usa el controlador Vulkan que
corresponda a tu GPU. Cargo descarga las fuentes de Rune y los crates en la
primera compilación. El visor funciona sin red.

Según [Rune a32440d](https://github.com/anomalyco/rune/blob/a32440d3cf787e90bb9eafcf6618ea1b67eadfac/crates/rune/README.md#linux-system-packages),
en Debian/Ubuntu las bibliotecas de ejecución se llaman `libxkbcommon0` y
`libwayland-client0`, y en Fedora `libxkbcommon` y `wayland-client`. Usa el
backend de portal de tu escritorio. No se han certificado esas distribuciones,
musl ni X11. Para la vía asistida hace falta una cuenta con acceso al repo privado.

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
ejecuta `kbuildsycoca6`. No se instala icono hasta que la web publique el PNG.

Para actualizar, compila la nueva revisión y repite la instalación.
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
