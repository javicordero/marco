# Verificación de Marco

Separar tres niveles: Rust/Rune sin compositor, eventos de escritorio sobre una
salida Wayland privada y uso humano en Plasma. Los scripts de escritorio
usan una salida privada sin XWayland. No enviar eventos a la sesión personal.

## Pruebas automáticas

```sh
cargo fmt --check
cargo build --locked --release
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --locked --release
```

En `src/tests.rs` se prueban datos de archivo reales generados durante los
tests y eventos del `Runtime` de Rune. `ui::tests::contrast` mide la luminancia
de los pares utilizados, antes del suavizado. No verifica la locución de un
lector de pantalla. Los ajustes persistidos tienen pruebas propias en
`src/settings.rs` (valores por defecto, precedencia fichero/entorno,
ida y vuelta con claves desconocidas —incluida una heredada `ocr_langs`
ignorada—, guardado en directorio temporal) y la clave de caché de OCR.
La ausencia del engranaje ⚙ y de su popover de ajustes en la barra
superior se prueba con eventos del `Runtime`
(`no_settings_gear_or_popover_in_top_bar` y `narrow_toolbar_and_languages`),
con el botón «Texto» presente; el OCR es siempre ES+EN.

## Ventanas nativas

Con `sway`, `swaymsg`, `wtype`, `grim`, Bash, FFmpeg y Python 3 en el PATH,
y una sesión Linux con los controladores y el portal KDE de la
[guía de instalación](packaging.md). La prueba de arrastre usa un emisor
independiente GTK3 de URI, con compilador C, pkg-config, wayland-scanner y
el XML de `wayland-protocols-wlr` del caché de Cargo. El asiento virtual
necesita un dispositivo puntero antes de que los clientes reciban eventos.
No son dependencias del visor.

```sh
bash scripts/fixtures.sh
timeout 15 bash scripts/virtual.sh bash scripts/native.sh target/fixtures/3840x2160.png
timeout 15 bash scripts/virtual.sh dbus-run-session -- bash scripts/dialog.sh
bash scripts/build-drag.sh
timeout 15 bash scripts/virtual.sh bash scripts/drag.sh
timeout 15 bash scripts/virtual.sh dbus-run-session -- bash scripts/theme.sh
timeout 15 bash scripts/virtual.sh bash scripts/recovery.sh
timeout 15 bash scripts/virtual.sh bash scripts/race.sh
# Tras instalar, con Capturador en la carpeta hermana:
timeout 15 bash scripts/virtual.sh bash scripts/desktop.sh
```

Los tiempos entre eventos dejan terminar el trabajo asíncrono en el equipo de
referencia. Son pruebas funcionales, no mediciones. Si el equipo es más lento,
revisar las capturas y los tiempos antes de interpretar una diferencia.
`target/native` conserva las ventanas recortadas por `grim`, los árboles del
compositor y las marcas de dibujo. En `scripts/dialog.sh` la ruta se teclea en
el portal de archivos de KDE de un bus privado. `scripts/theme.sh` usa HOME,
configuración y bus privados para cambiar de esquema.

## Evidencia por criterio de docs/inicio.md

| # | Prueba y resultado |
|---|---|
| 1 | CLI, `fit.png` y título en `fit.json`; `fit_real_size_anchor_and_drag` comprueba el tope a escala 1,25. |
| 2 | `Ctrl+O` con `wtype`, ventana «Abrir imagen» del portal KDE, confirmación y título nuevo en `target/done.json`; cancelación en `dialog_focus_drop_and_last_request`. |
| 3 | `drag.sh`: transferencia nativa GTK3 → Wayland → Marco, comprobación del título. `Runtime::drop_files` prueba una nueva petición con otra en curso. |
| 4 | `1`, `0` y `actual.png`; `fit.png` y `back.png` idénticos al regresar al original. |
| 5–6 | `wheel_event` y arrastre sobre el lienzo. Comprobación numérica del punto anclado y del desplazamiento; `drag.sh` inyecta rueda y botón principal, se comparan tres capturas. |
| 7 | Flechas en `native.sh` entre PNG y JPEG 48 MP; `folder_and_decoding` comprueba orden 2/10/100, texto omitido, desaparición y ambos extremos. |
| 8 | Truncado PNG/JPEG y falso PNG en `folder_and_decoding`. `failures_preserve_picture_and_navigation` conserva la última buena y recupera la navegación. |
| 9 | Apertura Wayland 48 MP, imagen posterior al primer dibujo. `race.sh` solicita otra imagen o cierra durante la carga del JPEG. El título obsoleto no se publica; el PNG nuevo llega a pantalla. |
| 10 | Contraste y escalas 1/1,25/2. `theme.sh` cambia BreezeLight → BreezeDark con el visor abierto en Sistema; se revisaron las capturas de ambos temas. |
| 11 | Tab, espacio, cancelación y retorno de foco en Rune. Foco visible en `small.png`, `F11`, `Esc` y cierre con `Ctrl+W` en Wayland. |
| 12 | `recovery.sh`: archivo modo 000, falso PNG, truncado y fin de carpeta. Se verifican los errores y la igualdad de píxeles de la zona central, después se vuelve a una imagen válida. |
| 13 | `ocr_extracts_spanish_text_and_repairs_extract`: decodifica `tests/fixtures/ocr-es.png` («¡Hola! El niño come pan. / La cigüeña está en España. / Árbol, útil, fácil y café.»), reconoce el texto con el motor embebido y comprueba que contiene «niño», «España» y «café»; además verifica la extracción a caché y que un archivo corrupto se sustituye al comprobar el SHA-256. En el equipo de referencia no hay `tesseract` del sistema. |
| 14 | `ocr_panel_copy_and_stale_result`: con el portapapeles en memoria de Rune (`Runtime::use_clipboard`), el botón de copia deja «Hola niño» en el portapapeles y activa el tick; `select_words_on_image_and_copy_in_place` comprueba con OCR real el clic, el arrastre inverso con zoom a escalas 1/1,25/2, la posición fija del botón y la caducidad del tick. `ocr_context_shortcut_and_transcript` comprueba clic derecho, copia parcial y total, `Ctrl+C` y `Esc` en el visor y el panel. `transcript_scrolls_without_zooming` comprueba el desplazamiento del panel. Al cambiar de imagen se limpia la selección y un resultado tardío de la generación anterior se descarta. El portapapeles real de Plasma (Wayland) no se ejercita en esta prueba; se verifica la abstracción de Rune en el pin fijado. |

