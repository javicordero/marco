# OCR embebido en Windows (integración sobre el OCR optimizado)

Estado: portado sobre el OCR optimizado de Linux (datos `tessdata`
embebidos en `.gz`, instancia reutilizable, caché acotada en memoria y
worker persistente) y sobre la revisión de Rune fijada (`a32440d`). La
CI en `windows-latest` compila para MSVC x64, pasa las pruebas y genera
el instalador Inno como artefacto de verificación; la beta pública
0.2.0-beta.2 publica ese instalador (`Marco-0.2.0-beta.2-x64-setup.exe`)
junto a los paquetes de Linux, siguiendo el modelo ya decidido en
Capturador (instalador Inno por usuario sin firma Authenticode; ver el
apartado de distribución). Queda pendiente la primera instalación en un
Windows físico real.

## Compilación

Hace falta, además de Rust estable y CMake (solo en compilación):

- **MSVC** (recomendado): toolchain `x86_64-pc-windows-msvc` con Visual
  Studio Build Tools («Desarrollo de escritorio con C++»).
- o **GNU/MinGW**: `x86_64-pc-windows-gnu` con MinGW-w64.

El crate `kreuzberg-tesseract =1.0.0-rc.1` (MIT) compila en estático
Leptonica 1.86.0 y Tesseract 5.5.1 desde la fuente fijada, con una rama de
build específica para Windows (MSVC: `/DTESSERACT_STATIC`, runtime
`MultiThreadedDLL`; GNU: indicadores GCC). En tiempo de ejecución no se
requiere ningún `tesseract` del sistema.

```sh
cargo build --release --locked --target x86_64-pc-windows-msvc
cargo test  --locked --target x86_64-pc-windows-msvc
```

## Datos y extracción

Los datos `tessdata_fast` de español e inglés (Apache-2.0, ~6,1 MiB sin
comprimir) van embebidos en gzip (~3 MiB) con su SHA-256 fijado en
`src/ocr.rs` (véase `assets/tessdata/NOTICE.md`). Se descomprimen y se
extraen al primer uso, con verificación de hash y escritura temporal +
renombrado (con reintento tras borrar el destino en Windows), a:

- Windows: `%LOCALAPPDATA%\marco\tessdata` (respaldo:
  `%USERPROFILE%\AppData\Local\marco\tessdata`).
- Linux: `$XDG_CACHE_HOME/marco/tessdata` o `~/.cache/marco/tessdata`.

## Diferencia de plataforma en la reutilización de fotogramas

En Linux, `load::Version` compara dispositivo, inodo, longitud y marcas de
tiempo para reutilizar el fotograma anterior. Esos identificadores no
existen en Windows, así que allí la comprobación se apoya en longitud y
hora de modificación; una sustitución del archivo con igual longitud y
marca dentro de la resolución del sistema de archivos podría reutilizar el
fotograma anterior hasta la siguiente navegación.

## Licencias incorporadas

- `kreuzberg-tesseract` 1.0.0-rc.1: MIT.
- Tesseract 5.5.1: Apache-2.0. Leptonica 1.86.0: BSD de dos cláusulas.
- `tessdata_fast` (`spa`/`eng`): Apache-2.0.
- En MSVC, el runtime C se enlaza como `MultiThreadedDLL` (distribuible
  con el VC++ redistributable o enlazado estático según decida la
  distribución pendiente).

## Distribución en Windows: el modelo es el de Capturador, ya publicado

- Capturador distribuye en Windows un **instalador Inno Setup 6 por usuario,
  sin firma Authenticode** (Windows puede mostrar el aviso de SmartScreen),
  que instala en `%LOCALAPPDATA%\Programs\<App>`. Marco copia ese patrón:
  `packaging/marco.iss` y `packaging/build-installer.ps1` (adaptados, sin la
  tarea de Impr Pant, que es propia de Capturador).
- La ruta de instalación es `%LOCALAPPDATA%\Programs\marco` en minúscula:
  es la cadena exacta que espera `vendor/rune-updater`
  (`home.join("Programs").join(app)` con `app = "marco"` desde
  `rune_updater::entry("marco", ...)`), así que el actualizador firmado con
  la clave Ed25519 del propio repo funciona igual cuando llegue el canal
  estable. La firma Ed25519 del manifiesto **no** es la firma Authenticode:
  no hay certificado y Windows puede mostrar el aviso sin firmar.
- Dependencias del runtime (comprobadas): el artefacto de CI de
  `marco.exe` importa `MSVCP140.dll`, `VCRUNTIME140.dll` y
  `VCRUNTIME140_1.dll` (además de las `api-ms-win-crt-*` y las DLL del
  sistema), porque `kreuzberg-tesseract` compila Tesseract con `/MD`
  (`MultiThreadedDLL`). Capturador solo importa `VCRUNTIME140.dll` (Rust),
  así que Marco tiene una dependencia más que él. El instalador deja las
  tres DLL junto a `marco.exe` (copia lado a lado redistribuible), copiadas
  desde `System32` por `build-installer.ps1` a `packaging\redist\`; así el
  ejecutable arranca en un Windows limpio sin instalar el VC++
  Redistributable ni pedir elevación. El workflow de release y la CI
  registran las dependencias con `dumpbin /dependents` en el resumen del job.
- El icono de marca va embebido en el ejecutable (`build.rs` compila
  `packaging\windows\marco.rc` con `rc.exe` del Windows SDK) y en el
  instalador (`SetupIconFile`); ambos salen de
  `packaging\icons\build-icons.py`.
- La CI en `windows-latest` compila para `x86_64-pc-windows-msvc`, pasa
  `cargo test --locked`, mide el artefacto, registra las dependencias y
  genera el instalador con Inno como verificación (artefacto interno, no
  publicación). El workflow `release.yml` por etiqueta publica
  `Marco-<versión>-x64-setup.exe` junto a los paquetes de Linux; en
  pre-release no lleva el `.bin` firmado del actualizador.
- Sin asociaciones de archivos en Windows: el instalador usa
  `ChangesAssociations=no` como el de Capturador; quien quiera Marco como
  visor predeterminado lo ajusta en Configuración → Aplicaciones
  predeterminadas. Sin servicios, tareas programadas ni cambios de `PATH`.
- Pendiente: la primera instalación en un Windows físico real (el CI
  genera el instalador, no lo ejecuta): comprobar que arranca sin el
  redistributable previo, que el OCR extrae los datos en
  `%LOCALAPPDATA%\marco\tessdata` y que SmartScreen solo muestra el aviso
  esperado. Hasta entonces no se afirma más que «compila y empaqueta en
  `windows-latest`»; el objetivo declarado es Windows 11 x64.
