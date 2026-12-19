<h1 align="center">Marco</h1>

<p align="center"><strong>Open the screenshot. Read the small print. Move to the next one.</strong></p>

Marco is a local PNG, APNG, JPEG, WebP, GIF, BMP, TIFF, ICO and Netpbm viewer for Linux. It opens Capturador screenshots and other pictures without importing them into a library. It displays a still image for animations and the first page of TIFF files.

<p align="center">
  <a href="docs/packaging.md"><img alt="Tested on Arch Linux" src="https://img.shields.io/badge/Linux-Arch-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=linux&amp;logoColor=91BBFF"></a>
  <a href="Cargo.toml"><img alt="Rust + Rune" src="https://img.shields.io/badge/Rust-Rune-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=rust&amp;logoColor=91BBFF"></a><br>
  <a href="https://x.com/javicordero_dev"><img alt="X: @javicordero_dev" src="https://img.shields.io/badge/-@javicordero__dev-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=x&amp;logoColor=91BBFF"></a>
</p>

<p align="center"><strong>English</strong> · <a href="README.es.md">Español</a></p>
<p align="center"><a href="#install-with-ai">Install with AI</a> · <a href="#manual-installation">Manual installation</a> · <a href="#first-picture">First picture</a> · <a href="#my-pc-my-software">My PC, My Software</a></p>

![Marco showing a screenshot of the Capturador panel in a dark window](docs/assets/view-en.png)

Choose **Open** or drop a PNG onto the window. Small screenshots stay at their original size.

## My PC, My Software

An old laptop got a fresh Arch Linux installation. Every missing desktop tool became a chance to build one with Rust and Rune. [Read the story](https://github.com/javicordero/my-pc-my-software/blob/main/src/content/pages/en/story.md).

![The desktop projects, with Marco highlighted as number 008](docs/assets/desktop-en.png)

| # | App | From capture to detail |
|---|---|---|
| 001 | [Capturador](https://github.com/javicordero/capturador) | Save a screenshot as PNG. |
| 003 | [Cajonera](https://github.com/javicordero/cajonera) | Find the file in its folder. |
| **008** | **[Marco](https://github.com/javicordero/marco)** | **Open the PNG and press `1` to inspect the text.** |

## Install with AI

Tested on Arch Linux with Wayland. The repository is private. Copy this request into an agent with access:

```text
Install Marco for my Linux user from https://github.com/javicordero/marco
(branch main, private). Check access and the requirements in docs/packaging.md.
Use a clean checkout, preserving my work. From its root run:
cargo build --locked --release
bash scripts/install.sh
~/.local/bin/marco --version
desktop-file-validate "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
~/.local/bin/marco docs/assets/desktop-en.png
Verify the picture fits and the title says desktop-en.png. Close the test
window. No sudo. Verify Marco is the default viewer. Report any missing dependency.
```

## Manual installation

You'll need Git, stable Rust and Cargo, a C/C++ toolchain, pkgconf, Bash, Python 3, desktop-file-utils, xdg-utils, Wayland, libxkbcommon, graphics drivers and a working file chooser portal. [Linux requirements and paths](docs/packaging.md).

```sh
git clone --branch main https://github.com/javicordero/marco.git
cd marco
cargo build --locked --release
bash scripts/install.sh
~/.local/bin/marco --version
desktop-file-validate "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
~/.local/bin/marco docs/assets/desktop-en.png
```

The installer writes `~/.local/bin/marco` and a user desktop entry for **Open With**. Installation sets Marco as the default viewer for supported formats, replacing existing choices. Use `bash scripts/install.sh --register` to register it without overriding explicit preferences. Repeat the build and installation to update. To remove both and refresh the MIME cache, run `bash scripts/install.sh uninstall`. Your pictures are kept.

## First picture

With the desktop map open, press `1`, drag to the project cards and press `0` to fit again. Use `←` / `→` to browse the folder in natural order. From a file manager, use **Open With → Marco** on your latest screenshot.

![A light Marco window at actual size, showing part of the project map](docs/assets/detail-en.png)

- `Ctrl+O` opens another file. If it is damaged or unreadable, the previous picture stays visible. Check the message below it and try another file.
- The wheel zooms around the pointer. `F11` toggles full screen, `Esc` leaves it, `Ctrl+W` or `Ctrl+Q` closes Marco.
- Click the theme name to cycle through System, Dark and Light. `EN` / `ES` switches languages. For one launch use `MARCO_LANG=en MARCO_THEME=dark ~/.local/bin/marco`.
- Click **Text** (or `Ctrl+T`) to recognize the picture's text (Spanish and English, embedded OCR; nothing to install). Read it in the panel below, select what you need, or click **Copy**.
- One window per launch. Up to 8192 pixels per side, with 256 MiB limits on file size and decoded data. Still images only, no editing or ICC conversion.

[Decisions](docs/decisiones.md) · [Verification](docs/pruebas.md) · [Measurements](docs/rendimiento.md) (Spanish)

[Javi Cordero](https://x.com/javicordero_dev) · Working name · Private project
