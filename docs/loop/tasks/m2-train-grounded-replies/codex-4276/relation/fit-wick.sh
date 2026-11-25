#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "${1:?registered fixed-window paths.sh}"
build=$(realpath "${2:?dedicated relation build}")
tag=${3:?fresh run version}
case "$tag" in v[0-9]*) ;; *) exit 2 ;; esac
on_wick
verify_chain
(cd "$build" && sha256sum --strict --quiet -c SOURCES.sha256)
train="$joint/panel/train-v1"
ordinals="$joint/physical-wick-v1/matched/rows.tsv"
group_path="$root/panel/groups.tsv"
collisions="$root/panel-structure-v1/identical.tsv"
binary="$build/bridge-target/release/quartet-clause-relation"
device="$build/relation-device"
fit="$root/relation-fit-$tag"
projected="$fit/projected"
models="$root/relation-models-$tag"
(cd "$train" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$root/panel" && sha256sum --strict --quiet -c SHA256SUMS)
(cd "$root/panel-structure-v1" && sha256sum --strict --quiet -c SHA256SUMS)
test ! -e "$models"
mkdir "$fit"
date -u +%FT%T.%NZ > "$fit/start.utc"
sha256sum "$0" "$here/PRE.md" "$here/fit-device-wick.sh" "$build/SOURCES.sha256" "$device" "$binary" "$build/target/release/uor-chat" \
    "$stock_model" "$codec" "$train/teacher.jsonl" "$ordinals" "$group_path" "$collisions" \
    "$joint/models-v1/models.sha256" > "$fit/inputs.sha256"
args=("$stock_model" "$codec" "$prior_models" "$train/teacher.jsonl" "$ordinals")
/usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$fit/framing.time" \
    "$binary" project "${args[@]}" "$projected"
"$build/bridge-vec-decode" project "${args[@]}" "$fit/projected-vec-reference"
for arm in matched displaced; do
    cmp -s "$projected/$arm.bin" "$fit/projected-vec-reference/$arm.bin"
done
printf '%s\n' 'Bounded caller-buffer decoder and prior full byte decoder are bit-identical on both framed arms.' > "$fit/byte-decode-parity.txt"
mkdir "$fit"/{matched,displaced}
export CUDA_DISABLE_PTX_JIT=1
bash "$root/authority/device-wick.sh" "$fit/device" bash "$here/fit-device-wick.sh" \
    "$device" "$fit" "$group_path"
/usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$fit/pack-replay.time" \
    "$binary" pack "${args[@]}" "$group_path" "$collisions" "$fit" "$models"
(cd "$models" && find matched displaced -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > models.sha256)
date -u +%FT%T.%NZ > "$fit/complete.utc"
(cd "$fit" && sha256sum inputs.sha256 framing.time pack-replay.time byte-decode-parity.txt projected/*.bin projected-vec-reference/*.bin \
    device/SHA256SUMS {matched,displaced}/* > fit.sha256)
