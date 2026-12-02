#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?candidate Wick run}")
out=$(realpath -m "${2:?new calibration output}")
mkdir "$out"
cd "$root/grade"
old="$(dirname "$root")/20261123-codex-homenext"
f="$root/writer/finite"
(cd "$old/results" && sha256sum --quiet --strict -c raw.sha256)
(cd "$f" && sha256sum --quiet --strict -c inputs.sha256 finite.sha256)
cmp "$f/predecessor.json" "$f/native.json"
bash score-wick.sh "$root" "$old/grade/packet.json" "$old/results/next.json" "$old/results/next.json" native "$out/old"
jq -e 'length==128 and (map(select(.target))|length)==32 and (map(select(.attempts[0].original_exact))|length)==96 and
 (map(select(.attempts[-1].original_exact))|length)==128 and (map(select(.target and .retry))|length)==32' "$out/old.rows.json"
jq -ce --slurpfile raw "$f/native.json" '[.[]|select(.id as $id|any($raw[0][];.id==$id))]' "$old/grade/packet.json" > "$out/finite-packet.json"
for arm in native span wrong; do
 cmp "$f/$arm.json" "$f/$arm-replay.json"
 bash score-wick.sh "$root" "$out/finite-packet.json" "$f/predecessor.json" "$f/$arm.json" "$arm" "$out/$arm"
done
jq -nes --slurpfile n "$out/native.rows.json" --slurpfile s "$out/span.rows.json" --slurpfile w "$out/wrong.rows.json" '
 ($n[0]|map(select(.target))|length) as $k | $k>0 and $k<($n[0]|length) and
 ($s[0]|map(select(.span.status=="latched" and .attempts[0].triplet_from_assistant))|length)==$k and
 ($w[0]|map(select(.span.status=="wrong_address"))|length)==$k'
id=$(jq -er 'first(.[]|select(.target)).id' "$out/native.rows.json")
for arm in native span wrong; do jq -ce --arg id "$id" 'map(select(.id==$id))' "$f/$arm.json" > "$out/one-$arm.json"; done
jq -c --arg id "$id" 'map(select(.id==$id))' "$out/finite-packet.json" > "$out/one-packet.json"
jq '.[0].baseline.passes[0].assistant_span.offered_source=.[0].home_locator.admitted_start-1' "$out/one-span.json" > "$out/bad-address.json"
jq '.[0].baseline.passes[0].assistant_span.released=false' "$out/one-span.json" > "$out/bad-release.json"
jq '.[0].baseline.passes[0] |= (.steps[.assistant_span.index].proposal_raw[0]+=1)' "$out/one-span.json" > "$out/bad-prefix.json"
jq '.[0].baseline.passes[0] |= (.steps[.assistant_span.index+1].lookup_cursor-=1)' "$out/one-span.json" > "$out/bad-cursor.json"
jq '.[0].baseline.passes[0].assistant_span.offered_source=.[0].baseline.passes[0].assistant_span.endpoint_source' "$out/one-wrong.json" > "$out/bad-control.json"
jq '.[0].baseline.empty_read_retry |= not' "$out/one-span.json" > "$out/bad-selection.json"
for c in address release prefix cursor control selection; do
 arm=span
 if [[ $c == control ]]; then arm=wrong; fi
 if bash score-wick.sh "$root" "$out/one-packet.json" "$out/one-native.json" "$out/bad-$c.json" "$arm" "$out/case-$c" 2>"$out/$c.stderr"; then exit 1; fi
 printf '%s ' "$c"
 rg -o 'endpoint authentication, release, isolation or wrong-address rejection failed|shared live read or proposal mismatch|raw input, read interval or returned attempt mismatch|retry policy or fallback mismatch' "$out/$c.stderr"
done
# A coherent counterfactual same-token foil at the first value leaves decoded text exact.
# Its physical failure must be visible at that very step even through a later exact retry.
jq --slurpfile p "$out/one-packet.json" '
 $p[0][0].foil.value_start as $foil | .[0].baseline.passes[0] |=
 (.assistant_span.index+1 as $i | .steps[$i].source=$foil | .steps[$i].raw[21]=$foil |
  .steps[$i+1].incoming_cursor=$foil | .steps[$i+1].lookup_cursor=$foil |
  .steps[$i+1].cursor=$foil | .steps[$i+1].raw[14]=$foil)
' "$out/one-span.json" > "$out/same-token-foil.json"
bash score-wick.sh "$root" "$out/one-packet.json" "$out/one-native.json" "$out/same-token-foil.json" span "$out/same-token-foil"
jq -e '.[0]|.span.index+1 as $i | .attempts[0]|.literal_exact and (.original_exact|not) and
 .first_address.index==$i and .home.next.classification=="foil_start" and (.home.entire_home|not)' "$out/same-token-foil.rows.json"
echo 'equal visible token from rival home value loses physical exactness at entry'
