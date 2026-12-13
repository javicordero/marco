#!/bin/bash
set -eu
out=${1:-target/fixtures}
mkdir -p "$out"
for size in 3840x2160 8000x6000; do
    ffmpeg -loglevel error -y -f lavfi -i "testsrc2=size=$size" -frames:v 1 -q:v 3 "$out/$size.jpg"
    ffmpeg -loglevel error -y -f lavfi -i "testsrc=size=$size" -frames:v 1 -pix_fmt rgba "$out/$size.png"
done
head -c 8192 "$out/3840x2160.png" > "$out/truncated.png"
printf 'not a picture' > "$out/text.png"
rm -f "$out/denied.png"
cp "$out/text.png" "$out/denied.png"
chmod 000 "$out/denied.png"
