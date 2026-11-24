#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?candidate Wick run}")
out=$(realpath -m "${2:?new calibration output}")
mkdir "$out"
cd "$root/grade"
old="$(dirname "$root")/20261123-codex-openis"
f="$root/writer/finite"
(cd "$old/results" && sha256sum --quiet --strict -c raw.sha256)
(cd "$f" && sha256sum --quiet --strict -c inputs.sha256 finite.sha256)
cmp "$f/predecessor.json" "$f/native.json"
bash score-wick.sh "$root" "$old/grade/packet.json" "$old/results/verified.json" "$old/results/verified.json" "$old/results/verified.json" native "$out/old"
jq -e 'length==128 and (map(select(.attempts[0].original_exact))|length)==96 and
 (map(select(.attempts[-1].original_exact))|length)==128 and
 (map(select(.duplicate and .retry and (.eligible_events|length)==3 and .attempts[0].first_address.index==.attempts[0].literal_first_wrong.index))|length)==32' "$out/old.rows.json"
jq -ce --slurpfile raw "$f/predecessor.json" '[.[]|select(.id as $id|any($raw[0][];.id==$id))]' "$old/grade/packet.json" > "$out/finite-packet.json"
arms=(native next evidence both next-wrong evidence-wrong evidence-stale)
files=(native a b ab awrong bwrong bstale)
for i in "${!arms[@]}"; do
 arm=${arms[$i]}
 short=${files[$i]}
 peer=native
 if [[ $arm == both ]]; then peer=a; fi
 cmp "$f/$short.json" "$f/$short-replay.json"
 bash score-wick.sh "$root" "$out/finite-packet.json" "$f/predecessor.json" "$f/$peer.json" "$f/$short.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile n "$out/native.rows.json" --slurpfile a "$out/next.rows.json" --slurpfile b "$out/evidence.rows.json" \
 --slurpfile ab "$out/both.rows.json" --slurpfile w "$out/next-wrong.rows.json" --slurpfile x "$out/evidence-wrong.rows.json" --slurpfile stale "$out/evidence-stale.rows.json" '
 ($n[0]|map(select(.duplicate))|length) as $k | $k>0 and $k<($n[0]|length) and
 all([$a[0],$ab[0]][];map(select(.assistant_offer.status=="latched"))|length==$k) and
 all([$b[0],$ab[0]][];map(select(.evidence.status=="accepted" and (.evidence.resolved_ordinals|length)==3))|length==$k) and
 ($w[0]|map(select(.assistant_offer.status=="wrong_address"))|length)==$k and
 ($x[0]|map(select(.evidence.status=="wrong_address"))|length)==$k and
 ($stale[0]|map(select(.evidence.status=="stale"))|length)==$k'
id=$(jq -er 'first(.[]|select(.duplicate)).id' "$out/native.rows.json")
for file in native a b; do jq -c --arg id "$id" 'map(select(.id==$id))' "$f/$file.json" > "$out/one-$file.json"; done
jq -c --arg id "$id" 'map(select(.id==$id))' "$out/finite-packet.json" > "$out/one-packet.json"
jq '.[0].baseline.passes[0].assistant_successor.offered_source=.[0].home_locator.admitted_start-2' "$out/one-a.json" > "$out/bad-address.json"
jq '.[0].baseline.passes[0].steps[1].proposal_raw[0]+=1' "$out/one-a.json" > "$out/bad-prefix.json"
jq '.[0].baseline.passes[0].job_evidence.offered_index=1' "$out/one-b.json" > "$out/bad-stale.json"
jq '.[0].baseline.passes[0].job_evidence.events[0].form=33' "$out/one-b.json" > "$out/bad-event.json"
jq '.[0].baseline.passes[0].miss_events[-1].resolution="job_opener_alternative"' "$out/one-b.json" > "$out/bad-blanket.json"
jq '.[0].baseline.passes[0].unresolved_missed=true' "$out/one-b.json" > "$out/bad-selection.json"
for c in address prefix stale event blanket selection; do
 arm=evidence
 if [[ $c == address || $c == prefix ]]; then arm=next; fi
 if bash score-wick.sh "$root" "$out/one-packet.json" "$out/one-native.json" "$out/one-native.json" "$out/bad-$c.json" "$arm" "$out/case-$c" 2>"$out/$c.stderr"; then exit 1; fi
 printf '%s ' "$c"
 rg -o 'invalid assistant offer, cursor, prefix or original source|invalid job evidence, altered generation or unrelated miss disposition|invalid selection, inherited opener or changed fallback' "$out/$c.stderr"
done
