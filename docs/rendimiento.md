# Rendimiento de Marco · Linux

## Método

Pavilion 15 (`pavilion-15-v1`), i7-1255U, Iris Xe, 16 GiB, SSD Kioxia
512 GB. Modelo, CPU, GPU, capacidad y disco comprobados; las tablas DMI de
los módulos requieren permisos adicionales. Arch Linux 7.3.8-arch1-1,
alimentación de red, governor `powersave`, compilación release, Rust 1.100.1.
La sesión Plasma estaba bloqueada con el panel apagado. Se creó una salida
Wayland virtual privada con Sway 1.12 / wlroots 0.20 y GLES2, 1920 × 1080 a
60 Hz, escala 1,25. Es una ventana Wayland nativa, no XWayland ni el runtime
de pruebas. Las presentaciones son del compositor virtual, **no** tiempos
físicos del panel. El backend sin monitor puede avisar de que no obtiene un
FD de DRM; se exigieron confirmaciones de presentación y se revisaron las
capturas fuera de las mediciones.

Ventana inicial 960 × 640 puntos, oscuro, español, perfil XDG temporal por
ejecución y cachés del sistema calientes. Sin compilación ni sincronización
durante la serie. Escritorio y servicios de sesión ya existentes en segundo
plano. `MARCO_TRACE=1`, `RUNE_CPU_FIRST=off`: se fuerza GPU desde el arranque
para que el primer frame sea observable. No comparar con el arranque normal
CPU-first de Rune, cuyo primer dibujo por CPU no produjo ese acuse de Wayland.

- `first_us`: entrada en `main` hasta el primer `on_frame_presented` con
  `presented_at`, excluye lanzador y carga dinámica previa a `main`.
- `ready_us`: desde el mismo origen hasta que la UI recibe los píxeles
  orientados. Incluye la espera del bucle de eventos; no es tiempo puro de códec.
- `image_us`: hasta `Tx::after_presented` del primer frame que incluye la
  imagen. Puede coincidir con `first_us` si la imagen se cargó al arrancar.
  `on_frame_drawn` no sustituye al acuse de presentación.
- Una instancia por scope nuevo de `systemd-run --user --scope` con
  `MemoryAccounting=yes`. A los 90 s del lanzamiento del scope se leen una
  vez `cpu.stat/usage_usec` (CPU acumulada, incluido arranque), `memory.peak`
  (pico del grupo, incluida caché/kernel), `VmRSS` y `VmHWM` (proceso, no
  memoria privada). Después se detiene exclusivamente ese scope. El compositor
  y el arnés están fuera. No se midieron energía ni VRAM.

## Reproducción

Desde la raíz, con FFmpeg, Python 3, systemd de usuario y Sway disponibles.
`virtual.sh` aísla el socket y el asiento, deja D-Bus disponible para el
scope y desactiva XWayland. Para usar la sesión física Wayland se puede omitir
`bash scripts/virtual.sh`; comprobar la salida y registrar los nuevos datos por
separado. No usar con la sesión bloqueada ni sustituir un acuse ausente por cero.

```sh
cargo build --release --locked
bash scripts/fixtures.sh
bash scripts/virtual.sh python scripts/measure.py target/fixtures/8000x6000.jpg >target/idle.jsonl
```

Seis procesos, primero de calentamiento. Las muestras crudas lo incluyen;
se descarta al calcular mínimo, mediana y máximo. Para el A/B, compilar primero
`ffedafc` en un checkout separado, copiar su ejecutable a `target/base` y
conservar el binario optimizado en `target/release/marco`:

```sh
bash scripts/virtual.sh python scripts/measure.py --seconds 1 --runs 6 \
  --baseline target/base target/fixtures/{3840x2160.png,8000x6000.png,8000x6000.jpg,3840x2160.jpg} \
  >target/ab.jsonl
```

## Apertura y pico de proceso

El A/B alterna A→B y B→A con los mismos archivos sintéticos `testsrc` RGBA
y `testsrc2` JPEG, sin capturar el escritorio durante la prueba. Ventana de
medida de **1 s**, no reposo. El cambio principal es consumir `DynamicImage`
con `into_rgba8` en lugar de pedir otra copia con `to_rgba8`. La ruta RGBA8
transfiere el vector a `Pixels`; en JPEG se sigue convirtiendo RGB. No se
atribuye a este cambio una mejora de JPEG. Muestras: [ab.jsonl](medidas/ab.jsonl).

