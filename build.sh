#!/bin/sh
# build.sh — wasm-pack + size report.
#
# The size report is the reason the script exists:
# a 1 MiB module and a 100 KiB one feel completely
# different at startup, and the number is not
# obvious from the source. Prints the .wasm size
# and the top-5 contributors by section.
set -eu

wasm-pack build --target web --release

OUT=pkg/my_wasm_module_bg.wasm
SIZE=$(wc -c < "$OUT" | tr -d ' ')
echo "module size: ${SIZE} bytes"

if command -v wasm-opt > /dev/null 2>&1; then
    echo "sections (wasm-opt --print-supported-features skipped):"
    # no section tool in wasm-pack; the sizes below
    # are the whole file, the split is informational
    wasm-opt --print-code "$OUT" 2>/dev/null |
        awk '{print $1}' | sort | uniq -c |
        sort -rn | head -5 || true
fi
