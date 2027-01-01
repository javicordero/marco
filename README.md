<h1 align="center">Marco</h1>

<p align="center"><img src="docs/assets/marco-header.png" alt="Marco" width="88"></p>

<p align="center"><strong>Open the screenshot. Read the small print. Move to the next one.</strong></p>

<p align="center">Local image viewer for Linux and Windows · Project #003 in <em>My PC, My Software</em></p>

<p align="center">
  <a href="https://github.com/javicordero/marco/releases/tag/v1.0.5"><img alt="Linux · 1.0.5" src="https://img.shields.io/badge/Linux-1.0.5-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=linux&amp;logoColor=91BBFF"></a>
  <a href="https://github.com/javicordero/marco/releases/tag/v1.0.5"><img alt="Windows x64 · 1.0.5" src="https://img.shields.io/badge/Windows_x64-1.0.5-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCI%2BPHBhdGggZmlsbD0iI0ZGNjg2OCIgZD0iTTAgMy40NDlMOS43NSAyLjF2OS40NTFIMG0xMC45NDktOS42MDJMMjQgMHYxMS40SDEwLjk0OU0wIDEyLjZoOS43NXY5LjQ1MUwwIDIwLjY5OU0xMC45NDkgMTIuNkgyNFYyNGwtMTIuOS0xLjgwMSIvPjwvc3ZnPg%3D%3D"></a>
  <a href="Cargo.toml"><img alt="Rust + Rune" src="https://img.shields.io/badge/Rust-Rune-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=rust&amp;logoColor=91BBFF"></a><br>
  <a href="https://x.com/javicordero_dev"><img alt="X: @javicordero_dev" src="https://img.shields.io/badge/-@javicordero__dev-164D9D?style=flat-square&amp;labelColor=161B26&amp;logo=x&amp;logoColor=91BBFF"></a>
</p>

<p align="center">
  <strong>Enjoying Marco?</strong><br>
  <a href="https://ko-fi.com/javicordero"><img alt="Support development on Ko-fi" src="https://img.shields.io/badge/Support%20development%20on%20Ko--fi-164D9D?style=flat&amp;logo=ko-fi&amp;logoColor=white" height="26"></a>
</p>

<p align="center"><b>English</b> · <a href="README.es.md">Español</a></p>

<p align="center">
  <a href="#features">Features</a> · <a href="#my-pc-my-software">The project</a> · <a href="#download-marco-101">Download</a> · <a href="#install-with-ai">Install with AI</a> · <a href="#manual-installation">Manual installation</a>
  · <a href="#performance">Performance</a> · <a href="#shortcuts">Shortcuts</a>
</p>