## Imágenes de los README

Generar el mapa con `node ../mypc-platform/mapa-readme.mjs marco docs/assets`.
La tarjeta #008 queda sin dibujo hasta la publicación de la web. Las vistas
oscuras muestran el PNG de ejemplo `docs/capturas/actual/panel-lote-oscuro.png`
de [Capturador](https://github.com/javicordero/capturador/tree/a9e9206/docs/capturas),
escena Rune del panel con datos sintéticos, no una captura personal. Véase
[el aviso MIT del recurso](assets/Capturador-LICENSE). Las vistas claras
usan los mapas al 100 %. `bash scripts/virtual.sh bash scripts/screenshots.sh` reproduce las cuatro con
el ejecutable release y añade el marco exterior. Se revisan los PNG creados,
no solo la salida de los comandos.


## Integración verificada el 13 de diciembre de 2026

Se generó un PNG nuevo en un perfil temporal con el ejecutable de Capturador.
Es una captura de su panel Rune con datos sintéticos, idéntica por SHA-256 al
recurso de su README. Con la instalación real, `gio launch` pasó el archivo a
Marco usando `%f`, incluyendo espacios en el nombre. `scripts/desktop.sh`
comprobó el título de «Captura 2.png», pulsó `1`, pasó a «Captura 10.png»,
regresó y cerró. Reproducción desde Marco:

```sh
out="$PWD/target/capturador"
mkdir -p "$out"
CAPTURADOR_SHOT=panel XDG_CONFIG_HOME="$out" XDG_DATA_HOME="$out" \
  ../capturador/target/debug/capturador --snap "$out/nueva.png" \
  --theme dark --scene lote --size 572x176 --scale 2 --settle
CAPTURE="$out/nueva.png" bash scripts/virtual.sh bash scripts/desktop.sh
```

Se ejecutaron los comandos de los dos prompts de instalación en un HOME de
prueba con espacios, se abrió cada mapa, se validó el lanzador y se comprobó
la retirada del binario, del `.desktop` y de las entradas MIME. La prueba
ejecutó los comandos directamente, sin iniciar otra conversación de IA. En la
cuenta real se desinstaló y reinstaló Marco. GIO y `xdg-mime query default`
volvieron a indicar Chrome en el instalador original sin registro MIME.
La instalación actual selecciona Marco automáticamente. En un perfil de prueba
con espacios, `--register` conservó Chrome para PNG; la instalación sin opciones
lo sustituyó. Se comprobó `KApplicationTrader::preferredService` para los 12
tipos MIME y se verificó la caché vacía tras desinstalar. Sin preferencia
explícita, GIO y KDE pueden ordenar distinto.
En la cuenta real, KDE y `xdg-mime query default` confirmaron Marco para
los 12 tipos después de instalar sin opciones. La prueba
`more_formats_and_rgb_png` compara píxeles y navegación entre formatos.
`previous_frame_revalidates_the_open_file` comprueba la identidad de los
píxeles al volver, la sustitución atómica, la corrupción y el borrado.
El [A/B de navegación](rendimiento.md) distingue retorno y recorrido lineal.
No hay icono propio ni caché de iconos que retirar. Las insignias descargadas
miden 91 + 91 px y 133 px en su línea aparte; los dos fondos y el glifo
coinciden con la ficha. Las capturas son de ventanas nativas en Sway virtual.
No se ha revisado el render en la aplicación móvil de GitHub.

## Comprobación humana pendiente

En una sesión Plasma desbloqueada, guardar una captura nueva en Capturador.
Desde el gestor de archivos elegir **Abrir con → Marco**. Comprobar el título,
ajuste, `1`, `0`, rueda sobre una esquina, arrastre sin mover la ventana,
flechas y los dos límites. Arrastrar una segunda captura, cancelar `Ctrl+O`
y verificar el foco. Repetir con `denied.png`, `truncated.png` y un JPEG grande;
cerrar durante la carga. Cambiar el tema de Plasma con Marco en Sistema y
probar un modo explícito, ambos idiomas y una ventana estrecha.
