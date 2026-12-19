#!/usr/bin/env python3
"""Genera los iconos derivados del PNG oficial de Marco.

Fuente única: packaging/icons/marco-36x32.png (36x32 RGBA, copia exacta del
icono publicado en la ficha del proyecto en la guía compartida). El dibujo no
se toca: solo se centra en un lienzo cuadrado transparente y se escala con
vecino más próximo. No requiere Pillow: decodifica y codifica PNG con la
biblioteca estándar (zlib), suficiente para este PNG RGBA de 8 bits sin
entrelazar.

Salidas:
  - packaging/windows/marco.ico                    (16..256)
  - packaging/linux/icons/hicolor/<N>x<N>/apps/io.github.javicordero.marco.png
  - packaging/linux/icons/marco.svg                (misma rejilla, rects)

Uso: python3 packaging/icons/build-icons.py
"""

from __future__ import annotations

import hashlib
import io
import struct
import sys
import zlib
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
SOURCE = REPO / "packaging" / "icons" / "marco-36x32.png"
SOURCE_SHA256 = "784f2a4e312f22fd7b66b4a1204f193a49917fd28f9229dd6b35bc6d0ff6f546"
SOURCE_SIZE = (36, 32)
APP_ID = "io.github.javicordero.marco"

ICO = REPO / "packaging" / "windows" / "marco.ico"
ICO_SIZES = (16, 20, 24, 32, 40, 48, 64, 128, 256)
HICOLOR = REPO / "packaging" / "linux" / "icons" / "hicolor"
HICOLOR_SIZES = (16, 24, 32, 48, 64, 128, 256, 512)
SVG = REPO / "packaging" / "linux" / "icons" / "marco.svg"


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def decode_png(data: bytes) -> tuple[int, int, list[tuple[int, int, int, int]]]:
    """Decodifica un PNG RGBA de 8 bits sin entrelazar (el formato oficial)."""
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        sys.exit(f"{SOURCE}: no es un PNG")
    pos = 8
    idat = bytearray()
    width = height = 0
    while pos < len(data):
        (length,) = struct.unpack_from(">I", data, pos)
        kind = data[pos + 4 : pos + 8]
        chunk = data[pos + 8 : pos + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color, _comp, _filt, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
            if depth != 8 or color != 6 or interlace != 0:
                sys.exit(f"{SOURCE}: formato no soportado (profundidad {depth}, color {color}, entrelazado {interlace})")
        elif kind == b"IDAT":
            idat.extend(chunk)
        elif kind == b"IEND":
            break
        pos += 12 + length
    raw = zlib.decompress(bytes(idat))
    stride = width * 4
    pixels: list[tuple[int, int, int, int]] = []
    prev = bytearray(stride)
    p = 0
    for _y in range(height):
        ftype = raw[p]
        p += 1
        line = bytearray(raw[p : p + stride])
        p += stride
        if ftype == 1:
            for i in range(4, stride):
                line[i] = (line[i] + line[i - 4]) & 0xFF
        elif ftype == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif ftype == 3:
            for i in range(stride):
                left = line[i - 4] if i >= 4 else 0
                line[i] = (line[i] + ((left + prev[i]) // 2)) & 0xFF
        elif ftype == 4:
            for i in range(stride):
                a = line[i - 4] if i >= 4 else 0
                b = prev[i]
                c = prev[i - 4] if i >= 4 else 0
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                pred = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pred) & 0xFF
        elif ftype != 0:
            sys.exit(f"{SOURCE}: filtro PNG no soportado: {ftype}")
        for x in range(width):
            o = x * 4
            pixels.append((line[o], line[o + 1], line[o + 2], line[o + 3]))
        prev = line
    return width, height, pixels


def chunk(tag: bytes, data: bytes) -> bytes:
    body = tag + data
    return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)


def encode_png(width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> bytes:
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    raw = bytearray()
    for y in range(height):
        raw.append(0)
        for x in range(width):
            raw.extend(pixels[y * width + x])
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )


def load_source() -> tuple[int, int, list[tuple[int, int, int, int]]]:
    raw = SOURCE.read_bytes()
    digest = sha256(raw)
    if digest != SOURCE_SHA256:
        sys.exit(f"{SOURCE}: SHA-256 {digest} != {SOURCE_SHA256}; el icono oficial cambió")
    image = decode_png(raw)
    if image[:2] != SOURCE_SIZE:
        sys.exit(f"{SOURCE}: se esperaba {SOURCE_SIZE}, no {image[:2]}")
    return image


def square(src: tuple[int, int, list[tuple[int, int, int, int]]], size: int) -> list[tuple[int, int, int, int]]:
    """Centra el dibujo completo en un lienzo size x size (vecino más próximo)."""
    width, height, pixels = src
    w = size
    h = max(1, round(height * size / width))
    if h > size:
        w = max(1, round(width * size / height))
        h = size
    ox, oy = (size - w) // 2, (size - h) // 2
    canvas = [(0, 0, 0, 0)] * (size * size)
    for y in range(h):
        sy = min(height - 1, y * height // h)
        for x in range(w):
            sx = min(width - 1, x * width // w)
            canvas[(oy + y) * size + ox + x] = pixels[sy * width + sx]
    return canvas


def bmp_entry(size: int, pixels: list[tuple[int, int, int, int]]) -> bytes:
    """Entrada ICO clásica: BITMAPINFOHEADER + píxeles BGRA + máscara AND."""
    rows = []
    for y in range(size - 1, -1, -1):
        row = bytearray()
        for x in range(size):
            r, g, b, a = pixels[y * size + x]
            row += bytes((b, g, r, a))
        rows.append(bytes(row))
    header = struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, size * size * 4, 0, 0, 0, 0)
    mask_row = ((size + 31) // 32) * 4
    return header + b"".join(rows) + bytes(mask_row * size)


def ico_bytes(images: list[tuple[int, list[tuple[int, int, int, int]]]]) -> bytes:
    entries = []
    payloads = []
    offset = 6 + 16 * len(images)
    for size, pixels in images:
        # PNG solo para 256 (compatible con Inno Setup y Explorer); el resto
        # en BMP 32 bpp para que cualquier cargador de iconos lo lea.
        payload = encode_png(size, size, pixels) if size == 256 else bmp_entry(size, pixels)
        dimension = 0 if size >= 256 else size
        entries.append(struct.pack("<BBBBHHII", dimension, dimension, 0, 0, 1, 32, len(payload), offset))
        payloads.append(payload)
        offset += len(payload)
    return struct.pack("<HHH", 0, 1, len(images)) + b"".join(entries) + b"".join(payloads)


def svg_text(src: tuple[int, int, list[tuple[int, int, int, int]]]) -> str:
    """Misma rejilla del PNG: un rect por tramo horizontal de color exacto."""
    width, height, pixels = src
    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" shape-rendering="crispEdges" '
        'role="img" aria-label="Marco">',
        "  <title>Marco</title>",
    ]
    for y in range(height):
        x = 0
        while x < width:
            r, g, b, a = pixels[y * width + x]
            if a == 0:
                x += 1
                continue
            run = 1
            while x + run < width and pixels[y * width + x + run] == (r, g, b, a):
                run += 1
            opacity = "" if a == 255 else f' fill-opacity="{a / 255:.3f}"'
            lines.append(
                f'  <rect x="{x}" y="{y}" width="{run}" height="1" '
                f'fill="#{r:02X}{g:02X}{b:02X}"{opacity}/>'
            )
            x += run
    lines.append("</svg>")
    return "\n".join(lines) + "\n"


def write(path: Path, data: bytes) -> bool:
    if path.exists() and path.read_bytes() == data:
        return False
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
    return True


def main() -> None:
    source = load_source()
    print(f"fuente: {SOURCE.relative_to(REPO)} ({source[0]}x{source[1]})")

    changed = 0
    ico_images = [(size, square(source, size)) for size in ICO_SIZES]
    changed += write(ICO, ico_bytes(ico_images))

    for size in HICOLOR_SIZES:
        path = HICOLOR / f"{size}x{size}" / "apps" / f"{APP_ID}.png"
        changed += write(path, encode_png(size, size, square(source, size)))

    changed += write(SVG, svg_text(source).encode("utf-8"))
    print(f"{changed} archivo(s) actualizados; el resto ya estaban al día")


if __name__ == "__main__":
    main()