[![Marco in action: copying text from a poster, browsing a folder and zooming in](https://raw.githubusercontent.com/javicordero/marco/main/Marco-003.webp)](https://raw.githubusercontent.com/javicordero/marco/main/Marco-003.mp4)

[Download the video with sound](https://raw.githubusercontent.com/javicordero/marco/main/Marco-003.mp4) · 0:28 · MP4 · 1080p60 · 17 MB

Open a screenshot with **Open** or by dropping the file onto the window. Small pictures keep their original size; large ones fit without going past 100%.

## Features

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/features/ocr.webp" alt="Selecting a sentence on a NASA poster and copying it as text"><br><b>Copy text from an image</b><br>Choose <b>Text</b> (<code>Ctrl+T</code>), click a word or drag across several, and copy with <code>Ctrl+C</code>. With nothing selected, <code>Ctrl+C</code> copies everything.</td>
    <td width="50%" valign="top"><img src="docs/assets/features/offline.webp" alt="Turning on airplane mode and still reading all the text of a poster"><br><b>Nothing leaves your computer</b><br>Marco recognizes the text locally and never saves it to disk. No accounts, no telemetry.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/assets/features/browse.webp" alt="Moving through posters and paintings in a folder with the right arrow key"><br><b>No library</b><br>Open a screenshot and browse the rest of the folder with the arrow keys, without importing anything.</td>
    <td width="50%" valign="top"><img src="docs/assets/features/zoom.webp" alt="Zooming into an astronaut’s visor until Neil Armstrong appears in the reflection"><br><b>Zoom up to 3200%</b><br>The wheel zooms exactly where the cursor points.</td>
  </tr>
</table>

- **View text**: opens a bottom panel to review the recognized Spanish and English text and select even part of a word. `Esc` closes the menu first, then the panel, then Text mode.

![Marco with a sentence selected on a NASA poster, ready to copy](docs/assets/view-en.png)

## My PC, My Software

<p align="center"><a href="https://mypcmysoftware.com/en/"><img src="docs/assets/mypc-suite.webp" width="100%" alt="My PC My Software: a vintage computer typing 4 8 15 16 23 42 on its screen"></a></p>

Marco is project **#003** in **My PC, My Software**.

The other projects:

- **#001** [Capturador](https://github.com/javicordero/capturador): Batch screenshots.
- **#002** [Cacharrito](https://github.com/javicordero/cacharrito): Terminal that suggests commands as you type.
- **#004** [Cajonera](https://github.com/javicordero/cajonera): File manager for Linux and Windows.

Here’s the story:

I wanted to build something, but I couldn’t decide what. Then I thought: why not everything?

I started with a bare Arch Linux install and began building every app I needed.

[Explore My PC, My Software →](https://mypcmysoftware.com/en/)

## Download Marco 1.0.5

For Linux and Windows. Linux packages are built on Ubuntu 22.04 (glibc 2.35 or later); Windows 11 x64 is the target. The Windows installer is unsigned, so SmartScreen may warn before installing. Free signing through SignPath Foundation is being requested: [Code signing policy](docs/code-signing-policy.md).

| Platform | Direct download |
| --- | --- |
| Windows x64 | [Installer (.exe)](https://github.com/javicordero/marco/releases/download/v1.0.5/Marco-1.0.5-x64-setup.exe) |
| Debian / Ubuntu amd64 | [Package (.deb)](https://github.com/javicordero/marco/releases/download/v1.0.5/marco-image-viewer_1.0.5-1_amd64.deb) |
| Fedora / openSUSE x86_64 | [Package (.rpm)](https://github.com/javicordero/marco/releases/download/v1.0.5/marco-image-viewer-1.0.5-1.x86_64.rpm) |
| Linux x86_64 | [Per-user install (.tar.gz)](https://github.com/javicordero/marco/releases/download/v1.0.5/Marco-1.0.5-x86_64.tar.gz) |
| Linux x86_64 | [AppImage](https://github.com/javicordero/marco/releases/download/v1.0.5/Marco-1.0.5-x86_64.AppImage) |

[SHA256SUMS](https://github.com/javicordero/marco/releases/download/v1.0.5/SHA256SUMS) · [Release notes](https://github.com/javicordero/marco/releases/tag/v1.0.5)

## Install with AI

To install the Linux tarball with an agent, paste this into an agent with terminal access. The per-user installation was tested on Arch Linux with Wayland.

```text
Install Marco for my Linux user from the release
https://github.com/javicordero/marco/releases/tag/v1.0.5 (public).
Download Marco-1.0.5-x86_64.tar.gz and SHA256SUMS into one directory,
check the requirements in docs/packaging.md, verify sha256sum -c SHA256SUMS,
extract and run:
bash install.sh --register
~/.local/bin/marco --version
desktop-file-validate "${XDG_DATA_HOME:-$HOME/.local/share}/applications/io.github.javicordero.marco.desktop"
Open a PNG in ~/Pictures (or another local picture) with Marco, verify it fits
the window and the title shows the file name, then close the test window.
No sudo. Tell me how to launch it or what is missing.
```

To build from source instead, clone the public repository and run `bash packaging/linux/build-tarball.sh`, then install the tarball as above.

## Manual installation

### Windows x64

[Download the installer (.exe)](https://github.com/javicordero/marco/releases/download/v1.0.5/Marco-1.0.5-x64-setup.exe) and check [SHA256SUMS](https://github.com/javicordero/marco/releases/download/v1.0.5/SHA256SUMS) and the [release notes](https://github.com/javicordero/marco/releases/tag/v1.0.5) before running the unsigned installer. It installs for your user in `%LOCALAPPDATA%\Programs\marco` without administrator access; open Marco from Start. Windows 11 x64 is the test target; 32-bit Windows is blocked by the installer. Marco does not change your default image viewer on Windows: set it in Settings → Apps → Default apps if you want it.

<details>
<summary>Build the latest Windows version</summary>

Install Git, [Rust](https://rustup.rs/) for `x86_64-pc-windows-msvc`, Visual Studio Build Tools with C++ and the Windows SDK, CMake and Inno Setup 6.

```powershell
git clone https://github.com/javicordero/marco.git
cd marco
cargo build --release --locked
.\target\release\marco.exe
# Optional: rebuild the installer exactly as the release does
.\packaging\build-installer.ps1
```

</details>

### Linux

You'll need a Wayland or X11 session, Vulkan graphics drivers, Bash, Python 3 and a working file chooser portal; the binaries link only libc/libstdc++/libgcc_s directly and load libxkbcommon, libwayland-client and Vulkan at runtime. The OCR engine and its Spanish/English data are embedded: no system `tesseract` is needed. [Linux requirements and paths](docs/packaging.md). The release packages are built on Ubuntu 22.04 (glibc 2.35 or newer).

```bash
# Per-user tarball, no root (keeps explicit viewer choices):
sha256sum -c SHA256SUMS
tar -xzf Marco-1.0.5-x86_64.tar.gz
cd Marco-1.0.5-x86_64
bash install.sh --register
~/.local/bin/marco --version

# Or Debian/Ubuntu package (system install; updates come from apt):
sudo apt install ./marco-image-viewer_1.0.5-1_amd64.deb

# Or Fedora / openSUSE package:
sudo dnf install ./marco-image-viewer-1.0.5-1.x86_64.rpm
sudo zypper install --allow-unsigned-rpm ./marco-image-viewer-1.0.5-1.x86_64.rpm

# Or the AppImage (no install; update by downloading the new file):
chmod +x Marco-1.0.5-x86_64.AppImage
./Marco-1.0.5-x86_64.AppImage
```

Running the tarball installer without `--register` also sets Marco as the default viewer for the supported formats; repeat the installation to update. To remove the tarball install, run `bash install.sh uninstall` from the extracted directory. Your pictures stay where they are.

To build from source you'll need Git, stable Rust and Cargo, a C/C++ toolchain and CMake (it only builds the embedded OCR). From a fresh checkout:

```sh
git clone https://github.com/javicordero/marco.git
cd marco
cargo build --locked --release
bash packaging/linux/build-tarball.sh --skip-build
tar -xzf packaging/linux/out/Marco-*.tar.gz
PREFIX="$HOME/.local" bash Marco-*/install.sh --register
~/.local/bin/marco --version
```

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

The gear button opens the settings window, where the theme (System, Dark or Light) and the UI language (ES/EN) are chosen from select dropdowns; Marco stores those preferences on your computer. Text recognition always runs in Spanish and English. If a file is damaged or unreadable, the previous picture stays visible and the reason appears below the window.

## Privacy and documentation

The tarball and Windows installs can check for signed updates in the app. The .deb and .rpm update by installing the new package, and the AppImage with AppImageUpdate or by downloading the new file. Marco works offline, with no accounts or telemetry. It processes the picture on your computer: recognized text is cached in memory only and never written to disk. There is no library, catalog or persistent thumbnails: open a picture and browse its folder with the arrow keys.

It supports PNG/APNG, JPEG, WebP, GIF, BMP, TIFF, ICO and Netpbm, up to 8192 pixels per side and 256 MiB. Animations are shown as a still image and TIFF files by their first page. No editing or conversion.

[Installation and requirements](docs/packaging.md) · [Decisions](docs/decisiones.md) · [Verification](docs/pruebas.md) · [Measurements](docs/rendimiento.md) (Spanish) · [Code signing policy](docs/code-signing-policy.md) · [MIT license](LICENSE)

---

<p align="center"><a href="https://github.com/javicordero"><strong>Javier Cordero</strong></a> · <a href="https://x.com/javicordero_dev">X</a> · <a href="https://www.linkedin.com/in/javier-cordero-toscano/">LinkedIn</a></p>
