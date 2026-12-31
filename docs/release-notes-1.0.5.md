# Marco 1.0.5

Buttons now show how much they matter, so the main action of each screen is easy to spot.

## What's new

- **Clear button roles:** the main action is filled with the accent colour (**Open image** on the empty
  view, **Copy** or **Copy all** in the text bar, **Close** in Settings) and the other actions are
  quieter.
- **Roomier bottom bar:** the text and status bar is taller, so its buttons no longer touch the edges.
- **Readable labels:** every button role keeps at least a 4.5:1 contrast at rest, on hover and while
  pressed, in the dark and light themes.

Nothing else changes: shortcuts, settings and your images stay as they were.

| Platform | Direct download |
| --- | --- |
| Windows x64 | [Installer (.exe)](https://github.com/javicordero/marco/releases/download/v1.0.5/Marco-1.0.5-x64-setup.exe) |
| Debian / Ubuntu amd64 | [Package (.deb)](https://github.com/javicordero/marco/releases/download/v1.0.5/marco-image-viewer_1.0.5-1_amd64.deb) |
| Fedora / openSUSE x86_64 | [Package (.rpm)](https://github.com/javicordero/marco/releases/download/v1.0.5/marco-image-viewer-1.0.5-1.x86_64.rpm) |
| Linux x86_64 | [Per-user install (.tar.gz)](https://github.com/javicordero/marco/releases/download/v1.0.5/Marco-1.0.5-x86_64.tar.gz) |
| Linux x86_64 | [AppImage](https://github.com/javicordero/marco/releases/download/v1.0.5/Marco-1.0.5-x86_64.AppImage) |

[SHA256SUMS](https://github.com/javicordero/marco/releases/download/v1.0.5/SHA256SUMS)

## Install or update

Close Marco before updating. Windows and per-user Linux (`.tar.gz`) installs can update from the app.
Otherwise download the new file for your platform:

- **Windows x64:** run `Marco-1.0.5-x64-setup.exe`. It installs for your user without administrator
  access. The installer has no Authenticode signature, so SmartScreen may warn you.
- **Linux x86_64, per user:** verify `SHA256SUMS`, extract `Marco-1.0.5-x86_64.tar.gz` and run
  `bash install.sh --register`.
- **Debian / Ubuntu amd64:** `sudo apt install ./marco-image-viewer_1.0.5-1_amd64.deb`
- **Fedora:** `sudo dnf install ./marco-image-viewer-1.0.5-1.x86_64.rpm`
- **openSUSE:** `sudo zypper install --allow-unsigned-rpm ./marco-image-viewer-1.0.5-1.x86_64.rpm`
- **AppImage:** download `Marco-1.0.5-x86_64.AppImage`, make it executable and run it.

Linux packages are built on Ubuntu 22.04 and need glibc 2.35 or newer, a Vulkan driver and the desktop
file chooser portal.

## Verify your download

On Linux run `sha256sum --check --ignore-missing SHA256SUMS` in the download folder. On Windows compare
`Get-FileHash .\Marco-1.0.5-x64-setup.exe -Algorithm SHA256` with the matching line in `SHA256SUMS`.
