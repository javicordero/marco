# Empaquetado y distribución

Marco sigue el patrón común de la suite (véase la guía compartida,
`standards/distribucion.md`): versión única desde `Cargo.toml`, instalador
Inno por usuario en Windows y, en Linux, `.deb` para Debian/Ubuntu, `.rpm` para
Fedora/openSUSE, tarball por usuario y AppImage portable. La release publica un único `SHA256SUMS`
consolidado; los `<artefacto>.sha256` que emiten los scripts locales no se
publican en la release.

| Canal | Artefacto | Actualizador propio |
|---|---|---|
| Windows x64 | `Marco-<versión>-x64-setup.exe` (Inno por usuario, sin firma Authenticode) | Solo estable, vía el `.bin` firmado que publica la release |
| Debian/Ubuntu amd64 | `marco-image-viewer_<versión.>-1_amd64.deb` (hasta la beta.3, `marco_…`; punto en el nombre de fichero, p. ej. `0.2.0.beta.3`; la versión interna del control conserva la `~` de Debian, `0.2.0~beta.2-1`) | No: actualiza `apt` |
| Fedora/openSUSE x86_64 | `marco-image-viewer-<versión.>-1.x86_64.rpm` (mismo punto en el nombre; la versión interna conserva la `~`) | No: actualiza `dnf` o `zypper` |
| Linux x86_64 | `Marco-<versión>-x86_64.tar.gz` (por usuario, `~/.local`) | Solo estable, vía el `.bin` firmado |
| Linux x86_64 | `Marco-<versión>-x86_64.AppImage` (portable) | Con AppImageUpdate, o descargando la versión nueva |
| Linux x86_64 | `Marco-<versión>-x86_64.AppImage.zsync` | Lo usa AppImageUpdate para bajar solo los cambios; no es una descarga de usuario |

Las pre-releases publican solo los artefactos de usuario y el `.zsync` con
`SHA256SUMS`, sin `.bin`: el canal firmado (`<app>-<plataforma>-x86_64.bin`
+ `.update`) es solo del canal estable. Esa es la misma regla que aplica
Capturador.

## Windows

```powershell
cargo build --release --locked
.\packaging\build-installer.ps1   # runtime VC++ + ISCC
# o, con el binario ya compilado:
.\packaging\build-installer.ps1 -SkipBuild
```

- Inno Setup 6.3+ y un MSVC x64 con el runtime VC++ presente (las DLL
  `MSVCP140.dll`, `VCRUNTIME140.dll` y `VCRUNTIME140_1.dll` se copian desde
  `System32` a `packaging\redist\` y el instalador las deja junto a
  `marco.exe`; el OCR C++ enlaza con `/MD`, así que sin ellas el ejecutable
  no arranca en un Windows limpio). Pasa `-RedistDir <carpeta>` si están en
  otro sitio.
- Instala en `%LOCALAPPDATA%\Programs\marco` (minúscula: es la ruta que
  espera el actualizador), sin UAC, sin asociaciones de archivos y sin
  cambios de PATH. Sin firma Authenticode: puede aparecer el aviso de
  SmartScreen. El plan para firmarlo está en la
  [política de firma](../docs/code-signing-policy.md).
- El icono del ejecutable lo embebe `build.rs` (`packaging\windows\marco.rc`
  + `marco.ico`, generados por `packaging\icons\build-icons.py`); sin
  Windows SDK el ejecutable queda sin icono pero el instalador conserva el
  suyo.
- Al desinstalar se limpian solo los archivos conocidos de
  `.marco-updates`; los datos de `%LOCALAPPDATA%\marco` permanecen.

## Linux

Base de compilación de la release: Ubuntu 22.04 (glibc 2.35 o posterior).
Compilar en una distro más nueva sube el suelo de glibc del binario: el
`.deb` lo deriva con `readelf` y el tarball/AppImage lo heredan.

```sh
bash packaging/linux/build-tarball.sh   # compila y empaqueta
bash packaging/linux/build-deb.sh --skip-build
bash packaging/linux/build-rpm.sh --skip-build
bash packaging/linux/build-appimage.sh --skip-build
```

### RPM (Fedora, openSUSE y derivadas)

`build-rpm.sh` empaqueta los mismos archivos que el `.deb`. Necesita
`rpmbuild` (paquete `rpm` en Debian/Ubuntu, `rpm-build` en Fedora y openSUSE,
`rpm-tools` en Arch). Las dependencias son nombres de biblioteca, así que un
solo paquete sirve para todas las distribuciones; las que se cargan con
`dlopen` se declaran a mano en el script. El paquete no va firmado:

```sh
sudo dnf install ./marco-image-viewer-<versión.>-1.x86_64.rpm                              # Fedora
sudo zypper install --allow-unsigned-rpm ./marco-image-viewer-<versión.>-1.x86_64.rpm      # openSUSE
```

El `.rpm` y el `.deb` se llaman `marco-image-viewer` porque Debian, Ubuntu,
Fedora y openSUSE ya distribuyen un `marco`, el gestor de ventanas de MATE: con el mismo nombre,
una actualización del sistema sustituiría el visor por él. El ejecutable sigue
siendo `marco`, así que se declaran incompatibles con él. El `.deb`
nuevo sustituye al antiguo `marco` de las betas al instalarlo.

### AppImage y dependencias

El AppImage necesita `linuxdeploy` y `appimagetool` en `PATH` (o las
variables `LINUXDEPLOY`/`APPIMAGETOOL`); el workflow de release descarga
las herramientas fijadas en `capturador` (linuxdeploy
`1-alpha-20251107-1`). Con `--appdir-only` el script de AppImage solo
prepara el `AppDir`, sin empaquetar las bibliotecas.

El AppImage lleva dentro su información de actualización. Con `zsyncmake`
(paquete `zsync`) el script genera además el `.zsync`. Una pre-release sigue
todas las versiones publicadas; una estable, solo las estables.

Dependencias en ejecución: el binario solo enlaza directamente libc,
libstdc++ y libgcc_s (el OCR va enlazado en estático dentro del binario);
Rune carga por `dlopen` libxkbcommon, libwayland-client, las bibliotecas
cliente de X11 y Vulkan.
El `.deb` lo declara en `Depends`/`Recommends`; el tarball no resuelve
nada (mismo sistema de bibliotecas), y el AppImage empaqueta las
bibliotecas con `linuxdeploy` y lleva aparte `libxkbcommon-x11`, que `AppRun`
usa solo si el sistema no la tiene.

## Iconos

Fuente única: `packaging/icons/marco-36x32.png` (copia exacta del icono
oficial de la ficha del proyecto). `python3 packaging/icons/build-icons.py`
regenera `packaging\windows\marco.ico`, los PNG hicolor de
`packaging\linux\icons\` y el SVG, sin dependencias externas.