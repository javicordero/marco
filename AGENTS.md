# Instrucciones para agentes

Para las tareas comunes consulta `../mypc-engineering/AGENTS.md` · `../mypc-platform/projects/marco/`. La compilación debe funcionar sin este repositorio privado.

Marco (nombre provisional) es un visor de imágenes local para Linux. Abre
capturas de Capturador y otras imágenes del equipo. Este repositorio contiene la
aplicación; la documentación común del proyecto está en la guía compartida.

- El relevo entre sesiones es [docs/inicio.md](docs/inicio.md): encargo,
  criterios de aceptación, referencias y estado real.
- Sigue las instrucciones de la guía compartida para las aplicaciones Rust +
  Rune. Consulta `docs/decisiones.md`, `docs/pruebas.md` y `docs/rendimiento.md`
  antes de cambiar el pin, la carga o los protocolos.
- Mantén los commits de la aplicación separados de los de la guía compartida.

## Flujo Git y PRs (GitHub Flow)

- `main` está protegida: sin pushes directos, sin force-push y sin rama `dev`
  permanente.
- Todo cambio parte de una rama corta o worktree desde `origin/main`
  (`feat/...`, `fix/...`, `perf/...`, `refactor/...`, `docs/...`, `build/...`)
  y entra por Pull Request hacia `main` (Squash and merge o Rebase and merge;
  evita merges de `main` hacia atrás, usa `git rebase origin/main` si hace
  falta).
- Tras mergear la PR (GitHub borra la rama remota), elimina inmediatamente el
  worktree y la rama local (`git worktree remove`, `git branch -d`,
  `git worktree prune`).
- Releases por PR de release a `main` + tag anotado (`vX.Y.Z` o
  `vX.Y.Z-rc.N`). Hotfixes urgentes con rama puntual `release/X.Y` desde el
  tag afectado solo cuando `main` ya lleve cambios no publicables, con
  cherry-pick de vuelta a `main` y borrado posterior.

## Actualizador (`rune-updater`)

- La píldora de actualización (`rune_updater::pill!` o su equivalente local
  `update_pill` en `src/ui.rs`) debe montarse dentro de un contenedor
  horizontal (`row()`) de la barra superior / titlebar / tab-strip, antes de
  `rune_settings::window_controls`, nunca en el `col()` raíz donde pueda pisar
  `integrated_titlebar` o empujar el chrome.
- Si ese contenedor se envuelve en `rune::memo(...)`, la clave del memo debe
  incluir `rune_updater::ready()` y cualquier condición de habilitado/idle para
  que la píldora aparezca automáticamente al terminar la descarga.
- En `vendor/rune-updater`: la comprobación automática usa un retardo inicial
  corto (`3 s`), backoff corto ante fallos (`[5 min, 15 min, 60 min]`,
  reseteado a `6 h` y `failures = 0` tras un éxito) y encola `Action::Check` de
  inmediato al activar `Action::Automatic(true)` si `ready().is_none()`.
