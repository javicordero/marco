#!/bin/bash
set -euo pipefail
: "${HOST_RUNTIME:?Use scripts/virtual.sh with this script}"
dir=target/native
mkdir -p "$dir"
export MARCO_TRACE=1 MARCO_LANG=${MARCO_LANG:-es} MARCO_THEME=${MARCO_THEME:-dark}
wtype -s 850 -k 1 -s 800 -k 0 -s 60 -k Right -s 900 -k Left -s 800 -k F11 -s 800 -k Escape -s 300 -k Tab -s 950 -M ctrl -k w -m ctrl -s 150 &
keyboard=$!
"${BIN:-target/release/marco}" "$1" 2>"$dir/log" &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
shot(){
    sleep "$2"
    swaymsg -t get_tree -r > "$dir/$1.json"
    region=$(python - "$dir/$1.json" "$pid" <<'PY'
import json,sys
def find(n):
    if n.get("pid")==int(sys.argv[2]):
        r=n["rect"]
        print("{x},{y} {width}x{height}".format(**r))
        exit()
    for c in n["nodes"]+n["floating_nodes"]:
        find(c)
find(json.load(open(sys.argv[1])))
raise SystemExit("window missing")
PY
)
    grim -g "$region" "$dir/$1.png"
}
shot fit .55
shot actual .72
shot next .8
shot back .8
shot full .7
sleep .46
swaymsg 'resize set 360 320' >/dev/null
shot small .55
wait "$pid"
wait "$keyboard"
trap - EXIT
cmp "$dir/fit.png" "$dir/back.png"
! cmp -s "$dir/fit.png" "$dir/actual.png" || exit 1
grep -q '"fullscreen_mode": 1' "$dir/full.json"
