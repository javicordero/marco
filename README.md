<h1 align="center">Marco</h1>

<p align="center"><img src="docs/assets/marco-header.png" alt="Marco" width="88"></p>

<p align="center"><strong>Open the screenshot. Read the small print. Move to the next one.</strong></p>

<p align="center">Local image viewer for Linux · Project #003 in <em>My PC, My Software</em></p>

<p align="center">
  <a href="docs/packaging.md"><img alt="Tested on Arch Linux" src="https://img.shields.io/badge/Linux-Arch-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=linux&amp;logoColor=91BBFF"></a>
  <a href="Cargo.toml"><img alt="Rust + Rune" src="https://img.shields.io/badge/Rust-Rune-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=rust&amp;logoColor=91BBFF"></a><br>
  <a href="https://x.com/javicordero_dev"><img alt="X: @javicordero_dev" src="https://img.shields.io/badge/-@javicordero__dev-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=x&amp;logoColor=91BBFF"></a>
</p>

<p align="center"><b>English</b> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="#my-pc-my-software">The project</a> · <a href="#install-with-ai">Install with AI</a> · <a href="#manual-installation">Manual installation</a>
  · <a href="#performance">Performance</a> · <a href="#shortcuts">Shortcuts</a>
</p>

![Marco showing a screenshot of the Capturador panel in a dark window](docs/assets/view-en.png)

Open a screenshot with **Open** or by dropping the file onto the window. Small pictures keep their original size; large ones fit without going past 100%.

**Copy text from an image**
Marco recognizes text in Spanish and English so you can select and copy only what you need.

**Offline**
Marco processes the picture on your computer and does not save the text to disk.

**No library**
Open a screenshot and browse the rest with the arrow keys, without importing the folder.

**Zoom up to 3200%**
The wheel zooms exactly where the cursor points.

## My PC, My Software

I wanted to build something, but I couldn't decide what. Then I thought: why not everything?

An old laptop got a fresh Arch Linux installation. Every missing desktop tool became a chance to build one with Rust and Rune. Marco is project **#003**: it opens the screenshot Capturador leaves behind so you can read it, zoom into the small print and copy its text.

[Explore My PC, My Software →](https://mypcmysoftware.com/en/)

![The desktop projects, with Marco highlighted](docs/assets/desktop-en.png)

| # | App | From capture to detail |
|---|---|---|
| 001 | [Capturador](https://github.com/javicordero/capturador) | Save a screenshot as PNG. |
| 004 | [Cajonera](https://github.com/javicordero/cajonera) | Find the file in its folder. |
| **003** | **[Marco](https://github.com/javicordero/marco)** | **Open the PNG, read the small print and copy the text.** |

## Install with AI

Tested on Arch Linux with Wayland. The repository is private: copy this into an agent with a terminal and access to the repository.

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
window. No sudo. Verify Marco is the default viewer.
Report any missing dependency.
```

## Manual installation

You'll need Git, stable Rust and Cargo, a C/C++ toolchain, CMake (it only builds the embedded OCR; no system `tesseract` is needed at runtime), pkgconf, Bash, Python 3, desktop-file-utils, xdg-utils, Wayland, libxkbcommon, Vulkan graphics drivers and a working file chooser portal. [Linux requirements and paths](docs/packaging.md).

```sh
git clone --branch main https://github.com/javicordero/marco.git
cd marco
cargo build --locked --release
bash scripts/install.sh
~/.local/bin/marco --version
desktop-file-validate "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
~/.local/bin/marco docs/assets/desktop-en.png
```

The installer writes `~/.local/bin/marco` and a user desktop entry for **Open With**. Installation sets Marco as the default viewer for the supported formats, replacing existing choices. Use `bash scripts/install.sh --register` to register it without overriding explicit preferences. Repeat the build and installation to update. To remove both and refresh the MIME cache, run `bash scripts/install.sh uninstall`. Your pictures stay where they are.

## Performance

Measurements on the reference machine, with presentations taken on a virtual Wayland output (Sway/GLES2) and the GPU forced from startup: these are not physical panel times or regular-startup times.

**Arch Linux · HP Pavilion 15 · Intel Core i7-1255U · 16 GB · NVMe**

| Operation | Median |
| :--- | ---: |
| First frame presented | **69.6 ms** |
| 8000 × 6000 JPEG presented | **207.0 ms** |
| Recognize the text of a 3840 × 2160 image (reused instance) | **102.6 ms** |

[Method, full series and reproduction](docs/rendimiento.md) (Spanish).

## Shortcuts

With the desktop map open, press `1`, drag to the project cards and press `0` to fit again:

![A light Marco window at actual size, showing part of the project map](docs/assets/detail-en.png)

| Action | Shortcut |
| --- | --- |
| Open another picture | `Ctrl+O` |
| Previous / next picture | `←` / `→` |
| Actual size (100%) | `1` |
| Fit to window | `0` |
| Zoom around the cursor | Wheel (0.5–3200%) |
| Pan the zoomed picture | Drag |
| Recognize text | `Ctrl+T` or the **Text** button |
| Full screen / leave it | `F11` / `Esc` |
| Close Marco | `Ctrl+W` or `Ctrl+Q` |

The theme button cycles through System, Dark and Light; the language button switches between ES and EN. Marco stores those minimal preferences —and the text-recognition languages— on your computer. If a file is damaged or unreadable, the previous picture stays visible and the reason appears below the window.

## Privacy and documentation

Marco works offline, with no accounts or telemetry. It processes the picture on your computer: recognized text is cached in memory only and never written to disk. There is no library, catalog or persistent thumbnails: open a picture and browse its folder with the arrow keys.

It supports PNG/APNG, JPEG, WebP, GIF, BMP, TIFF, ICO and Netpbm, up to 8192 pixels per side and 256 MiB. Animations are shown as a still image and TIFF files by their first page. No editing or conversion.

[Installation and requirements](docs/packaging.md) · [Decisions](docs/decisiones.md) · [Verification](docs/pruebas.md) · [Measurements](docs/rendimiento.md) (Spanish)

---

<p align="center"><a href="https://github.com/javicordero"><strong>Javier Cordero</strong></a> · <a href="https://x.com/javicordero_dev">X</a> · <a href="https://www.linkedin.com/in/javier-cordero-toscano/">LinkedIn</a></p>