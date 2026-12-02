#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}")
out=$(realpath -m "${2:?new calibration directory}")
mkdir "$out"
cd "$r/grade"
old="$(dirname "$r")/20261123-codex-exhaustretry"
words="$(dirname "$r")/20261122-codex-negator-action/audit/token-pieces.json"
f="$r/writer/finite"
(cd "$old/results" && sha256sum --strict --quiet -c raw.sha256)
(cd "$f" && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
jq -cf legacy-labels.jq "$old/grade/packet.json" > "$out/legacy-labels.json"
jq -ce --slurpfile labels "$out/legacy-labels.json" --slurpfile words "$words" -f counterparts.jq "$old/grade/packet.json" > "$out/legacy.json"
bash score-wick.sh "$r" "$out/legacy.json" "$old/results/clean-extra.json" "$old/results/clean-extra.json" "$old/results/clean-extra.json" clean "$out/old"
jq -e 'length==128 and all(.[];.attempts[0].original_exact and (.attempts[0].partner_original_exact|not) and (.retry|not))' "$out/old.rows.json"
cmp "$f/predecessor.json" "$f/clean.json"
jq -ce --slurpfile raw "$f/clean.json" '[.[]|select(.id as $id|any($raw[0][];.id==$id))]' "$out/legacy.json" > "$out/finite.json"
for arm in clean swap check swap-check; do
 peer=clean
 if [[ $arm == swap* ]]; then peer=swap; fi
 cmp "$f/$arm.json" "$f/$arm-replay.json"
 cmp "$f/abstain-clean.json" "$f/abstain-$arm.json"
 bash score-wick.sh "$r" "$out/finite.json" "$f/predecessor.json" "$f/$peer.json" "$f/$arm.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile n "$out/check.rows.json" --slurpfile s "$out/swap-check.rows.json" '
 ($n[0]|all(.[];.observer_class=="match" and .attempts[-1].original_exact and (.wrong|not))) and
 ($s[0]|all(.[];.observer_class=="mismatch" and .wrong and (.attempts[-1].original_exact|not) and .attempts[-1].partner_original_exact)) and
 ($s[0]|group_by([.owed,.terminal])|length)==4'
id=$(jq -er 'first(.[]|select(.terminal=="home" and .owed)).id' "$out/check.rows.json")
for arm in clean swap check swap-check; do jq -ce --arg id "$id" 'map(select(.id==$id))' "$f/$arm.json" > "$out/one-$arm.json"; done
jq -ce --arg id "$id" 'map(select(.id==$id))' "$out/finite.json" > "$out/one-packet.json"
jq '.[0].baseline.passes[0].terminal_check.status="mismatch"' "$out/one-check.json" > "$out/bad-fp.json"
jq '.[0].baseline.passes[0].terminal_check.status="match"' "$out/one-swap-check.json" > "$out/bad-fn.json"
jq '.[0].baseline.passes[0].terminal_check.executed="home"' "$out/one-swap-check.json" > "$out/bad-action.json"
jq '.[0].baseline.passes[0].terminal_check.reread_plan.copy.verb.token_start-=1' "$out/one-swap-check.json" > "$out/bad-role.json"
jq '.[0].baseline.passes[0].terminal_swap.effective="home"' "$out/one-swap.json" > "$out/bad-swap.json"
jq '.[0].baseline.passes[0].reply[-1]=617 | .[0].baseline.reply[-1]=617 | .[0].baseline.steps[-1].emitted=617 | .[0].baseline.passes[0].steps[-1].emitted=617' "$out/one-swap.json" > "$out/bad-eos.json"
for c in fp fn action role swap eos; do
 arm=swap-check
 peer="$out/one-swap.json"
 if [[ $c == fp ]]; then arm=check; peer="$out/one-clean.json"; fi
 if [[ $c == swap || $c == eos ]]; then arm=swap; peer="$out/bad-$c.json"; fi
 if bash score-wick.sh "$r" "$out/one-packet.json" "$out/one-clean.json" "$peer" "$out/bad-$c.json" "$arm" "$out/case-$c" 2>"$out/$c.stderr"; then exit 1; fi
 printf '%s ' "$c"
 rg -o 'invalid checker row, source or consistency receipt|invalid inversion or original/effective action receipt|invalid emitted EOS, cap, exhaustion or retry mode' "$out/$c.stderr"
done
