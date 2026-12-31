#!/usr/bin/env bash
# Compiles the full path tracer's programs (passes.txt: file, entry, name, options) next to their sources, all or those named.
#   DXC=path/to/dxc DXV=path/to/dxv ./compile_shaders.sh [name ...]
set -euo pipefail
cd "$(dirname "$0")"
export dxc="${DXC:-dxc}" dxv="${DXV:-$(dirname "${DXC:-dxc}")/dxv}"
one() {
    read -r file entry name options <<< "$1"
    # shellcheck disable=SC2086
    "$dxc" -nologo -T cs_6_6 -E "$entry" -HV 2021 -O3 -Ges -WX -Qstrip_reflect -Qstrip_debug $options -Fo "$name.dxil" "$file.hlsl" > "$name.log" 2>&1 \
        && "$dxv" "$name.dxil" 2>&1 | grep -q 'Validation succeeded' || { echo "FAILED $name"; head -12 "$name.log"; exit 1; }
    rm -f "$name.log"
}
export -f one
while read -r line; do
    [[ $# == 0 || " $* " == *" $(cut -d' ' -f3 <<< "$line") "* ]] && printf '%s\0' "$line"
done < passes.txt | xargs -0 -n1 -P"${JOBS:-4}" bash -c 'one "$1"' _
sha256sum ./*.dxil ./*.hlsl ./*.hlsli > SHA256SUMS
