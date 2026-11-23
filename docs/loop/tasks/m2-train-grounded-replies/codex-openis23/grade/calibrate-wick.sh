#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?Wick root}")
out=$(realpath -m "${2:?new calibration directory}")
mkdir "$out"
cd "$root/grade"
store=$(dirname "$root")
prior="$store/20261123-codex-retryseed"
finite="$root/writer/finite"
(cd "$prior/results" && sha256sum --strict --quiet -c raw.sha256)
(cd "$prior/grade" && sha256sum --strict --quiet -c FIT.sha256)
(cd "$finite" && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
# Score the previous 128 conversations from their original raw output, including the discarded first-pass failures.
jq -c --slurpfile old "$prior/grade/packet.json" -f finite-packet.jq "$prior/results/verified.json" > "$out/historical-packet.json"
bash score-wick.sh "$root" "$out/historical-packet.json" "$prior/results/verified.json" "$prior/results/verified.json" native "$out/historical"
jq -e 'length==128 and
 (map(select(.open_gate.reached and .attempts[0].literal_first_wrong.index==2 and .attempts[0].source_first_wrong.index==3 and
  .attempts[0].original_first_wrong.index==2 and .retry and .attempts[-1].original_exact))|length)==32 and
 (map(select(.attempts[0].original_exact and .attempts[-1].original_exact))|length)==96' "$out/historical.rows.json"
for arm in native verified rival; do
 jq -c --slurpfile old "$prior/grade/packet.json" -f finite-packet.jq "$finite/$arm.json" > "$out/$arm.packet.json"
 cmp "$out/native.packet.json" "$out/$arm.packet.json"
 bash score-wick.sh "$root" "$out/native.packet.json" "$finite/native.json" "$finite/$arm.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile n "$out/native.rows.json" --slurpfile v "$out/verified.rows.json" --slurpfile r "$out/rival.rows.json" '
 ($n[0]|map(select(.open_gate.reached))|length) as $eligible | $eligible>0 and
 ($v[0]|map(select(.open_gate.offer.status=="latched" and .open_gate.actual_source==.open_gate.expected_source))|length)==$eligible and
 ($r[0]|map(select(.open_gate.offer.status=="wrong_address" and .open_gate.offer.offered_source==.open_gate.neutral_rival))|length)==$eligible'
# Reject post-hoc changes to three logically independent observables.
id=$(jq -er 'first(.[]|select(.open_gate.reached)).id' "$out/native.rows.json")
for arm in packet native verified; do
  src="$finite/$arm.json"
  if [[ $arm == packet ]]; then src="$out/native.packet.json"; fi
  jq -c --arg id "$id" 'map(select(.id==$id))' "$src" > "$out/one-$arm.json"
done
jq '.[0].baseline.passes[0].job_open.offered_source+=1' "$out/one-verified.json" > "$out/bad-offer.json"
jq '.[0].baseline.passes[0].steps[1].proposal_raw[0]+=1' "$out/one-verified.json" > "$out/bad-prefix.json"
jq '.[0].baseline.passes[0].unresolved_missed |= not' "$out/one-verified.json" > "$out/bad-policy.json"
for case in offer prefix policy; do
 if bash score-wick.sh "$root" "$out/one-packet.json" "$out/one-native.json" "$out/bad-$case.json" verified "$out/mutated-$case" 2>"$out/$case.stderr"; then exit 1; fi
 rg -o 'unbound offer or changes outside first-pass opportunity|changed prefix or native proposal|changed read, retry policy or discarded attempt|raw input, read interval or returned attempt mismatch' "$out/$case.stderr"
done
# A same-token alternate reference source leaves text intact and must fail the physical score.
exact_id=$(jq -er 'first(.[]|select(.attempts[0].original_exact)).id' "$out/native.rows.json")
jq -c --arg id "$exact_id" 'map(select(.id==$id)|.copy_sources[3]=.foil.value_start)' "$out/native.packet.json" > "$out/address-only.packet.json"
jq -c --arg id "$exact_id" 'map(select(.id==$id))' "$finite/native.json" > "$out/address-only.raw.json"
bash score-wick.sh "$root" "$out/address-only.packet.json" "$out/address-only.raw.json" "$out/address-only.raw.json" native "$out/address-only"
jq -e '.[0].attempts[0]|.literal_exact and (.physical_exact|not) and .source_first_wrong.index==3 and
 .source_first_wrong.actual_token==.source_first_wrong.expected_token and .source_first_wrong.expected_source!=.source_first_wrong.actual_source' "$out/address-only.rows.json"
