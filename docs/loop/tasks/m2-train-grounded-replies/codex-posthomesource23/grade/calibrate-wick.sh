#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?candidate root}")
out=$(realpath -m "${2:?new calibration directory}")
mkdir "$out"
cd "$root/grade"
old="$(dirname "$root")/20261123-codex-periodretry"
f="$root/writer/finite"
(cd "$old/results" && sha256sum --quiet --strict -c raw.sha256)
(cd "$f" && sha256sum --quiet --strict -c inputs.sha256 finite.sha256)
for arm in native gated; do
 bash score-wick.sh "$root" "$old/grade/packet.json" "$old/results/native.json" "$old/results/native.json" "$old/results/$arm.json" "$arm" "$out/old-$arm"
done
jq -ne --slurpfile n "$out/old-native.rows.json" --slurpfile g "$out/old-gated.rows.json" '
 all([$n[0],$g[0]][]; length==128 and all(.[];.attempts[0].original_exact and .attempts[-1].original_exact) and
  (map(select(.target))|length)==32 and (map(select(.target and .clean_next_kind=="eos"))|length)==8) and
 ($n[0]|map(select(.retry))|length)==32 and ($g[0]|map(select(.retry))|length)==0'
jq -ce --slurpfile raw "$f/native.json" '[.[]|select(.id as $id|any($raw[0][];.id==$id))]' "$old/grade/packet.json" > "$out/finite-packet.json"
for arm in native gated wrong-native wrong-gated; do
 file="$arm"; peer=native
 if [[ $arm == wrong-* ]]; then file="suffix-$arm"; peer=suffix-wrong-native; fi
 cmp "$f/$file.json" "$f/$file-replay.json"
 bash score-wick.sh "$root" "$out/finite-packet.json" "$f/native.json" "$f/$peer.json" "$f/$file.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile n "$out/native.rows.json" --slurpfile g "$out/gated.rows.json" --slurpfile w "$out/wrong-native.rows.json" --slurpfile x "$out/wrong-gated.rows.json" '
  ($n[0]|map(select(.target))|length) as $k | $k>0 and $k<($n[0]|length) and
  all([$w[0],$x[0]][]; (map(select(.target)|.clean_next.emitted)|unique)==[1,617,2997] and
   (map(select(.fault.status=="applied" and (.attempts[0].literal_exact|not)))|length)==$k) and
  all([$n[0],$g[0]][];all(.[];.first_source_divergence==null))'
id=$(jq -er 'first(.[]|select(.target and .clean_next_kind=="eos")).id' "$out/wrong-gated.rows.json")
for arm in native suffix-wrong-native suffix-wrong-gated; do jq -ce --arg id "$id" 'map(select(.id==$id))' "$f/$arm.json" > "$out/one-$arm.json"; done
jq -c --arg id "$id" 'map(select(.id==$id))' "$out/finite-packet.json" > "$out/one-packet.json"
base="$out/one-suffix-wrong-gated.json"
jq '.[0].baseline.passes[0].suffix_read.offered_source+=1' "$base" > "$out/bad-address.json"
jq '.[0].baseline.passes[0].suffix_read.selected_token=315' "$base" > "$out/bad-selected.json"
jq '.[0].baseline.passes[0].suffix_read.incoming_cursor-=1' "$base" > "$out/bad-cursor.json"
jq '.[0].baseline.passes[0].suffix_read.native_token=355' "$base" > "$out/bad-native.json"
jq '.[0].baseline.passes[0].steps[1].proposal_raw[0]+=1 |
 if .[0].baseline.empty_read_retry then . else .[0].baseline.steps[1].proposal_raw[0]+=1 end' "$base" > "$out/bad-prefix.json"
jq '.[0].baseline.passes[0].job_evidence.resolved_ordinals+=[999]' "$base" > "$out/bad-ordinal.json"
jq '.[0].baseline.empty_read_retry|=not' "$base" > "$out/bad-selection.json"
for c in address selected cursor native prefix ordinal selection; do
 if bash score-wick.sh "$root" "$out/one-packet.json" "$out/one-native.json" "$out/one-suffix-wrong-native.json" "$out/bad-$c.json" wrong-gated "$out/case-$c" 2>"$out/$c.stderr"; then exit 1; fi
 printf '%s ' "$c"
 rg -o 'changed generation across policies, retry predicate or fallback|changed prefix, original home period or negative-scope row|raw input, read interval or returned attempt mismatch|period gate or retained event disposition disagreement|fault receipt, clean decision, live emission or propagated cursor disagreement' "$out/$c.stderr"
done
# Corrupt the same witness in both policy arms to exercise source authentication independently of parity.
for c in address selected cursor native; do
 jq --slurpfile bad "$out/bad-$c.json" '.[0].baseline.passes[0].suffix_read=$bad[0][0].baseline.passes[0].suffix_read' "$out/one-suffix-wrong-native.json" > "$out/peer-$c.json"
 if bash score-wick.sh "$root" "$out/one-packet.json" "$out/one-native.json" "$out/peer-$c.json" "$out/bad-$c.json" wrong-gated "$out/both-$c" 2>"$out/both-$c.stderr"; then exit 1; fi
 printf 'both-%s ' "$c"
 rg -o 'fault receipt, clean decision, live emission or propagated cursor disagreement' "$out/both-$c.stderr"
done
cmp "$f/predecessor-suffix-unverified.json" "$f/suffix-unverified.json"
cmp "$f/suffix-unverified-replay.json" "$f/suffix-unverified.json"
jq -e 'any(.[];.baseline.passes[0].assistant_span.status=="wrong_address") and all(.[];.baseline.passes|all(.[];.suffix_read==null))' "$f/suffix-unverified.json"
echo 'unverified opener blocks the post-home read'