| Archivo | Presentación A → B, ms | Pico RSS A → B, MiB |
|---|---:|---:|
| PNG 3840 × 2160 | 80,1 → 90,5 | 108,8 → 78,3 |
| PNG 8000 × 6000 | 302,1 → 249,7 | 412,3 → 230,4 |
| JPEG 3840 × 2160 | 84,5 → 84,0 | 92,5 → 90,5 |
| JPEG 8000 × 6000 | 213,4 → 212,9 | 366,7 → 366,1 |

En el PNG grande la presentación pasó de 292,6–316,5 a 242,5–280,0 ms y
el pico de proceso de 411,9–412,4 a 230,2–230,5 MiB. En el PNG 4K el pico
también bajó pero la mediana de presentación empeoró (74,2–85,1 frente a
76,9–92,0 ms). Se conserva la mejora de memoria. El pico del grupo al subir
la imagen grande sigue en torno a 617 MiB; no se debe confundir con `VmHWM`.
La solución sigue subiendo la textura entera. La UI puede responder durante
la lectura; no se garantiza un presupuesto de 16,7 ms durante la subida.

## Reposo, CPU y arranque

La carga es abrir el JPEG de 8000 × 6000 desde CLI y dejar visible la imagen
ajustada hasta los 90 s. [Muestras en orden](medidas/idle.jsonl).

| Métrica | Mínimo | Mediana | Máximo |
|---|---:|---:|---:|
| Primer fotograma presentado (ms) | 66.67 | 69.61 | 72.93 |
| JPEG 48 MP presentado (ms) | 205.77 | 207.03 | 218.12 |
| CPU acumulada a los 90 s (ms) | 265.17 | 271.90 | 274.83 |
| Memoria residente a los 90 s (MiB) | 230.57 | 230.72 | 231.11 |
| Pico residente del proceso (MiB) | 366.02 | 366.30 | 366.59 |
| Pico del grupo de control (MiB) | 616.98 | 617.27 | 617.46 |

Serie de 90 s: ejecutable `de22f4b`. El A/B se tomó durante el desarrollo
entre `ffedafc` y `de22f4b`, antes de añadir la comprobación de fin de JPEG
y el ajuste de mensajes. Para repetir el mismo cambio aislado, comparar
`ffedafc` con ese mismo código cambiando solo `image.to_rgba8()` por
`image.into_rgba8()`. La serie de 90 s no utiliza ese binario intermedio.

## Optimización posterior · JPEG directo a RGBA

Comparación con `c7e9943` (`target/pre-jpeg`). Se utiliza el mismo
`zune-jpeg` 0.5.15 ya incluido por `image`, solicitando RGBA al decodificar
YCbCr y escala de grises. Se evita crear el fotograma RGB intermedio
(144 MB decimales para 48 MP). Se mantiene EXIF y se delegan los demás
espacios de color a `image`. Pruebas de igualdad de píxeles en tamaños impares,
gris y color, y captura Wayland idéntica en la prueba de 48 MP.

Mismo método A/B de 1 s descrito arriba, seis procesos por combinación,
alternando orden y descartando el primer par. [Datos](medidas/jpeg.jsonl).

```sh
bash scripts/virtual.sh python scripts/measure.py --seconds 1 --runs 6 \
  --baseline target/pre-jpeg target/fixtures/{3840x2160.jpg,8000x6000.jpg}
```

| JPEG | Presentación (ms) | Pico RSS (MiB) | CPU en 1 s (ms) |
|---|---:|---:|---:|
| 3840 × 2160 | 80,0 → 76,9 | 91,6 → 78,8 | 90,8 → 79,4 |
| 8000 × 6000 | 208,3 → 134,0 | 367,0 → 231,4 | 268,0 → 191,4 |

Para 48 MP, rangos de presentación 202,4–220,8 y 127,7–141,2 ms.
En 4K se solapan (72,0–85,7 y 74,9–88,2 ms); no se atribuye una mejora
clara de latencia a esa resolución. La reducción corresponde al pico del
proceso, no a la memoria en reposo ni al pico del grupo de control.
La serie histórica de 90 s corresponde a la versión previa.

## PNG RGB8 por filas · comparación con 9610521

