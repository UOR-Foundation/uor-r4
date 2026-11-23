#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?Wick root}")
out=$(realpath -m "${2:?new calibration directory}")
mkdir "$out"
cd "$root/grade"
store=$(dirname "$root")
prior="$store/20261123-codex-homeseed"
finite="$root/writer/finite"
(cd "$prior/results" && sha256sum --strict --quiet -c raw.sha256)
(cd "$prior/grade" && sha256sum --strict --quiet -c FIT.sha256)
(cd "$finite" && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
# The candidate has never seen this fresh panel. Score sealed old failures and old rescues.
bash score-wick.sh "$root" "$prior/grade/packet.json" "$prior/results/verified.json" "$prior/results/verified.json" native "$out/historical"
jq -ne --slurpfile graded "$out/historical.rows.json" --slurpfile base "$prior/grade/results/native.rows.json" '
  ($base[0]|INDEX(.id)) as $b | $graded[0] |
  length==96 and (map(select(.attempts[-1].physical_exact and $b[.id].attempts[-1].physical_exact==false))|length)==72 and
  (map(select(.retry_gate.reached and .retry and .attempts[-1].physical_exact==false and
    .attempts[-1].source_first_wrong.actual_source==.foil.value_start and
    .attempts[-1].source_first_wrong.index<.attempts[-1].literal_first_wrong.index))|length)==24'
cmp "$finite/predecessor.json" "$finite/native.json"
jq -ce --slurpfile rows "$finite/native.json" '($rows[0]|INDEX(.id)) as $i|map(select($i[.id]!=null))' \
  "$prior/grade/packet.json" > "$out/packet.json"
for arm in native verified rival; do
  bash score-wick.sh "$root" "$out/packet.json" "$finite/predecessor.json" "$finite/$arm.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile n "$out/native.rows.json" --slurpfile v "$out/verified.rows.json" --slurpfile r "$out/rival.rows.json" '
  ($n[0]|map(select(.retry_gate.reached))|length) as $eligible |
  $eligible>0 and ($n[0]|length)>$eligible and
  ([$v[0][]|select(.retry_gate.offer.status=="latched" and
    .retry_gate.returned_address==.home.value_start and
    (.attempts[-1].source_first_wrong.index//999)>.retry_gate.index)]|length)==$eligible and
  ([$r[0][]|select(.retry_gate.offer.status=="wrong_address" and
    .retry_gate.offer.proposed_source==.foil.value_start)]|length)==$eligible'
id=$(jq -er 'first(.[]|select(.retry_gate.reached)).id' "$out/native.rows.json")
for f in packet native verified; do
  src="$finite/$f.json"
  if [[ $f == packet ]]; then src="$out/packet.json"; fi
  jq -c --arg id "$id" 'map(select(.id==$id))' "$src" > "$out/one-$f.json"
done
jq -c '.[0].baseline.passes[0].missed |= not' "$out/one-verified.json" > "$out/changed-first.json"
jq -c '.[0].baseline.passes[1].home_handoff.retry_seed.proposed_source+=1' "$out/one-verified.json" > "$out/changed-offer.json"
for corrupt in first offer; do
  if bash score-wick.sh "$root" "$out/one-packet.json" "$out/one-native.json" "$out/changed-$corrupt.json" verified "$out/bad-$corrupt" 2>"$out/$corrupt.stderr"; then exit 1; fi
  rg -o 'changed first pass, source read or retry decision|unbound retry offer' "$out/$corrupt.stderr"
done
