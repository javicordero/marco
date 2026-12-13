#!/bin/bash
set -eu
xml=("${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/wayland-protocols-wlr-0.3.12/wlr-protocols/unstable/wlr-virtual-pointer-unstable-v1.xml)
wayland-scanner client-header "${xml[0]}" target/pointer.h
wayland-scanner private-code "${xml[0]}" target/pointer.c
cc -Itarget scripts/drag-source.c target/pointer.c -o target/drag-source \
    $(pkg-config --cflags --libs gtk+-3.0 wayland-client)
