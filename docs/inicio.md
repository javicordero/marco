# Marco — inicio

Relevo actualizado tras la fase 2. El encargo y la tabla de aceptación son la
referencia funcional; las propuestas y dudas de fase 1 se conservan como
contexto. Véanse [decisiones](decisiones.md), [pruebas](pruebas.md),
[mediciones](rendimiento.md) e [instalación](packaging.md).

## 1. Encargo

- **Nombre oficial:** Marco, provisional y pendiente de confirmar.
- **Repositorio:** `javicordero/marco`, público desde el 2026-12-19 (beta 0.2.0-beta.2).
- **Objetivo:** ver imágenes locales en Linux, incluidas las capturas que genera
  Capturador, sin depender de otra aplicación.
- **Plataformas:** Linux y Windows (beta 0.2.0-beta.3). El equipo de referencia
  usa KDE Plasma con Wayland; X11 está por confirmar y Windows 11 x64 es el
  objetivo declarado, pendiente de la primera comprobación física.
- **Identificador web:** `marco` (#003), reservado. Ficha en la guía común.
- **Estado:** visor 0.2.0-beta.3 público para Linux x86_64 y Windows x64, revisión de Rune
  `a32440d`. Implementados los doce flujos y, después, el reconocimiento de
  texto (OCR) con motor embebido en el binario; ver los límites de las pruebas.

### Requisitos del usuario

- «El nombre provisional es marco.»
- «Es para ver las imágenes.»
- «Ya que tenemos el capturador […] no podemos abrir la captura u otras
  imágenes.» Es decir, Capturador produce capturas pero no las muestra; Marco
  debe cubrir esa necesidad y servir también para otras imágenes.
- GitHub `javicordero/marco`, privado salvo indicación expresa.
- Plataformas: Linux.

### Funciones obligatorias propuestas para la primera versión

Son una propuesta a confirmar; el usuario no detalló la lista.

1. **Abrir una imagen** desde la línea de comandos, el diálogo del sistema y
   arrastrando un archivo sobre la ventana. Debe aceptar la ruta que le pase
   Capturador o el gestor de archivos.
2. **Mostrarla ajustada a la ventana** al abrir, respetando la orientación EXIF,
   sin ampliar por encima del 100 % en el modo ajustado y con el fondo adecuado
   para imágenes transparentes.
3. **Zoom y desplazamiento**: rueda o gesto sobre el punto señalado, 100 %, ajuste
   y arrastre para recorrer la imagen ampliada.
4. **Navegar por la carpeta**: imagen anterior y siguiente con el teclado,
   ordenadas de forma natural, omitiendo archivos que no sean imágenes.
5. **Errores recuperables**: un archivo corrupto, truncado o de formato no
   admitido muestra el nombre y el motivo, y la ventana sigue permitiendo abrir
   otra imagen o navegar.
6. **Integración con el escritorio**: tema claro, oscuro o del sistema; título con
   el nombre del archivo; pantalla completa; textos en español e inglés.
7. **Respuesta fluida**: la ventana aparece y responde mientras se decodifica una
   imagen grande; una segunda apertura cancela o descarta el trabajo anterior.

### Exclusiones de la primera versión

- Edición, recorte, rotación persistente o conversión de formato.
- Biblioteca, catálogo, favoritos, etiquetas o búsqueda.
- Nube, cuentas, telemetría y red.
- Vídeo, PDF y documentos.
- Windows en esta primera fase.
- RAW, HEIC/AVIF y SVG como formatos obligatorios; se decidirán después de medir
  el coste de sus decodificadores.
- Varias ventanas y varias instancias coordinadas; primero una ventana.
- Sandbox de decodificación; se valorará si se aceptan imágenes no confiables.

### Dudas para la fase 2

- ¿«Marco» es el nombre definitivo o solo el provisional? ¿El repositorio se queda
  como `marco`?
- ¿La prioridad es abrir una imagen suelta o recorrer carpetas completas? ¿Hace
  falta una tira de miniaturas?
- ¿Qué formatos son imprescindibles además de PNG y JPEG? ¿GIF animado? ¿WebP?
- ¿Debe ser el visor predeterminado del escritorio para PNG y JPEG?
- ¿Basta una ventana o se espera reutilizar una instancia al abrir otra imagen?
- ¿Se necesita rotar o reflejar sin guardar, como ayuda de lectura?
- ¿Hay que recordar tamaño y posición de la ventana, zoom y carpeta entre
  sesiones?
- ¿Se admiten imágenes no confiables y, por tanto, hace falta aislamiento?

## 2. Criterios de aceptación

Cada fila describe una acción del usuario y un resultado observable. Se
verificarán en el escritorio real además de en las pruebas automáticas.

| # | Acción | Resultado observable |
|---|---|---|
| 1 | Ejecutar `marco ~/Imágenes/captura.png` | Se abre una ventana con la captura ajustada, el nombre en el título y sin ampliarla por encima del 100 %. |
| 2 | Pulsar `Ctrl+O` y elegir otra imagen | La imagen nueva sustituye a la anterior sin reiniciar la aplicación. |
| 3 | Arrastrar un PNG sobre la ventana | Se muestra ese PNG y se actualiza el título. |
| 4 | Pulsar `1` y después `0` | `1` muestra la imagen al 100 % y `0` vuelve a ajustarla a la ventana. |
| 5 | Girar la rueda sobre una esquina de la imagen | El zoom cambia manteniendo bajo el cursor el mismo punto de la imagen. |
| 6 | Arrastrar con el botón principal sobre una imagen ampliada | La imagen se desplaza y no se mueve la ventana. |
| 7 | Pulsar `←` y `→` | Se muestran la imagen anterior y la siguiente de la carpeta en orden natural; los archivos que no son imágenes se omiten. En el primer o último archivo se indica que no hay más y la ventana sigue usable. |
| 8 | Abrir un PNG truncado o un `.txt` renombrado | Aparece un mensaje con el nombre y el motivo; se puede abrir otra imagen o navegar sin reiniciar. |
| 9 | Abrir un JPEG de 8000 × 6000 | La ventana aparece y responde mientras termina la decodificación; se puede cancelar con otra apertura o cerrar. |
| 10 | Cambiar el tema del sistema con la ventana abierta | La interfaz cambia sin reiniciar y mantiene el contraste de texto, foco y controles. |
| 11 | Recorrer abrir, navegar, ampliar, ajustar y cerrar solo con teclado | Todas las acciones se alcanzan, el foco es visible y al cerrar un diálogo vuelve al control de origen. |
| 12 | Abrir un archivo sin permisos de lectura | Se explica el fallo y la aplicación no se bloquea ni pierde la imagen anterior. |
| 13 | Pulsar «Texto» (`Ctrl+T`) sobre una captura con texto y copiarlo | Se reconoce el texto sin instalar nada (motor y datos ES+EN embebidos), se selecciona por palabras sobre la imagen y «Copiar» confirma con un ✓. El clic derecho y `Ctrl+C` copian la selección. «Copiar todo» y el panel opcional «Ver texto» permiten revisar o copiar la transcripción completa. |
| 14 | Cambiar de imagen mientras el OCR anterior aún no ha vuelto | El resultado obsoleto se descarta; la selección no muestra texto de la foto anterior. |

**Primera tarea completa:** abrir desde el gestor de archivos la última captura
de Capturador, verla ajustada, ampliarla al 100 %, recorrer la carpeta con las
flechas y cerrar la ventana.

**Fallo del que se debe poder recuperar:** seleccionar un archivo corrupto
mientras hay una imagen válida abierta; el error no debe destruir la sesión ni
impedir abrir el archivo correcto a continuación.

## 3. Referencias

Búsqueda realizada el 2026-12-13. Los enlaces están fijados a un commit para que
la evidencia no cambie. No se ha copiado código ni recursos.

| Fuente (licencia) | Enlace y evidencia | Qué hace y cómo se comprobó | Qué probar en Marco | Límites |
|---|---|---|---|---|
| **Loupe** (GNOME Image Viewer), GPL-3.0-or-later | [README](https://gitlab.gnome.org/GNOME/loupe/-/blob/caf0713313805f08ef8be49cbde52c1df3cda87d/README.md) · [decodificador por teselas](https://gitlab.gnome.org/GNOME/loupe/-/blob/caf0713313805f08ef8be49cbde52c1df3cda87d/src/decoder/tiling.rs#L19-L28) · [zoom](https://gitlab.gnome.org/GNOME/loupe/-/blob/caf0713313805f08ef8be49cbde52c1df3cda87d/src/widgets/image/zoom.rs#L21-L69) | Visor de GNOME en Rust + GTK4. El comentario de `tiling.rs` explica que no siempre cabe la imagen completa en VRAM y que conviene componer solo las teselas visibles. `zoom.rs` ajusta el zoom alrededor del cursor y limita el modo «best fit» al 100 %. Leído en el código del commit indicado. | Separar vista y decodificación; estudiar teselas o una versión reducida para imágenes enormes; copiar la idea de zoom anclado al cursor y el tope del ajuste. | Depende de GTK4/libadwaita y de `glycin`, no de Rune. Incluye edición, fuera del alcance. Sus cargadores son procesos externos que hay que empaquetar. |
| **qView**, GPL-3.0 | [lectura y color](https://github.com/jurplel/qView/blob/b8b993a5e0433ba7fa066e68d2346cc7dd1a7a8c/src/qvimagecore.cpp#L112-L169) · [límite de asignación](https://github.com/jurplel/qView/blob/b8b993a5e0433ba7fa066e68d2346cc7dd1a7a8c/src/qvimagecore.cpp#L24) · [zoom](https://github.com/jurplel/qView/blob/b8b993a5e0433ba7fa066e68d2346cc7dd1a7a8c/src/qvgraphicsview.cpp#L368-L406) · [CLI](https://github.com/jurplel/qView/blob/b8b993a5e0433ba7fa066e68d2346cc7dd1a7a8c/src/main.cpp#L18-L37) | Visor mínimo en Qt. Lee en un hilo aparte con `QtConcurrent`, aplica la orientación EXIF (`setAutoTransform`), convierte el perfil ICC y fija `QImageReader::setAllocationLimit(8192)`, el límite de asignación de Qt en megabytes. El zoom conserva el punto bajo el cursor y recalcula la escala con un temporizador para no hacerlo en cada evento. `main.cpp` abre el primer argumento posicional. Leído en el código. | Repetir la lectura fuera del hilo de interfaz, el límite de memoria y el zoom diferido; validar la ganancia de calidad al reescalar solo al reposar. | Qt/C++ y GPL-3.0: no se puede reutilizar el código en un proyecto con otra licencia. Su caché y su preloader añaden estados que Marco aún no necesita. |
| **swayimg**, MIT | [zoom](https://github.com/artemsen/swayimg/blob/8ebd1a244c5175868561f0c7a887252b1da000d6/src/viewer.cpp#L182-L215) · [render por software](https://github.com/artemsen/swayimg/blob/8ebd1a244c5175868561f0c7a887252b1da000d6/src/render.cpp#L15-L16) · [Wayland y escala fraccionaria](https://github.com/artemsen/swayimg/blob/8ebd1a244c5175868561f0c7a887252b1da000d6/src/ui_wayland.cpp#L801-L847) · [README](https://github.com/artemsen/swayimg/blob/8ebd1a244c5175868561f0c7a887252b1da000d6/README.md) | Visor nativo de Wayland y DRM en C++. Mantiene el punto bajo el cursor al cambiar la escala, reparte el reescalado por software entre hilos y usa búferes `wl_shm` con escala fraccionaria. El README documenta precarga en otro hilo y multitud de formatos mediante bibliotecas del sistema. Leído en el código y el README. | Tomar como referencia de comportamiento en Wayland y de escala fraccionaria; comprobar si Rune ya resuelve el búfer y no reimplementarlo. | C++ y Meson; usa bibliotecas nativas por formato. Composición por CPU, no GPU. No sirve como base de código Rust. |
| **Capturador**, MIT | [Cargo.toml](https://github.com/javicordero/capturador/blob/24f222967c87573d9c9bbb10fede8268ea5594ae/Cargo.toml) · [validación PNG](https://github.com/javicordero/capturador/blob/24f222967c87573d9c9bbb10fede8268ea5594ae/src/png.rs#L1-L6) · [contabilidad de píxeles](https://github.com/javicordero/capturador/blob/24f222967c87573d9c9bbb10fede8268ea5594ae/src/image_budget.rs#L1-L28) | Aplicación de la familia en Rust + Rune (revisión `a32440d`) que ya genera y decodifica PNG con el crate `image`. Valida firma, IHDR y CRC antes de decodificar y cuenta los bytes RGBA8 para presupuestar cachés. Revisado en el repositorio y en su historial. | Usar el mismo patrón de validación barata y de presupuesto; reutilizar las convenciones de Rune, tema, idioma y diálogo de archivos. | Es un capturador, no un visor: no resuelve zoom, navegación ni decodificación progresiva. Su soporte de Linux está en validación y su interfaz está pensada para Windows. |

### Referencia técnica complementaria

**glycin**, MPL-2.0 OR LGPL-2.1-or-later, en la revisión que usa Loupe
([`a83c48d`](https://gitlab.gnome.org/GNOME/glycin/-/tree/a83c48d7506d2f02c573e0d686d62b6d4f2f77e9)):
decodifica en cargadores modulares aislados con memfd, sockets Unix y espacios de
nombres de Linux. Su README lo presenta como «sandboxed image decoding» y limita
el aislamiento a Linux. Es la opción a comparar si en la fase 2 se decide aceptar
imágenes no confiables; añade procesos y empaquetado.

### Decisiones que conviene comparar o medir en la fase 2

- **Decodificación:** una sola decodificación completa frente a vista previa +
  completa frente a teselas. Medir primera pintura, memoria y zoom en PNG/JPEG de
  4K y 8K.
- **Cargador:** crate `image` en Rust puro frente a `glycin` frente a
  bibliotecas del sistema. Comparar formatos, peso, licencias y aislamiento.
- **Representación:** imagen completa en `rune::Image` con escalado de GPU frente
  a reescalado en CPU. Medir calidad al ampliar, coste por frame y memoria.
- **Carpeta:** escaneo perezoso frente a completo, orden natural, precarga de
  vecinos y reacción a archivos que cambian o desaparecen.
- **Gestos:** rueda como zoom o como desplazamiento, anclaje al cursor, límites y
  comportamiento del trackpad en KDE Wayland.
- **Apertura:** una instancia por archivo o ventana única reutilizada; registrar
  Marco como manejador de PNG/JPEG y probar la apertura desde Capturador.
- **Color y orientación:** EXIF, perfil ICC, fondos transparentes y contraste en
  ambos temas.
- **Memoria:** límite por imagen y política al abrir otra; comparar con el
  presupuesto de Capturador.

## 4. Estado histórico al terminar la fase 1

### Estructura creada

```text
marco/
├── AGENTS.md
├── Cargo.toml
├── Cargo.lock
├── README.md
├── .gitignore
├── docs/inicio.md
└── src/main.rs
```

- Creado con `cargo init --bin --vcs none` y Git en la rama `main`.
- `.gitignore` ignora `/target/`; `Cargo.lock` se conserva.
- Sin dependencias: la revisión de Rune y el resto se eligen en la fase 2.
- `README.md` describe el objetivo y el estado real; `AGENTS.md` enlaza la guía
  compartida.

### Remoto y visibilidad

- Repositorio `javicordero/marco`, **privado**, creado el 2026-12-13.
- Remoto `origin` verificado con `gh repo view`.
- Pendiente: registrar el proyecto y su identificador web en la guía compartida
  durante la fase 2, junto con la ficha y la paleta.

### Comandos y resultados

| Comando | Resultado |
|---|---|
| `cargo check` | Correcto, sin avisos. |
| `cargo fmt --check` | Correcto, sin diferencias. |
| `git diff --cached --check` | Correcto antes del commit inicial. |
| `gh repo view javicordero/marco` | Privado, rama por defecto `main`, URL `https://github.com/javicordero/marco`. |
| `git push -u origin main` | Rama publicada y configurada para seguir `origin/main`. |

Commit inicial publicado: `734d110` (`chore: prepare Marco image viewer project`).

### Bloqueos y pendientes originales

- Confirmar el nombre definitivo y el alcance de las funciones obligatorias.
- Elegir la revisión de Rune y verificar que compila y abre una ventana en el
  equipo de referencia.
- Decidir formatos, licencia, interfaz y paleta.
- Crear la ficha en `paletas/` y solicitar el icono oficial cuando exista
  identidad visual.

## 5. Relevo tras la fase 2

- Ejecutable: `cargo build --locked --release`, instalación con
  `bash scripts/install.sh`. Ver ambos README.
- PNG, APNG, JPEG, WebP, GIF, BMP, TIFF, ICO y Netpbm (imagen fija); abre, ajusta, amplía y recorre la
  carpeta sin miniaturas. Reutiliza una imagen anterior de hasta 32 MiB en RAM.
  Una ventana por ejecución, con selección automática como visor predeterminado
  al instalar y sin guardar la sesión. Sin conversión ICC, aislamiento ni
  animación. Nombre y licencia de distribución pendientes de confirmación.
- Pruebas y límites: [matriz de aceptación](pruebas.md). Falta la comprobación
  humana en Plasma desbloqueada, con una captura nueva y periféricos físicos.
- Web: dar de alta `marco` (#003) en ambas traducciones, publicar el icono
  y activar las series del catálogo. El PNG oficial ya está importado en la
  aplicación (icono de ventana y lanzador) y en la cabecera de ambos README.
- Público desde la 0.2.0-beta.2 (2026-12-19), con instalador de Windows y los
  cuatro canales de descarga de Capturador (`.exe`, `.deb`, tarball y AppImage) en
  pre-release, sin canal firmado. Enlazarlo desde el sitio público queda a
  decisión editorial. La ficha `projects/marco` se actualiza aparte: Windows pasa
  a `active` solo con la publicación verificada.
