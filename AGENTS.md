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
