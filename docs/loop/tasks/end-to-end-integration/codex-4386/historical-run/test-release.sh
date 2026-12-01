#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
sandbox=$(mktemp -d)
mkdir "$sandbox/in" "$sandbox/reviews" "$sandbox/bin"
sha() { sha256sum -- "$1" | cut -d' ' -f1; }
printf '#!/bin/sh\n: > "%s"\n' "$sandbox/binary-touched" > "$sandbox/in/v4-historical-device"
printf '#!/bin/sh\n: > "%s"\nexit 1\n' "$sandbox/smi-touched" > "$sandbox/bin/nvidia-smi"
chmod 700 "$sandbox/in/v4-historical-device" "$sandbox/bin/nvidia-smi"
export PATH="$sandbox/bin:$PATH"
printf 'synthetic fit\n' > "$sandbox/reviews/FIT.md"
printf 'synthetic sheet\n' > "$sandbox/reviews/SHEET.md"
go="$sandbox/reviews/GO.json"
jq -n --arg runner "$(sha "$here/release.sh")" --arg binary "$(sha "$sandbox/in/v4-historical-device")" \
    --arg fit "$(sha "$sandbox/reviews/FIT.md")" --arg sheet "$(sha "$sandbox/reviews/SHEET.md")" \
    '{lab:"codex",unit:4386,decision:"v4-historical-projection",runner_sha256:$runner,binary_sha256:$binary,fit_sha256:$fit,sheet_sha256:$sheet}' > "$go"

check() {
    local expected=$1
    shift
    if "$here/release.sh" "$@" > "$sandbox/stdout" 2> "$sandbox/stderr"; then
        echo 'unexpected admission' >&2
        exit 1
    fi
    [[ ! -s "$sandbox/stdout" ]]
    grep -Fqx "historical release refused: $expected" "$sandbox/stderr"
    [[ ! -e "$sandbox/output" && ! -e "$sandbox/binary-touched" && ! -e "$sandbox/smi-touched" ]]
    printf 'PASS %s\n' "$expected"
}

check 'missing or altered GO' project "$sandbox/in" "$sandbox/reviews/absent.json" "$(sha "$go")" "$sandbox/output"
check 'missing or altered GO' project "$sandbox/in" "$go" "$(sha "$here/release.sh")" "$sandbox/output"
check 'GO binding mismatch' device "$sandbox/in" "$go" "$(sha "$go")" GPU-12345678-1234-1234-1234-123456789abc "$sandbox/output"
check 'invalid GPU UUID' device "$sandbox/in" "$go" "$(sha "$go")" '0' "$sandbox/output"
ln -s "$sandbox/absent" "$sandbox/dangling"
check 'output exists' project "$sandbox/in" "$go" "$(sha "$go")" "$sandbox/dangling"
check 'tokenizer digest' project "$sandbox/in" "$go" "$(sha "$go")" "$sandbox/output"
printf 'changed fit\n' >> "$sandbox/reviews/FIT.md"
check 'GO binding mismatch' project "$sandbox/in" "$go" "$(sha "$go")" "$sandbox/output"
jq --arg gate "$(sha "$here/../run/device-gate.sh")" \
    --arg fit "$(sha "$sandbox/reviews/FIT.md")" \
    '.decision="v4-historical-device" | .fit_sha256=$fit | .gate_sha256=$gate |
      .gpu_uuid="GPU-12345678-1234-1234-1234-123456789abc" | .projection_sha256=$gate' "$go" > "$sandbox/reviews/DEVICE-GO.json"
device_go="$sandbox/reviews/DEVICE-GO.json"
check 'device GO binding mismatch' device "$sandbox/nonexistent-in" "$device_go" "$(sha "$device_go")" GPU-22345678-1234-1234-1234-123456789abc "$sandbox/output"
printf 'Synthetic receipts retained at %s\n' "$sandbox"
