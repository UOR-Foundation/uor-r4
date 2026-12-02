#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")"); r=$(realpath "${1:?root}"); raw=$(realpath "${2:?raw streams}"); out=$(realpath -m "${3:?new output}")
mkdir "$out"; cd "$out"
for arm in native entry eos both decoy; do
  for direction in stop home; do
    file=$arm; [[ $direction != stop ]] || file="$arm-stop"
    jq -ef "$recipe/recount.jq" --slurpfile records "$raw/$file.json" --arg arm "$arm" --arg direction "$direction" "$r/capture/primary/reference.json" > "$arm.$direction.json"
  done
done
jq -s 'add' {native,entry,eos,both,decoy}.{home,stop}.json > rows.json
jq 'group_by([.arm,.direction])|map({arm:.[0].arm,direction:.[0].direction,issued:length,exact:map(select(.exact))|length,
  address_exact:map(select(.address_exact))|length,physical:map(select(.source.physical))|length,
  literal_through_period:map(select(.source.fourth_literal))|length,retries:map(.retries)|add,steps:map(.steps)|add,
  first_errors:(group_by(.first)|map({first:.[0].first,count:length}))})' rows.json > summary.json
jq -e 'length==10 and all(.[];.issued==32)' summary.json >/dev/null
for direction in home stop; do
  suffix=; [[ $direction != stop ]] || suffix=-stop
  jq -Sc '[.rows[]|del(.passes[].fourth_home_transfer_receipt)]' "$raw/native$suffix.json" > "$direction.native.stripped"
  jq -Sc '[.rows[]|del(.passes[].fourth_home_transfer_receipt)]' "$raw/predecessor-$direction.json" > "$direction.predecessor.stripped"
  cmp "$direction.native.stripped" "$direction.predecessor.stripped" > "$direction.predecessor.check"
done
sha256sum rows.json summary.json > recount.sha256
