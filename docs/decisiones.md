# Marco 0.1 · decisiones y evidencias

Las [referencias de fase 1](inicio.md#3-referencias) se contrastaron con el
código de qView, Loupe, swayimg y Capturador. No se reutiliza el código de los
visores. Alcance: una ventana por lanzamiento, ver y recorrer imágenes locales.
Marco es provisional. El repositorio se hizo público el 2026-12-19 y la
distribución se publica bajo licencia MIT, confirmada por el titular ese
mismo día (véase `LICENSE` en la raíz).

## De la ruta al último dibujo

1. El primer argumento `OsString`, el portal (`Tx::open_file`) y el primer
   archivo de un lote soltado convergen en `State::open`. Solo se convierte el
   nombre a texto para presentarlo. `App::args([])` reserva los argumentos para
   la aplicación. La CLI acepta un separador `--`.
2. El estado de la UI posee una imagen visible y su ruta, el cursor de navegación,
   la cámara, la operación activa y como máximo una petición pendiente. La ruta
   fallida puede ser distinta del título de la imagen que se conserva. El pie
   muestra el fallo y el nombre; deja el puntero encima para leer textos largos.
3. Como en qView, la E/S y el códec se ejecutan en otro hilo. `AppHandle::update`
   despierta a Rune una vez. Al recibir otra apertura durante la carga, se sustituye
   la pendiente; al volver, el primer resultado se destruye **antes** de lanzar
   el último. El códec en curso no se interrumpe. Las repeticiones de flecha en
   vuelo se agrupan, no hay una cola de saltos. Cerrar la única ventana termina
   el proceso sin esperar la lectura ni modificar el original. No hay sondeo.
4. Una carga correcta sustituye la imagen, cambia el título y restablece el
   ajuste. `image` decodifica el formato detectado por contenido y aplica EXIF
   antes de obtener RGBA8. `Pixels::from_rgba` adquiere el vector. El árbol
   conserva un handle, no otra copia de la imagen por evento. El controlador y
   Rune pueden retener una textura anterior hasta terminar el frame.
5. Con la rueda se actualizan escala y desplazamiento, conservando el punto que
   señala el ratón. `origin` centra la imagen y suma el desplazamiento. Un zoom
   de 1 divide las dimensiones físicas por `Env::scale` para obtener puntos de
   ventana. El arrastre usa el desplazamiento inicial más el recorrido acumulado.
   El lienzo está recortado y separado de la barra. La rueda no vuelve a decodificar.

## Elecciones

| Problema y fuente | Decisión, motivo y comprobación |
|---|---|
| API inestable de Rune | Mismo pin que Capturador, `a32440d3cf787e90bb9eafcf6618ea1b67eadfac`, y nueve parches de su [manifiesto](https://github.com/anomalyco/rune/blob/a32440d3cf787e90bb9eafcf6618ea1b67eadfac/Cargo.toml). Contraste con `examples/drop-files`, `crates/rune/src/{file_dialog,app/observability}.rs` y `crates/rune-image/src/pixels.rs`. Verificar con `cargo tree --locked`, ventana y portal reales. |
| Archivos incompletos y memoria · Capturador `png.rs`, `image_budget.rs` | Firma con `image`, JPEG YCbCr y gris directos a RGBA con `zune-jpeg`, PNG RGB8 opaco no entrelazado sin EXIF ni animación por filas con `png`, resto con `image`, comprobación del bloque IEND final y búsqueda de EOI en los últimos 4096 bytes de JPEG. Esto puede rechazar archivos con datos añadidos y no garantiza detectar toda corrupción. Máximo 8192 por eje, 256 MiB de archivo y de datos decodificados, límites del códec aparte. No es un tope de RSS: una imagen anterior, orientación, temporales, subida y GPU pueden coexistir. Pruebas de truncado, texto y 48 MP. |
| Fluidez · Loupe y qView | Imagen completa sin teselas. Al navegar se puede reutilizar la anterior si ocupa hasta 32 MiB en RGBA. Se reabre el archivo y se compara dispositivo, inodo, longitud, mtime y ctime del descriptor con los de antes y después de decodificar. No garantiza detectar cambios en sistemas con marcas de tiempo imprecisas. Sin precarga ni caché en disco. Para 48 MP el coste de copiar RGBA sí se observó; se eliminó con `into_rgba8`. Ver [mediciones](rendimiento.md). Considerar teselas para tamaños mayores o si la subida bloquea el dibujo. No hay aislamiento de códec ni gestión ICC; se presupone sRGB. GIF, WebP y PNG animados: imagen fija. TIFF: primera página. Los ICO con PNG incrustado requieren RGBA8. |
| Zoom · Loupe y swayimg | Píxeles físicos al 100 %, ajuste limitado, filtro lineal de Rune y zoom del 0,5 al 3200 %. El fondo gris permite ver transparencias en ambos temas. Verificar anclaje, arrastre y escalas 1, 1,25 y 2. |
| Carpeta cambiante | Cada flecha busca el vecino en una pasada, sin ordenar ni guardar la carpeta. Se compara el nombre antes de construir rutas y solo se consulta el tipo de archivo si mejora el candidato. Números por longitud y dígitos, letras ASCII sin distinguir mayúsculas y desempate por nombre original. Solo extensiones declaradas, archivos regulares; un PNG corrupto con esa extensión se puede visitar y saltar. Prueba de eliminación entre dos consultas. |
| Coherencia · Capturador `panel_theme.rs` y guía de interfaz | Barra compacta con acción principal, tema efectivo de Rune, foco de 2 puntos y colores sRGB convertidos por `rune::color::hex`. Botones, etiquetas accesibles, ayudas y mensajes ES/EN. Cambios al momento; idioma y tema se persisten (abajo). Pruebas de contraste y ventana estrecha. |
| Texto de la imagen (OCR) | Botón «Texto» / `Ctrl+T` activa la selección sobre la imagen. Se proyectan las cajas TSV de Tesseract con el zoom y origen del visor. La barra de estado muestra una vista previa y «Copiar» (`Ctrl+C`, `Tx::copy_then` de Rune) cambia su icono por un tick durante 1,6 s al confirmarse la copia. El motor va dentro del binario: el crate `kreuzberg-tesseract =1.0.0-rc.1` (MIT) compila en estático Leptonica 1.86.0 y Tesseract 5.5.1 desde la fuente fijada durante la compilación (hace falta CMake solo para compilar; en tiempo de ejecución no se requiere ningún `tesseract` del sistema, comprobado con `ldd`). Los datos `tessdata_fast` de español e inglés (Apache-2.0, ~6,2 MiB extraídos) van embebidos comprimidos con gzip (~3,0 MiB en el binario) y se extraen al primer uso, reutilizando una única instancia de Tesseract en el trabajador y una caché de resultados acotada en memoria (4 entradas/1 MiB de texto y cajas, sin disco); véanse las mediciones en [rendimiento](rendimiento.md) a `$XDG_CACHE_HOME/marco/tessdata` (o `~/.cache/marco/tessdata`), verificando el SHA-256 fijado en `src/ocr.rs` antes de usarlos; sin descargas ni red al usar la app. El OCR corre en un hilo `marco-ocr` sobre los píxeles ya orientados, ligado a la generación de la imagen mostrada: al cambiar de foto se descarta el resultado obsoleto, como en la carga. El arrastre selecciona palabras consecutivas en orden de lectura. «Ver texto» abre un panel desplazable con selección por caracteres. En Linux el menú contextual se dibuja en la ventana (el menú nativo de Rune en este pin solo funciona en macOS y Windows). El menú y la barra conservan la selección al copiar con `keeps_text_selection`. «Copiar todo» funciona también con selección. |
| Actualizar · Cacharrito (botón de la barra de pestañas) | La píldora de actualización vive dentro del `row()` horizontal de la barra superior (`toolbar`), antes de `rune_settings::window_controls` (nunca en el `col()` raíz, para no pisar `integrated_titlebar` ni empujar el chrome), con la geometría y el flujo de Cacharrito: visible solo con una versión firmada verificada y preparada (`rune_updater::ready()`), etiqueta localizada corta más «↓» y la versión únicamente en la etiqueta de ayuda («Actualizar · x.y.z»); al pulsarla se instala y reinicia con `rune_updater::restart()` + salida. Si alguna vez ese contenedor se envuelve en `rune::memo(...)`, debe incluir `rune_updater::ready()` y el estado habilitado/idle en la clave del memo. Sustituye a la píldora anterior del pie (macro `pill!` del vendor), sin duplicarla. En `vendor/rune-updater`, la comprobación automática arranca tras `3 s`, aplica backoff corto ante fallos (`[5 min, 15 min, 60 min]`) y se reinicia a `6 h` con `failures = 0` tras un éxito; activar `Action::Automatic(true)` con `ready().is_none()` encola `Action::Check` de inmediato. **Retirada 2026-12-19:** el usuario vio el engranaje ⚙ y su popover mínimo de ajustes y lo descartó por inútil; se retiraron el botón, el popover y sus controles (idioma OCR y buscar/comprobar actualizaciones) y el código muerto asociado. Quedan por defecto, sin UI: OCR siempre español+inglés (`spa+eng`, único conjunto del motor y de la clave de caché) y actualización con el comportamiento automático del vendor (`rune_updater` busca automáticamente salvo su marca `manual` persistida en su propio estado; Marco ya no expone interruptor alguno). El 2026-12-20 el usuario pidió reponer el engranaje como ventana de ajustes separada (tema e idioma en desplegables, como en Capturador) para despejar la barra y sin modal dentro de la ventana principal. La persistencia mínima de Marco se conserva solo para idioma y tema (la ventana de ajustes): `settings.toml` plano (`clave = "valor"`) en `$XDG_CONFIG_HOME/marco` (Windows `%APPDATA%\marco`), con precedencia fichero > entorno (`MARCO_LANG`/locale, `MARCO_THEME`) > sistema; una clave heredada `ocr_langs` se ignora al cargar y desaparece en el siguiente guardado, sin borrar el fichero del usuario. La comprobación real de red y la píldora visible solo ocurren en instalaciones gestionadas por un distribuidor; en código fuente quedan verificados por tests del Runtime (panel de ajustes desde el engranaje, puerta de visibilidad de la píldora y etiquetas). |
