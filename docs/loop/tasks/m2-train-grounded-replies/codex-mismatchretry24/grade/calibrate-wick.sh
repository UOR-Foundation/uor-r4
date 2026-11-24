#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}")
out=$(realpath -m "${2:?new calibration}")
mkdir "$out"
cd "$r/grade"
old="$(dirname "$r")/20261124-codex-actionswap"
f="$r/writer/finite"
(cd "$old/results" && sha256sum --strict --quiet -c raw.sha256)
(cd "$f" && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
for arm in clean-off transient-off; do
 file=check; if [[ $arm == transient-off ]]; then file=swap-check; fi
 bash score-wick.sh "$r" "$old/grade/packet.json" "$old/results/check.json" "$old/results/swap-check.json" "$old/results/check.json" "$old/results/check.json" "$old/results/$file.json" "$arm" "$out/legacy-$arm"
done
jq -ne --slurpfile n "$out/legacy-clean-off.rows.json" --slurpfile x "$out/legacy-transient-off.rows.json" '
 ($n[0]|length)==128 and all($n[0][];.attempts[-1].original_exact and (.retry|not)) and all($x[0][];.attempts[-1].partner_original_exact and (.retry|not))'
jq -ce --slurpfile r "$f/clean-off.json" '[.[]|select(.id as $id|any($r[0][];.id==$id))]' "$old/grade/packet.json" > "$out/packet.json"
for arm in clean-off clean-on transient-off transient-on persistent-off persistent-on; do
 cmp "$f/$arm.json" "$f/$arm-replay.json"
 cmp "$f/abstain-clean-off.json" "$f/abstain-$arm.json"
 bash score-wick.sh "$r" "$out/packet.json" "$f/clean-off.json" "$f/transient-off.json" "$f/oracle.json" "$f/transient-on.json" "$f/$arm.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile t "$out/transient-on.rows.json" --slurpfile p "$out/persistent-on.rows.json" '
 all($t[0][];.retry and .attempts[0].check=="mismatch" and .attempts[1].check=="match" and .attempts[1].original_exact) and
 all($p[0][];.retry and .attempts[0].swapped and .attempts[1].swapped and .attempts[1].check=="mismatch" and (.attempts[1].should_retry|not) and .attempts[1].partner_original_exact) and
 ($p[0]|group_by([.owed,.terminal])|length)==4 and ($t[0]|any(.[];.oracle_present))'
for tuple in 'cap-on cap-prior' 'exhaust-on oracle'; do
 read -r mode prev <<< "$tuple"
 cmp "$f/$mode.json" "$f/$mode-replay.json"
 jq -e --slurpfile prior "$f/$prev.json" '
 ($prior[0]|INDEX(.id)) as $n|any(.[];.baseline.passes[0].terminal_check.status==null or .baseline.passes[0].terminal_check.status=="unverified") and
 all(.[];. as $r|( .baseline | .empty_read_retry==$n[$r.id].baseline.empty_read_retry and (.passes|length)==($n[$r.id].baseline.passes|length)) and
  all(.baseline.passes|to_entries[];.key as $j|.value as $p|$p.mismatch_retry as $m|
   ($p|del(.mismatch_retry,.terminal_check))==($n[$r.id].baseline.passes[$j]|del(.terminal_check)) and
   $m.verified_mismatch==false and ($m.causes|index("mismatch"))==null and
   $m.retry==($j==0 and ($p.unresolved_missed or $p.terminal=="exhausted"))))' "$f/$mode.json"
done
id=$(jq -er 'first(.[]|select(.owed and .oracle_present)).id' "$out/persistent-on.rows.json")
for arm in clean-off transient-off transient-on persistent-on oracle clean-on; do
 jq -c --arg id "$id" 'map(select(.id==$id))' "$f/$arm.json" > "$out/one-$arm.json"
done
jq -c --arg id "$id" 'map(select(.id==$id))' "$out/packet.json" > "$out/one-packet.json"
b="$out/one-persistent-on.json"
jq '.[0].baseline.passes[0].mismatch_retry.verified_mismatch=false' "$b" > "$out/bad-fn.json"
jq '.[0].baseline.passes[0].mismatch_retry.verified_mismatch=true' "$out/one-clean-on.json" > "$out/bad-fp.json"
jq '.[0].baseline.passes[0].discarded=false' "$b" > "$out/bad-discard.json"
jq '.[0].baseline.passes[1].mismatch_retry.retry=true' "$b" > "$out/bad-budget.json"
jq 'del(.[0].baseline.passes[1].terminal_swap)' "$b" > "$out/bad-swap.json"
jq 'del(.[0].baseline.passes[1].terminal_check)' "$b" > "$out/bad-check.json"
jq '.[0].baseline.passes[1].terminal_check.complete=false' "$b" > "$out/bad-eos.json"
for c in fn fp discard budget swap check eos; do
 arm=persistent-on
 if [[ $c == fp ]]; then arm=clean-on; fi
 if bash score-wick.sh "$r" "$out/one-packet.json" "$out/one-clean-off.json" "$out/one-transient-off.json" "$out/one-oracle.json" "$out/one-transient-on.json" "$out/bad-$c.json" "$arm" "$out/case-$c" 2>"$out/$c.stderr"; then exit 1; fi
 printf '%s ' "$c"
 rg -o 'wrong mismatch retry evidence, cause or attempt budget|missing, stale or fictitious action swap|raw input, read interval or returned attempt mismatch|incorrect discard, added miss or wrong pass role|checker disagrees with actual row, bounded source copy or emitted EOS' "$out/$c.stderr"
done
