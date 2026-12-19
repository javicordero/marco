<h1 align="center">Marco</h1>

<p align="center"><strong>Abre la captura, lee la letra pequeña y pasa a la siguiente.</strong></p>

Marco es un visor local de PNG, APNG, JPEG, WebP, GIF, BMP, TIFF, ICO y Netpbm para Linux. Abre capturas de Capturador y otras imágenes sin importarlas a una biblioteca. Muestra una imagen fija en archivos animados y la primera página de los TIFF.

<p align="center">
  <a href="docs/packaging.md"><img alt="Probado en Arch Linux" src="https://img.shields.io/badge/Linux-Arch-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=linux&amp;logoColor=91BBFF"></a>
  <a href="Cargo.toml"><img alt="Rust + Rune" src="https://img.shields.io/badge/Rust-Rune-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=rust&amp;logoColor=91BBFF"></a><br>
  <a href="https://x.com/javicordero_dev"><img alt="X: @javicordero_dev" src="https://img.shields.io/badge/-@javicordero__dev-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=x&amp;logoColor=91BBFF"></a>
</p>

<p align="center"><a href="README.md">English</a> · <strong>Español</strong></p>
<p align="center"><a href="#instalar-con-ia">Instalar con IA</a> · <a href="#instalación-manual">Instalación manual</a> · <a href="#primera-imagen">Primera imagen</a> · <a href="#my-pc-my-software">My PC, My Software</a></p>

![Marco muestra una captura del panel de Capturador en una ventana oscura](docs/assets/view-es.png)

Pulsa **Abrir** o suelta un PNG sobre la ventana. Las capturas pequeñas conservan su tamaño original.

## My PC, My Software

Un portátil antiguo volvió a funcionar con una instalación limpia de Arch Linux. Cada herramienta que faltaba en el escritorio se convirtió en una ocasión para construirla con Rust y Rune. [Lee la historia](https://github.com/javicordero/my-pc-my-software/blob/main/src/content/pages/es/story.md).

![Los proyectos del escritorio con Marco destacado como número 008](docs/assets/desktop-es.png)

| # | Aplicación | De la captura al detalle |
|---|---|---|
| 001 | [Capturador](https://github.com/javicordero/capturador) | Guarda una captura en PNG. |
| 003 | [Cajonera](https://github.com/javicordero/cajonera) | Localiza el archivo en la carpeta. |
| **008** | **[Marco](https://github.com/javicordero/marco)** | **Abre el PNG y pulsa `1` para leer el texto.** |

## Instalar con IA

Probado en Arch Linux con Wayland. El repositorio es privado. Copia esta petición en un agente con acceso:

```text
Instala Marco para mi usuario de Linux desde https://github.com/javicordero/marco
(rama main, privado). Comprueba el acceso y los requisitos de docs/packaging.md.
Usa una copia limpia y conserva mi trabajo. Desde la raíz ejecuta:
cargo build --locked --release
bash scripts/install.sh
~/.local/bin/marco --version
desktop-file-validate "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
~/.local/bin/marco docs/assets/desktop-es.png
Verifica que se ve la imagen ajustada y el título dice desktop-es.png. Cierra
la ventana de prueba. No uses sudo. Verifica que Marco es el visor predeterminado.
Dime si falta algún requisito.
```

## Instalación manual

Necesitas Git, Rust estable y Cargo, herramientas C/C++, pkgconf, Bash, Python 3, desktop-file-utils, xdg-utils, Wayland, libxkbcommon, controladores gráficos y un portal de archivos operativo. [Requisitos de Linux y rutas](docs/packaging.md).

```sh
git clone --branch main https://github.com/javicordero/marco.git
cd marco
cargo build --locked --release
bash scripts/install.sh
~/.local/bin/marco --version
desktop-file-validate "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
~/.local/bin/marco docs/assets/desktop-es.png
```

El instalador escribe `~/.local/bin/marco` y un lanzador de usuario para **Abrir con**. La instalación selecciona Marco como visor predeterminado para los formatos compatibles, incluso si ya tenías otro. Usa `bash scripts/install.sh --register` para registrarlo sin cambiar preferencias explícitas. Repite la compilación y la instalación para actualizar. Para retirar ambos y regenerar la caché MIME usa `bash scripts/install.sh uninstall`. Se conservan tus imágenes.

## Primera imagen

Con el mapa abierto, pulsa `1`, arrastra hasta las tarjetas de proyectos y pulsa `0` para volver a ajustar. Usa `←` / `→` para recorrer la carpeta en orden natural. En el gestor de archivos, usa **Abrir con → Marco** sobre la última captura.

![Ventana clara de Marco al 100 % con un detalle del mapa de proyectos](docs/assets/detail-es.png)

- `Ctrl+O` abre otro archivo. Si está dañado o no se puede leer, la imagen anterior sigue visible. Consulta el mensaje inferior y prueba con otra.
- Pulsa **Texto** (o `Ctrl+T`) para reconocer el texto de la imagen (OCR embebido en español e inglés; no hay que instalar nada). Léelo en el panel inferior, selecciona lo que necesites o pulsa **Copiar**.
- La rueda amplía alrededor del puntero. `F11` alterna la pantalla completa, `Esc` sale de ella y `Ctrl+W` o `Ctrl+Q` cierra Marco.
- Pulsa el nombre del tema para alternar entre Sistema, Oscuro y Claro. `ES` / `EN` cambia el idioma. Para un arranque concreto: `MARCO_LANG=es MARCO_THEME=dark ~/.local/bin/marco`.
- Una ventana por ejecución. Hasta 8192 píxeles por lado, con límites de 256 MiB para el archivo y los datos decodificados. Imágenes fijas, sin edición ni conversión ICC.

[Decisiones](docs/decisiones.md) · [Verificación](docs/pruebas.md) · [Mediciones](docs/rendimiento.md)

[Javi Cordero](https://x.com/javicordero_dev) · Nombre provisional · Proyecto privado
