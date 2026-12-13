#!/bin/bash
set -euo pipefail
: "${HOST_RUNTIME:?Use scripts/virtual.sh with this script}"
dir=target/recovery
mkdir -p "$dir"
wtype -s 850 -k Right -s 550 -k Right -s 550 -k Right -s 550 -k Right \
    -s 550 -k Left -s 200 -k Left -s 200 -k Left -s 200 -k Left -s 900 -M ctrl -k q -m ctrl -s 100 &
keys=$!
MARCO_TRACE=1 timeout 9 target/release/marco target/fixtures/8000x6000.png 2>"$dir/log" &
pid=$!
sleep .6
for scene in valid denied text truncated end; do
    grim -g '288,112 960x640' "$dir/$scene.png"
    sleep .49
done
wait "$pid"
wait "$keys"
for reason in Permission Unsupported Damaged End; do
    grep -q "error=$reason" "$dir/log"
done
test "$(grep -c '^ready_us=' "$dir/log")" -ge 2
for scene in valid denied text truncated end; do
    ffmpeg -loglevel error -i "$dir/$scene.png" -vf crop=1000:600:100:100 -f md5 -
done | sort -u >"$dir/hashes"
test "$(wc -l <"$dir/hashes")" = 1
