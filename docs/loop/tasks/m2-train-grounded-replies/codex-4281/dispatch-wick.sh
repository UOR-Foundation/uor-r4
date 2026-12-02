#!/usr/bin/env bash
# Launch the registered physical fit, pack the signed folds, or export native queries.
set -euo pipefail
test "$(hostname -s)" = wick
here=$(cd "$(dirname "$0")" && pwd)
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
prior=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
lock="$here/../codex-4267/device-wick.sh"
trainer="$r/device-build-v1/scope-margin-device-aot"
source_dir="$r/device-build-v1/source/codex-4281/fit"
packer="$r/build-fixture-v2/target/release/scope-margin-fixture"
models="$prior/fit-physical-v1/models"
codec="$prior/custody-v1/signed/tokenizer.json"
teacher="$prior/custody-v1/teacher.jsonl"
sha() { sha256sum "$1" | cut -d' ' -f1; }
require_sha() { test "$(sha "$1")" = "$2"; }
case ${1:?freeze, fit, pack or export} in
freeze)
    config=${2:?new path for registered config}
    test ! -e "$config"
    # Prevent an unregistered snapshot or different optimizer from being sealed.
    require_sha "$r/train/scope-pairs.bin" 5c839432291d5c23466221d70f0bc758fe05a424f56ff352dfaa4aae88b4f2c2
    require_sha "$trainer" 425d6a0a3ad476927904cbaa15d270e844b6185634fa97da14a190494d6c9849
    require_sha "$r/train/baseline.words" af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934
    require_sha "$r/panel-design-v1/fresh/reference.json" fb67aade91c06bf418b9865d4b89b43cec267aeced67baecf1a3cb5ceb85517e
    require_sha "$models/manifest.jsonl" 6d524590e401fa34c7952cdbcf29874c04126de4fd69037a75f7afa2f75667df
    require_sha "$teacher" 92d9fda9fed2c4ffefd707b84afa471c13426f96f42ae46a6b42fcfa7f46525d
    require_sha "$source_dir/device.cu" "$(sha "$here/fit/device.cu")"
    (cd "$r/device-build-v1" && sha256sum --strict --quiet -c SHA256SUMS)
    (cd "$r/device-finite-v1" && sha256sum --strict --quiet -c SHA256SUMS)
    inputs=("$source_dir/device.cu" "$trainer" "$packer" "$r/train/scope-pairs.bin" "$r/train/baseline.words"
        "$here/PRE-RUN.md" "$here/FIT.md" "$here/DISPATCH.md" "$source_dir/device-wick-run.sh" "$r/train/stage.json"
        "$r/train/annotations.jsonl" "$r/train/folds.sha256" "$r/panel-design-v1/SHA256SUMS" "$models/manifest.jsonl"
        "$prior/build/fit-v1/bound-device-aot" "$prior/clients/v4/uor-chat" "$teacher" "$codec")
    (set -o noclobber; sha256sum "${inputs[@]}" > "$config")
    sha256sum "$config"
    ;;
fit|pack)
    config=$(realpath "${2:?frozen config}")
    digest=${3:?registered SHA-256}
    require_sha "$config" "$digest"
    sha256sum --strict --quiet -c "$config"
    if [[ $1 == fit ]]; then
        bash "$lock" "${4:?unused lease directory}" bash "$source_dir/device-wick-run.sh" fit "$trainer" \
            "$r/train/baseline.words" "$r/train/scope-pairs.bin" "${5:?new physical output}"
    else
        physical=$(realpath "${4:?double physical fit}")
        (cd "$physical" && sha256sum --strict --quiet -c GPU-FIT.sha256)
        "$packer" pack "$models" "$codec" "$teacher" "$r/train" "$physical/primary.words" \
            "$physical/repeat.words" "$config" "$digest" "${5:?new model root}"
    fi
    ;;
export)
    "$packer" replay "$models" "$codec" "${2:?measured model directory}" "${3:?stock-bound reference}" "${4:?unused query export}"
    ;;
*) exit 64 ;;
esac
