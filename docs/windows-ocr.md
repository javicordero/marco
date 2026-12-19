# OCR embebido en Windows (integración sobre el OCR optimizado)

Estado: portado sobre el OCR optimizado de Linux (datos `tessdata`
embebidos en `.gz`, instancia reutilizable, caché acotada en memoria y
worker persistente) y sobre la revisión de Rune fijada (`a32440d`), sin
verificar en un Windows real: queda pendiente el primer CI en
`windows-latest` al pushear esta rama. La distribución sigue el modelo
ya decidido en Capturador (instalador Inno por usuario sin firma
Authenticode; ver el apartado de distribución). El CI de Windows de esta
rama compila, pasa las pruebas y sube `marco.exe` como artefacto interno
de verificación; no se publica ninguna release.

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

## Distribución en Windows: el modelo es el de Capturador

- Capturador distribuye en Windows un **instalador Inno Setup 6 por usuario,
  sin firma Authenticode** (Windows puede mostrar el aviso de SmartScreen),
  que instala en `%LOCALAPPDATA%\Programs\Capturador`. Evidencia:
  `docs/instalador.md`, `packaging/capturador.iss`,
  `packaging/build-installer.ps1` y `.github/workflows/{ci,release}.yml` del
  repo de Capturador (el release compila en `windows-latest` con MSVC x64 y
  publica el instalador junto al `.bin` que consume el actualizador).
- Esa ruta de instalación es la misma que espera `vendor/rune-updater`
  (`%LOCALAPPDATA%\Programs\<app>` en `src/lib.rs`), así que el
  actualizador firmado con la clave Ed25519 del proyecto funciona igual.
  La firma Ed25519 del manifiesto del actualizador **no** es la firma
  Authenticode de Windows: Capturador no tiene certificado y publica aun
  así, asumiendo el aviso sin firmar.
- En Marco no hay que elegir tecnología nueva: cuando se prepare una
  release, se copia ese mismo patrón (`packaging/marco.iss` y
  `packaging/build-installer.ps1` adaptados, sin la tarea de Impr Pant, que
  es propia de Capturador) y el `release.yml` suma la matriz de Windows.
  El repo de Marco sigue privado, así que el actualizador seguirá
  desactivado hasta que sea público (ya lo recoge `release.yml`).
- Mientras no haya release, `.github/workflows/ci.yml` en esta rama corre
  en `windows-latest`: compila para `x86_64-pc-windows-msvc`, pasa
  `cargo test --locked`, mide `marco.exe` (tamaño y SHA-256) y lo sube
  como artefacto interno `marco-windows-x86_64`. Ese artefacto sirve para
  verificar la compilación; no es una publicación.
- Pendiente en el primer Windows real (o el primer CI): comprobar las
  dependencias del `.exe` (`dumpbin /dependents`). `kreuzberg-tesseract`
  compila Tesseract con `/MD` (`MultiThreadedDLL`); si el `.exe` importa
  `VCRUNTIME140`/`MSVCP140`, el artefacto suelto no arrancará en un Windows
  limpio sin el redistribuible VC++ y el instalador deberá incluirlo (o se
  fuerza el enlace estático). Hasta esa comprobación no se afirma que el
  `.exe` sea autocontenido. Capturador no tiene este problema porque no
  enlaza C++ de terceros con `/MD`: su exe MSVC sale de Rust/Rune.