La conversión directa de cada fila al búfer RGBA evita conservar otra imagen
RGB completa. Se aplica a PNG RGB8 no entrelazados sin transparencia, EXIF ni
animación. Misma configuración Wayland, seis aperturas por combinación en
orden alterno, descartado el primer par. Medianas de [las muestras](medidas/rgb.jsonl).

| PNG | Presentación (ms) | Pico RSS (MiB) | CPU en 1 s (ms) |
|---|---:|---:|---:|
| RGB 3840 × 2160 | 82,7 → 81,1 | 98,1 → 78,1 | 115,3 → 111,8 |
| RGB 8000 × 6000 | 301,5 → 256,4 | 364,0 → 230,7 | 359,7 → 315,2 |
| RGBA 8000 × 6000 (control) | 244,0 → 247,6 | 228,6 → 230,5 | 297,8 → 303,8 |

En RGB de 48 MP la presentación pasó de 294,7–309,5 a 251,8–264,3 ms.
En 4K y en el control RGBA los rangos se solapan. Para reproducir, guardar
el binario de 9610521 en `target/pre-formats` y compilar la versión actual.

```sh
mkdir -p target/rgb
for size in 3840x2160 8000x6000; do
    ffmpeg -loglevel error -y -f lavfi -i "testsrc=size=$size" -frames:v 1 -pix_fmt rgb24 "target/rgb/$size.png"
done
bash scripts/virtual.sh python scripts/measure.py --seconds 1 --runs 6 \
  --baseline target/pre-formats target/rgb/{3840x2160,8000x6000}.png target/fixtures/8000x6000.png
```

## Navegación con flechas · comparación con d9f4a3f

Mismo equipo y Sway virtual del apartado Método. Ventanas release reales,
`RUNE_CPU_FIRST=off`, español y tema oscuro. Aquí se usa el entorno XDG del
usuario y `WAYLAND_DEBUG=client` en ambos ejecutables. El arnés mide con reloj
monótono desde que lee el primer evento de pulsación de `wl_keyboard` hasta
que recibe la línea `image_us` de `after_presented`. Incluye tubería y
planificación del lector; es una aproximación de entrada a confirmación del
compositor, no latencia física ni el valor acumulado de `image_us`.

Guardar el binario de d9f4a3f en `target/pre-cache`. Usar los PNG 4K de
`scripts/fixtures.sh` y del apartado RGB8, `wtype` y un `timeout` externo:

```sh
for mode in '' --large; do
    timeout 50 bash scripts/virtual.sh python scripts/navigation.py $mode \
        target/pre-cache target/release/marco
done
```

Seis procesos por binario y escenario, orden alterno, descartado el primero
de cada uno. Ocho pulsaciones por proceso, separadas por 250 ms. Medianas
del primer avance (5 muestras) y las siete pulsaciones siguientes (35).
[Alternancia](medidas/navigation.jsonl): dos PNG 3840 × 2160, RGB y RGBA.
[Avance lineal](medidas/large.jsonl): 20 000 nombres numéricos con extensión
PNG, nueve imágenes reales en los primeros puestos y el resto entradas vacías;
se avanza sin repetir archivos. La búsqueda compara nombres antes de formar
rutas completas o comprobar extensiones y sigue leyendo el directorio en
cada pulsación para reflejar las altas y bajas.

| Escenario | Primer avance (ms) | Siguientes (ms) | RSS en el último paso (MiB) |
|---|---:|---:|---:|
| Alternancia | 50,70 → 58,92 | 54,48 → 23,15 | 112,16 → 111,25 |
| Lineal | 60,30 → 57,80 | 62,73 → 59,85 | 112,55 → 143,09 |

Al reutilizar la imagen anterior los rangos fueron 48,07–63,91 frente a
17,99–31,78 ms (mediana un 58 % menor). En el primer avance de la
alternancia (48,02–53,31 frente a 48,79–60,01 ms) y en los avances lineales
posteriores (57,19–71,81 frente a 52,72–68,91 ms) se solapan: no se concluye
una aceleración general. El control lineal mide los cambios juntos, no solo
la búsqueda de nombres.

En el recorrido lineal el RSS final subió unos 31 MiB de mediana (rango nuevo
111,66–143,43 MiB). La caché permite conservar **un** fotograma anterior de
hasta 32 MiB RGBA (31,64 MiB a 3840 × 2160); no guarda imágenes de 48 MP.
VmHWM tuvo las mismas medianas que VmRSS al final. No es una medición
de memoria privada, VRAM ni reposo prolongado.
