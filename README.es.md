<h1 align="center">Marco</h1>

<p align="center"><img src="docs/assets/marco-header.png" alt="Marco" width="88"></p>

<p align="center"><strong>Abre la captura, lee la letra pequeña y pasa a la siguiente.</strong></p>

<p align="center">Visor local de imágenes para Linux · Proyecto #003 de <em>My PC, My Software</em></p>

<p align="center">
  <a href="docs/packaging.md"><img alt="Probado en Arch Linux" src="https://img.shields.io/badge/Linux-Arch-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=linux&amp;logoColor=91BBFF"></a>
  <a href="Cargo.toml"><img alt="Rust + Rune" src="https://img.shields.io/badge/Rust-Rune-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=rust&amp;logoColor=91BBFF"></a><br>
  <a href="https://x.com/javicordero_dev"><img alt="X: @javicordero_dev" src="https://img.shields.io/badge/-@javicordero__dev-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=x&amp;logoColor=91BBFF"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>Español</b></p>

<p align="center">
  <a href="#my-pc-my-software">El proyecto</a> · <a href="#instalar-con-ia">Instalar con IA</a> · <a href="#instalación-manual">Instalación manual</a>
  · <a href="#rendimiento">Rendimiento</a> · <a href="#atajos">Atajos</a>
</p>

![Marco muestra una captura del panel de Capturador en una ventana oscura](docs/assets/view-es.png)

Abre una captura con **Abrir** o soltando el archivo sobre la ventana. Las imágenes pequeñas conservan su tamaño original; las grandes se ajustan sin pasar del 100 %.

**Copia texto de una imagen**
Marco reconoce el texto en español e inglés para que puedas seleccionar y copiar solo lo que necesites.

**Sin conexión**
Marco procesa la imagen en tu equipo y no guarda el texto en disco.

**Sin biblioteca**
Abre una captura y recorre las demás con las flechas, sin importar la carpeta.

**Zoom hasta el 3200 %**
La rueda amplía justo donde apunta el cursor.

## My PC, My Software

Llevaba un tiempo con ganas de desarrollar algo, pero no se me ocurría nada… Entonces se me ocurrió: ¿por qué no todo?

Un portátil antiguo volvió a funcionar con una instalación limpia de Arch Linux. Cada herramienta que faltaba en el escritorio se convirtió en una ocasión para construirla con Rust y Rune. Marco es el proyecto **#003**: abre la captura que deja Capturador para leerla, ampliar la letra pequeña y copiar su texto.

[Descubre My PC, My Software →](https://mypcmysoftware.com/)

![Los proyectos del escritorio, con Marco destacado](docs/assets/desktop-es.png)

| # | Aplicación | De la captura al detalle |
|---|---|---|
| 001 | [Capturador](https://github.com/javicordero/capturador) | Guarda una captura en PNG. |
| 004 | [Cajonera](https://github.com/javicordero/cajonera) | Localiza el archivo en la carpeta. |
| **003** | **[Marco](https://github.com/javicordero/marco)** | **Abre el PNG, lee la letra pequeña y copia el texto.** |

## Instalar con IA

Probado en Arch Linux con Wayland. El repositorio es privado: copia este bloque en un agente con terminal y acceso al repositorio.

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

Necesitas Git, Rust estable y Cargo, herramientas de C/C++, CMake (solo compila el OCR embebido; en ejecución no hace falta ningún `tesseract` del sistema), pkgconf, Bash, Python 3, desktop-file-utils, xdg-utils, Wayland, libxkbcommon, controladores gráficos Vulkan y un portal de archivos operativo. [Requisitos de Linux y rutas](docs/packaging.md).

```sh
git clone --branch main https://github.com/javicordero/marco.git
cd marco
cargo build --locked --release
bash scripts/install.sh
~/.local/bin/marco --version
desktop-file-validate "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
~/.local/bin/marco docs/assets/desktop-es.png
```

El instalador escribe `~/.local/bin/marco` y un lanzador de usuario para **Abrir con**. La instalación selecciona Marco como visor predeterminado para los formatos compatibles, incluso si ya tenías otro. Usa `bash scripts/install.sh --register` para registrarlo sin cambiar preferencias explícitas. Repite la compilación y la instalación para actualizar. Para retirar ambos y regenerar la caché MIME usa `bash scripts/install.sh uninstall`. Tus imágenes se quedan donde están.

## Rendimiento

Mediciones en el equipo de referencia, con las presentaciones tomadas en una salida Wayland virtual (Sway/GLES2) y la GPU forzada desde el arranque: no son tiempos del panel físico ni del arranque habitual.

**Arch Linux · HP Pavilion 15 · Intel Core i7-1255U · 16 GB · NVMe**

| Operación | Mediana |
| :--- | ---: |
| Primer fotograma presentado | **69,6 ms** |
| JPEG de 8000 × 6000 presentado | **207,0 ms** |
| Reconocer el texto de una imagen de 3840 × 2160 (instancia reutilizada) | **102,6 ms** |

[Método, series completas y reproducción](docs/rendimiento.md).

## Atajos

Con el mapa abierto, pulsa `1`, arrastra hasta las tarjetas de proyectos y pulsa `0` para volver a ajustar:

![Ventana clara de Marco al 100 % con un detalle del mapa de proyectos](docs/assets/detail-es.png)

| Acción | Atajo |
| --- | --- |
| Abrir otra imagen | `Ctrl+O` |
| Imagen anterior / siguiente | `←` / `→` |
| Tamaño real (100 %) | `1` |
| Ajustar a la ventana | `0` |
| Ampliar alrededor del cursor | Rueda (0,5–3200 %) |
| Desplazar la imagen ampliada | Arrastrar |
| Reconocer el texto | `Ctrl+T` o el botón **Texto** |
| Pantalla completa / salir | `F11` / `Esc` |
| Cerrar Marco | `Ctrl+W` o `Ctrl+Q` |

El botón del tema alterna Sistema, Oscuro y Claro; el botón de idioma, entre ES y EN. Marco guarda esas preferencias mínimas —y los idiomas del reconocimiento de texto— en tu equipo. Si un archivo está dañado o no se puede leer, la imagen anterior sigue visible y el motivo aparece bajo la ventana.

## Privacidad y documentación

Marco funciona sin conexión, sin cuentas ni telemetría. Procesa la imagen en tu equipo: el texto reconocido se cachea solo en memoria y no se escribe en disco. No hay biblioteca, catálogo ni miniaturas persistentes: abre una imagen y recorre su carpeta con las flechas.

Admite PNG/APNG, JPEG, WebP, GIF, BMP, TIFF, ICO y Netpbm, hasta 8192 px por lado y 256 MiB. Las animaciones se muestran como imagen fija y los TIFF por su primera página. Sin edición ni conversión.

[Instalación y requisitos](docs/packaging.md) · [Decisiones](docs/decisiones.md) · [Verificación](docs/pruebas.md) · [Mediciones](docs/rendimiento.md)

---

<p align="center"><a href="https://github.com/javicordero"><strong>Javier Cordero</strong></a> · <a href="https://x.com/javicordero_dev">X</a> · <a href="https://www.linkedin.com/in/javier-cordero-toscano/">LinkedIn</a></p>