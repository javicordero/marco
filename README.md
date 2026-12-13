# Marco

Visor de imágenes local para Linux. El nombre es provisional.

Objetivo: abrir y ver imágenes del equipo —en particular las capturas que genera
Capturador— en una ventana rápida, con zoom, desplazamiento y navegación por la
carpeta.

## Estado

Fase 1 completada (2026-12-13): repositorio y binario mínimo compilable. El
encargo, los criterios de aceptación y la investigación están en
[docs/inicio.md](docs/inicio.md). La revisión de Rune, las dependencias, la
arquitectura, la interfaz y la paleta se deciden en la fase 2.

Todavía no hay funcionalidad de visor: `cargo run` solo imprime el mensaje de
preparación.

## Desarrollo

```sh
cargo check
cargo fmt --check
cargo run
```

## Licencia

Pendiente de decidir en la fase 2.
