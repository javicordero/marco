# Instrucciones para agentes

Marco (nombre provisional) es un visor de imágenes local para Linux. Abre
capturas de Capturador y otras imágenes del equipo. Este repositorio contiene la
aplicación; la documentación común del proyecto está en la guía compartida.

- Antes de editar, comprueba `git status --short --branch`. Si hay remoto y el
  árbol está limpio, sincroniza con `git pull --ff-only`. Respeta los cambios de
  otros agentes.
- El relevo entre sesiones es [docs/inicio.md](docs/inicio.md): encargo,
  criterios de aceptación, referencias y estado real.
- Sigue las instrucciones de la guía compartida para las aplicaciones Rust +
  Rune. Consulta `docs/decisiones.md`, `docs/pruebas.md` y `docs/rendimiento.md`
  antes de cambiar el pin, la carga o los protocolos.
- Mantén los commits de la aplicación separados de los de la guía compartida.
  Actualiza solo la ficha de Marco en `../rune-desktop-guidelines/paletas/`
  cuando exista y cambie la identidad visual o el repositorio.

## Uso desde otro proyecto

> Consulta `../rune-desktop-guidelines/README.md` y
> `../rune-desktop-guidelines/AGENTS.md`. Si desarrollas una aplicación Rust +
> Rune, sigue `../rune-desktop-guidelines/PROMPT.md`. Si cambias el nombre, el
> repositorio, su visibilidad o la identidad visual, actualiza solo la ficha de
> tu aplicación en `../rune-desktop-guidelines/paletas/`. Para publicar desde la
> web o importar desde una aplicación, sigue
> `../rune-desktop-guidelines/iconos/README.md`.

## Integración de escritorio en Linux

Antes de crear o cambiar una integración Linux, consulta el catálogo y los candidatos de `../rune-desktop-guidelines/arquitectura-linux.md` y revisa `../desktop-platform/README.md` ([repositorio público](https://github.com/javicordero/desktop-platform)). Reutiliza el contrato existente o la API de Rune antes de duplicar código. Registra necesidades comunes en la guía; extrae solo con dos consumidores del mismo contrato. No exijas acceso privado para compilar.
