#!/bin/bash
set -euo pipefail
: "${HOST_RUNTIME:?Use scripts/virtual.sh with this script}"
dir=target/race
mkdir -p "$dir"
cp target/fixtures/8000x6000.jpg "$dir/1.jpg"
cp target/fixtures/3840x2160.png "$dir/2.png"
# Register the virtual keyboard before the window maps. The title must never
# become 1.jpg once the second request arrives.
for action in next close; do
    if [[ $action == next ]]; then
        wtype -s 90 -k Right -s 900 -M ctrl -k q -m ctrl -s 100 &
    else
        wtype -s 90 -M ctrl -k w -m ctrl -s 100 &
    fi
    keys=$!
    WAYLAND_DEBUG=client MARCO_TRACE=1 timeout 4 target/release/marco "$dir/1.jpg" 2>"$dir/$action.log"
    wait "$keys"
    ! grep -Fq 'set_title("1.jpg' "$dir/$action.log" || exit 1
done
grep -Fq 'set_title("2.png' "$dir/next.log"
grep -q 'image=Some((3840, 2160))' "$dir/next.log"
! grep -q '^ready_us=' "$dir/close.log" || exit 1
