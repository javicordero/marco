# Datos de OCR embebidos

`spa.traineddata` y `eng.traineddata` proceden de
[tessdata_fast](https://github.com/tesseract-ocr/tessdata_fast)
(licencia Apache-2.0), fijados por SHA-256 en `src/ocr.rs`:

| Archivo | SHA-256 |
|---|---|
| `spa.traineddata` | `6f2e04d02774a18f01bed44b1111f2cd7f3ba7ac9dc4373cd3f898a40ea6b464` |
| `eng.traineddata` | `7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2` |

El motor (Tesseract y Leptonica) no se versiona aquí: lo compila en
estático, desde la fuente fijada, el crate `kreuzberg-tesseract`
(licencia MIT) durante la compilación de Marco. Tesseract es
Apache-2.0 y Leptonica usa su licencia BSD de dos cláusulas.
