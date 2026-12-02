#!/usr/bin/env bash
# Pin the actual source, baseline, split and reviewed binaries before the first measured fit.
set -euo pipefail
test "$(hostname -s)" = wick
here=$(cd "$(dirname "$0")" && pwd)
base=/mnt/plexpool/uor-r4-corpus/runs
r="$base/20261125-codex-governing-source-pairs"
prev="$base/20261125-codex-within-prompt-scope-margin"
donor="$base/20261125-codex-bound-instruction-state"
src="$prev/device-build-v1/source/codex-4281/fit"
out="$r/fit-v1"
train="$r/train-v1"
bank="$train/baseline.words"
packet="$train/scope-pairs.bin"
models="$donor/fit-physical-v1/models"
design="$r/held/primary/panel-design-v1"
fitter="$prev/device-build-v1/scope-margin-device-aot"
config="$r/config-v1.sha256"
sha() { sha256sum "$1" | cut -d' ' -f1; }
need() { test "$(sha "$1")" = "$2"; }
sealed() { (cd "$1" && sha256sum --strict --quiet -c "${2:-SHA256SUMS}"); }
check_config() { need "$config" "$1"; sha256sum --strict --quiet -c "$config"; }
case ${1:?freeze, census-before, fit or census-after} in
freeze)
    train_bin=$(realpath "${2:?frozen TRAIN compiler}")
    packer=$(realpath "${3:?reviewed artifact packer}")
    need "$packer" "${4:?reviewed packer SHA-256}"
    test "$(basename "$packer")" = governing-scope-artifact
    test "$(basename "$train_bin")" = governing-source-train
    need "$bank" af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934
    need "$fitter" 425d6a0a3ad476927904cbaa15d270e844b6185634fa97da14a190494d6c9849
    need "$models/manifest.jsonl" 6d524590e401fa34c7952cdbcf29874c04126de4fd69037a75f7afa2f75667df
    need "$design/SHA256SUMS" d064aa206ac7c8d171fb9cb0cb04d7625fc8db11f5e1d4eea012b0261192bf04
    need "$design/fresh/reference.json" f96029e315babc6a65823eafc6dfd13034b0705b04147b183a955d625cb50bfd
    need "$donor/clients/v4/uor-chat" a4f89685e5bb252dba8892a1649c679c8b9d0c05898ea4d29b495cc546be81bc
    need "$donor/custody-v1/signed/parent.d11" 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
    need "$donor/custody-v1/signed/tokenizer.json" a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
    sealed "$train"; sealed "$design"; sealed "$prev/device-build-v1"; sealed "$r/census-finite-v1"
    test -s "$here/FIT.md"
    # Use a unique basename per file because the D11 emitter additionally checks named dependencies.
    files=("$packet" "$bank" "$train/stage.json" "$train/teacher.jsonl" "$train/annotations.jsonl"
        "$train_bin" "$fitter" "$src/device.cu" "$src/device-wick-run.sh" "$src/device-wick.sh"
        "$packer" "$models/manifest.jsonl" "$donor/clients/v4/uor-chat"
        "$donor/build/fit-v1/bound-device-aot" "$donor/custody-v1/signed/"{parent.d11,tokenizer.json}
        "$design/SHA256SUMS" "$design/fresh/reference.json" "$r/census-build-v1/source-census"
        "$here/"{ORDER.md,PRE-RUN.md,FIT.md,dispatch-wick.sh} "$here/device/"{census.cu,run-wick.sh,summary.jq})
    (set -o noclobber; sha256sum "${files[@]}" > "$config")
    sha256sum "$config"
    ;;
census-before)
    check_config "${2:?sealed config sha256}"
    bash "$src/device-wick.sh" "$r/lease-before-v1" bash "$here/device/run-wick.sh" census "$r/before-v1" "$bank" "$packet"
    bash "$here/device/run-wick.sh" gate "$r/before-v1/summary.json"
    ;;
fit)
    check_config "${2:?sealed config sha256}"
    sealed "$r/before-v1"; sha256sum --strict --quiet -c "$r/before-v1/inputs.sha256"
    bash "$here/device/run-wick.sh" gate "$r/before-v1/summary.json"
    need "$r/before-v1/SHA256SUMS" "${3:?reviewed losing baseline census sha256}"
    bash "$src/device-wick.sh" "$r/lease-fit-v1" bash "$src/device-wick-run.sh" fit "$fitter" "$bank" "$packet" "$out"
    ;;
census-after)
    check_config "${2:?sealed config sha256}"
    sealed "$out" GPU-FIT.sha256
    bash "$src/device-wick.sh" "$r/lease-after-v1" bash "$here/device/run-wick.sh" census \
        "$r/after-v1" "$out/primary.words" "$packet"
    bash "$here/device/run-wick.sh" verify "$r/before-v1/summary.json" "$r/after-v1/summary.json" "$out/primary.jsonl"
    ;;
*) exit 64 ;;
esac
