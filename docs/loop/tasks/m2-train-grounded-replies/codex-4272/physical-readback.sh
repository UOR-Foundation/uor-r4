#!/usr/bin/env bash
# Finish the primary Wick run as soon as its existing exclusive queue permits.
set -euo pipefail
run=$(realpath "${1:?Wick run directory}")
supplement=$(realpath "${2:?sealed independent GPU fit}")
lease=$(realpath "${3:?physical GPU lease wrapper}")
out=$(realpath -m "${4:?new receipt directory}")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$run")" = zfs
mkdir "$out"
date -u +%FT%TZ > "$out/watching.utc"
trap 'code=$?; if [[ $code != 0 ]]; then printf "%s\n" "$code" > "$out/failure-code.txt"; date -u +%FT%TZ > "$out/failed.utc"; fi' EXIT
physical="$run/physical-wick-v1"
pid=$(cat "$run/authority/physical-queue.pid")
[[ $pid =~ ^[0-9]+$ ]]
while [[ ! -s $physical/complete.utc ]]; do
    kill -0 "$pid"
    sleep 15
done
(cd "$supplement" && sha256sum --strict --quiet -c results.sha256)
diff -qr "$supplement/all/matched" "$physical/matched"
diff -qr "$supplement/all/fit" "$physical/fit"
for binary in pair.bin ending.bin order.json; do cmp "$physical/frames/$binary" "$supplement/all/frames/$binary"; done
(cd "$physical" && find matched fit -type f -print0 | sort -z | xargs -0 sha256sum) > "$out/matched-fit.sha256"
fit_sha=$(sha256sum "$out/matched-fit.sha256" | cut -d' ' -f1)
jq -n --rawfile device "$physical/device.csv" --arg sha "$fit_sha" \
   '{device:($device|rtrimstr("\n")),compared:"all selected banks, objective tables, in-fold and out-of-fold ranks, matched projection frames and slots",equal:true,verified_manifest:$sha}' > "$out/physical-fit.json"
while [[ ! -s $run/authority/replay-bundle.txt ]]; do sleep 15; done
read -r bundle < "$run/authority/replay-bundle.txt"
bundle=$(realpath "$bundle")
[[ $bundle == "$run"/replay-input-* ]]
while :; do
    occupants=$(nvidia-smi --query-compute-apps=pid --format=csv,noheader,nounits)
    if [[ -n $occupants ]]; then sleep 10; continue; fi
    launch="$out/launch-$(date -u +%Y%m%dT%H%M%S%N)"
    code=0
    bash "$lease" "$launch" bash "$bundle/run.sh" "$bundle" "$out/writer" 595.99.02 full || code=$?
    if [[ $code == 75 && -e $launch/unavailable.txt ]]; then sleep 2; continue; fi
    [[ $code == 0 ]]
    break
done
jq -se 'select(length==18 and all(.[];.slot_and_distance_bit_exact))|{cohorts:length,turns:(map(.turns)|add),slot_and_distance_bit_exact:true}' \
    "$out"/writer/*-fold-*/slot-parity.json > "$out/writer-summary.json"
date -u +%FT%TZ > "$out/complete.utc"
