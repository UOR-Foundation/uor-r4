#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}")
out=$(realpath -m "${2:?new calibration directory}")
mkdir "$out"
cd "$r/grade"
old="$(dirname "$r")/20261123-codex-posthomesource"
f="$r/writer/finite"
(cd "$old/results" && sha256sum --strict --quiet -c raw.sha256)
(cd "$f" && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
for arm in clean-gated wrong-gated; do
 file=$arm
 if [[ $arm == clean-gated ]]; then file=gated; fi
 bash score-wick.sh "$r" "$old/grade/packet.json" "$old/results/gated.json" "$old/results/$file.json" "$old/results/wrong-native.json" "$old/results/$file.json" "$arm" "$out/old-$arm"
done
jq -ne --slurpfile c "$out/old-clean-gated.rows.json" --slurpfile w "$out/old-wrong-gated.rows.json" '
 ($c[0]|length)==128 and ($c[0]|all(.[];.attempts[-1].original_exact and (.retry|not))) and
 ($w[0]|map(select(.target and .exhaustion and (.retry|not) and (.attempts[-1].original_exact|not)))|length)==32'
jq -ce --slurpfile raw "$f/clean-gated.json" '[.[]|select(.id as $id|any($raw[0][];.id==$id))]' "$old/grade/packet.json" > "$out/finite-packet.json"
for arm in clean-gated clean-extra wrong-gated wrong-extra cap-gated cap-extra; do
 cmp "$f/$arm.json" "$f/$arm-replay.json"
 peer="${arm%%-*}-gated"
 bash score-wick.sh "$r" "$out/finite-packet.json" "$f/clean-gated.json" "$f/$peer.json" "$f/oracle.json" "$f/$arm.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile n "$out/clean-extra.rows.json" --slurpfile w "$out/wrong-extra.rows.json" --slurpfile c "$out/cap-extra.rows.json" '
 all($n[0][];.attempts[0].original_exact and (.retry|not)) and
 ($w[0]|map(select(.target))|length)>0 and ($w[0]|map(select(.target))|all(.[];.retry and .reason=="exhaustion" and .independent_fallback and .attempts[-1].original_exact)) and
 ($c[0]|any(.[];.real_cap)) and ($c[0]|any(.[];.attempts[0].terminal=="eos")) and
 (($c[0]|any(.[];.real_cap and .retry and .reason=="unresolved")) and ($c[0]|all(.[];.retry==.miss and (.exhaustion|not))))'
select_one() {
 local arm=$1 mark=$2
 jq -ce --arg id "$id" 'map(select(.id==$id))' "$f/$arm.json" > "$out/$mark-$arm.json"
}
for cohort in wrong cap; do
 predicate='.target and .retry'
 if [[ $cohort == cap ]]; then predicate='.real_cap'; fi
 id=$(jq -er "first(.[]|select($predicate)).id" "$out/$cohort-extra.rows.json")
 jq -c --arg id "$id" 'map(select(.id==$id))' "$out/finite-packet.json" > "$out/$cohort-packet.json"
 for arm in clean-gated "$cohort-gated" "$cohort-extra" oracle; do select_one "$arm" "$cohort"; done
done
wrong="$out/wrong-wrong-extra.json"
cap="$out/cap-cap-extra.json"
jq '.[0].baseline.passes[0].exhaustion_retry.exhaustion_index+=1' "$wrong" > "$out/bad-index.json"
jq '.[0].baseline.passes[0].exhaustion_retry.reason="unresolved"' "$wrong" > "$out/bad-reason.json"
jq '.[0].baseline.passes[0].miss_events[-1].resolution="unresolved"' "$wrong" > "$out/bad-ledger.json"
jq '.[0].baseline.passes[1].steps[1].proposal_raw[0]+=1 | .[0].baseline.steps[1].proposal_raw[0]+=1' "$wrong" > "$out/bad-fallback.json"
jq '.[0].baseline.empty_read_retry=false' "$wrong" > "$out/bad-selection.json"
jq '.[0].baseline.passes[0].exhaustion_retry.decode_end="exhausted"' "$cap" > "$out/bad-cap.json"
jq '.[0].baseline.passes[0].exhaustion_retry.limit=48' "$cap" > "$out/bad-limit.json"
for c in index reason ledger fallback selection cap limit; do
 cohort=wrong
 if [[ $c == cap || $c == limit ]]; then cohort=cap; fi
 if bash score-wick.sh "$r" "$out/$cohort-packet.json" "$out/$cohort-clean-gated.json" "$out/$cohort-$cohort-gated.json" \
  "$out/$cohort-oracle.json" "$out/bad-$c.json" "$cohort-extra" "$out/case-$c" 2>"$out/$c.stderr"; then exit 1; fi
 printf '%s ' "$c"
 rg -o 'pass trace, ledger, selection or terminal mismatch|exhaustion reason or reference arm mismatch|fallback identity disagrees with independent oracle|raw input, read interval or returned attempt mismatch' "$out/$c.stderr"
done
