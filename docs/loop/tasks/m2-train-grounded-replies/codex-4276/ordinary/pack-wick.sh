#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths.sh"
packer=$(realpath "${1:?Rust packer executable}")
fit=$(realpath "${2:?verified training-only GPU return}")
out=$(realpath -m "${3:?new model directory}")
on_wick
case "$fit" in "$root"/*) ;; *) exit 2 ;; esac
case "$out" in "$root"/ordinary-models-*) ;; *) exit 2 ;; esac
verify_chain
(cd "$fit" && sha256sum --strict --quiet -c receipt.sha256)
mkdir "$out"
sha256sum "$0" "$here/paths.sh" "$here/pack/src/main.rs" "$packer" "$fit/receipt.sha256" "$projection" > "$out/inputs.sha256"
for arm in capped uncapped; do
    "$packer" "$prior_models" "$fit" "$arm" "$projection" "$out/$arm"
    (cd "$out/$arm" && sha256sum fold-*/{ordered-all.d11,ordered-all.reader,config.json,manifest.json} > models.sha256)
done
jq -se 'length==18 and all(.[];.bytes==120792394 and .writer_rows_verified==376 and .lossless_roundtrip==true)' \
    "$out"/{capped,uncapped}/fold-*/manifest.json >/dev/null
printf '%s\n' capped uncapped > "$out/arms.txt"
identical=1
for fold in {0..8}; do
    if ! cmp -s "$out/capped/fold-$fold/ordered-all.reader" "$out/uncapped/fold-$fold/ordered-all.reader"; then
        identical=0
    fi
done
if [[ $identical == 1 ]]; then
    printf '%s\n' capped > "$out/arms.txt"
fi
(cd "$out" && sha256sum arms.txt inputs.sha256 {capped,uncapped}/models.sha256 > packaged.sha256)
