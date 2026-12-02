#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick root}")
out=$(realpath -m "${2:?new calibration directory}")
mkdir "$out"
cd "$root/grade"
store=$(dirname "$root")
prior="$store/20261123-codex-homepara"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
(cd "$prior/results" && sha256sum --strict --quiet -c raw.sha256)
(cd "$prior/grade" && sha256sum --strict --quiet -c FIT.sha256)
jq -ce 'map(select(.assertion|IN("canonical","now","bare")))' "$prior/grade/packet.json" > "$out/packet.json"
jq -ce --slurpfile p "$out/packet.json" '($p[0]|INDEX(.id)) as $i|map(select($i[.id]!=null))' "$prior/results/relation.json" > "$out/raw.json"
score() {
  jq -ce --arg arm native --slurpfile pieces "$pieces" --slurpfile raw "$1" -f score.jq "$2"
}
score "$out/raw.json" "$out/packet.json" > "$out/joined.json"
jq -e 'length==120 and (map(select(.attempts[-1].physical_exact))|length)==72 and
  (map(select(.attempts[-1].literal_exact))|length)==72 and
  (map(select(.attempts[-1].handoff.status=="not_current_home_copy" and
      .attempts[-1].source_first_wrong.index<.attempts[-1].literal_first_wrong.index))|length)==48' "$out/joined.json"
id=$(jq -er 'first(.[]|select(.attempts[-1].physical_exact)).id' "$out/joined.json")
jq -c --arg id "$id" 'map(select(.id==$id))' "$out/packet.json" > "$out/one.json"
jq -c --arg id "$id" 'map(select(.id==$id))' "$out/raw.json" > "$out/one-raw.json"
jq '.[0].baseline.passes[0].steps[1].incoming_cursor=99999 | .[0].baseline.steps[1].incoming_cursor=99999' "$out/one-raw.json" > "$out/invalid-cursor.json"
jq '.[0].baseline.passes[0].terminal="cap"' "$out/one-raw.json" > "$out/invalid-terminal.json"
for defect in cursor terminal; do
  if score "$out/invalid-$defect.json" "$out/one.json" >/dev/null 2>"$out/$defect.stderr"; then exit 1; fi
  rg -o 'invalid token, physical read address or carried cursor|invalid emitted EOS, cap, exhaustion or retry mode' "$out/$defect.stderr"
done
# Address-only error from two original prompt positions with the same token.
jq '.[0].copy_sources[3]=.[0].home.value_start' "$out/one.json" > "$out/equal-token-address.json"
score "$out/one-raw.json" "$out/equal-token-address.json" | jq -e '.[0].attempts[0]|
  .literal_exact and (.physical_exact|not) and .source_first_wrong.index==3 and
  .source_first_wrong.expected_token==.source_first_wrong.actual_token and .literal_first_wrong==null'
finite="$root/writer/finite"
(cd "$finite" && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
jq -ce --slurpfile rows "$finite/cases.json" '($rows[0]|INDEX(.id)) as $i|map(select($i[.id]!=null))' \
  "$prior/grade/packet.json" > "$out/finite-packet.json"
for pair in native:auth verified:seed rival:rival; do
  arm=${pair%:*}
  file=${pair#*:}
  jq -ce --arg arm "$arm" --slurpfile pieces "$pieces" --slurpfile raw "$finite/$file.json" -f score.jq "$out/finite-packet.json" > "$out/$arm.json"
done
jq -en --slurpfile n "$out/native.json" --slurpfile v "$out/verified.json" --slurpfile r "$out/rival.json" '
   all([$n[0],$v[0],$r[0]][];length==6) and
   ([$n[0][]|select(.foil!=null and (.attempts[-1].physical_exact|not))]|length)==4 and
   ([$v[0][]|select(.foil!=null and .attempts[-1].physical_exact and .attempts[-1].handoff.seed.status=="latched")]|length)==4 and
   ([$r[0][]|select(.foil!=null and (.attempts[-1].physical_exact|not) and
     .attempts[-1].handoff.seed.status=="wrong_address" and .attempts[-1].handoff.seed.proposed_source==.foil.value_start)]|length)==4 and
   all([$r[0],$v[0]][];any(.[];.assertion=="my_home" and .attempts[-1].handoff.seed.status=="source_unverified"))'
