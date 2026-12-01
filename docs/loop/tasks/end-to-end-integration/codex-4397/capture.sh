#!/usr/bin/env bash
# [codex] Run the pinned 4396 readers on 4397's released split/boundary projections.
set -euo pipefail
umask 077
w=$1
old=$2
r=$3
manifest=$4
pin=$5
cd "$r"
printf '%s  %s\n' "$pin" "$manifest" | sha256sum --strict --check -
sha256sum --strict --check "$manifest"
source "$r/paths"
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_JIT CUDA_FORCE_PTX_JIT
exec 9>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test "$(nvidia-smi --id="$CUDA_VISIBLE_DEVICES" --query-gpu=uuid,compute_cap --format=csv,noheader)" = "$CUDA_VISIBLE_DEVICES, 8.9"
test -z "$(nvidia-smi --id="$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
client="$old/client/bin/v4-frozen-client"
observer="$old/device-target/release/v4-frozen-fact-device"
ck="$prior/fit/true/model.uorbfy04"
tok="$prior/dispatch/inputs/tokenizer.json"
cu="$prior/dispatch/inputs/ordinary.sm89.cubin"
for split in calibration challenge; do
  for cut in requested both full; do
    release="$r/go/$split-$cut.json"
    release_pin=$(sha256sum "$release" | cut -d' ' -f1)
    prefix="$w/panel/$split/$cut/projection.jsonl"
    path="$r/$split/$cut"
    mkdir -p "$path"
    if test "$cut" = full; then
      "$client" ordinary "$release" "$release_pin" "$prefix" "$tok" "$stock" true "$ck" "$old/client/canonical.manifest.json" "$path/ordinary"
    fi
    "$client" physical "$release" "$release_pin" "$prefix" "$tok" true "$ck" "$cu" "$path/physical"
    "$observer" capture "$release" "$release_pin" "$prefix" "$w/panel/value-ids.json" true "$ck" "$cu" "$old/observer.sm89.cubin" "$path/observer.json"
    echo "[codex] captured $split $cut"
  done
done
find calibration challenge -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > capture.sha256
