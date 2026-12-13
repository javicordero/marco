#!/bin/bash
set -euo pipefail
: "${HOST_RUNTIME:?Use scripts/virtual.sh with this script}"
input=../capturador/docs/capturas/actual/panel-lote-oscuro.png
for lang in es en; do
    for scene in view detail; do
        if [[ $scene == view ]]; then
            file=$input
            theme=dark
        else
            file=docs/assets/desktop-$lang.png
            theme=light
            wtype -s 650 -k 1 -s 850 &
            keyboard=$!
        fi
        MARCO_LANG=$lang MARCO_THEME=$theme target/release/marco "$file" &
        pid=$!
        trap 'kill "$pid" 2>/dev/null || true' EXIT
        sleep 1
        grim -g '288,112 960x640' "target/$scene-$lang.png"
        kill "$pid"
        wait "$pid" || :
        if [[ $scene == detail ]]; then wait "$keyboard"; fi
        trap - EXIT
        python3 - "$scene-$lang" <<'PY'
import sys,subprocess
name=sys.argv[1]
color="91BBFF" if name.startswith("view") else "164D9D"
subprocess.run(["ffmpeg","-loglevel","error","-y","-i",f"target/{name}.png",
    "-vf",f"pad=iw+12:ih+12:6:6:color=0x{color}",f"docs/assets/{name}.png"],check=True)
PY
    done
done
