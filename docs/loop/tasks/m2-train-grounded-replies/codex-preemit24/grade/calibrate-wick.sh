#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?root}")
out=$(realpath -m "${2:?new calibration}")
mkdir "$out"
cd "$r/grade"
old="$(dirname "$r")/20261124-codex-mismatchretry"
f="$r/writer/finite"
(cd "$old/results" && sha256sum --strict --quiet -c raw.sha256)
(cd "$old/review-audit/recipe" && sha256sum --strict --quiet -c AUDIT.sha256)
(cd "$f" && sha256sum --strict --quiet -c finite.sha256 inputs.sha256)
jq -ce -f witness-packet.jq "$old/grade/packet.json" > "$out/legacy.json"
for arm in clean persistent; do
 bash score-wick.sh "$r" "$out/legacy.json" "$old/results/clean-on.json" "$old/results/persistent-on.json" "$old/results/transient-on.json" "$old/results/$arm-on.json" "$arm" "$out/old-$arm"
done
jq -ne --slurpfile c "$out/old-clean.rows.json" --slurpfile p "$out/old-persistent.rows.json" '
 ($c[0]|length)==128 and all($c[0][];.attempts[-1].original_exact and (.retry|not)) and all($p[0][];.retry and .attempts[1].partner_original_exact and .attempts[1].check=="mismatch")'
jq -ce --slurpfile r "$f/clean.json" '[.[]|select(.id as $id|any($r[0][];.id==$id))]' "$out/legacy.json" > "$out/packet.json"
for arm in clean persistent verified matching wrong; do
 file=$arm; if [[ $arm == matching ]]; then file=matching-sidecar; fi
 cmp "$f/$file.json" "$f/$file-replay.json"
 bash score-wick.sh "$r" "$out/packet.json" "$f/prior-clean.json" "$f/prior-persistent.json" "$f/prior-transient.json" "$f/$file.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile g "$out/verified.rows.json" --slurpfile m "$out/matching.rows.json" --slurpfile w "$out/wrong.rows.json" '
 ($g[0]|group_by([.terminal,.owed])|length)==4 and $g==$m and
 all($g[0][];.retry and .attempts[0].partner_original_exact and .attempts[1].original_exact and .suffix_oracle) and
 all($w[0][];.attempts[1].preemit.status=="witness_mismatch" and .attempts[1].terminal=="preemit_abstained" and
  .attempts[1].wrong_emitted==null and .attempts[1].missing_original.index==.decision and .attempts[1].missing_partner.index==.decision)'
for fmode in missing invalid shifted different-context; do
 cmp "$f/$fmode.json" "$f/$fmode-replay.json"
 jq -e --arg mode "$fmode" 'all(.[];.baseline.passes[1] as $p|$p.preemit as $s|
  if $mode=="different-context" then $s.live==$s.offered and $s.status=="selected" and $p.terminal=="eos"
  else $p.terminal=="preemit_abstained" and $s.emitted==false and ($p.reply|length)==$s.index and $p.exhaustion==null and
    if $mode=="shifted" then $s.offered.action==$s.live.action and $s.live!=$s.offered and $s.status=="witness_mismatch"
    else $s.offered==null and $s.status=="missing_witness" end end)' "$f/$fmode.json"
done
id=$(jq -er 'first(.[]|select(.owed and .terminal=="stop")).id' "$out/verified.rows.json")
for file in prior-clean prior-persistent prior-transient verified wrong; do jq -ce --arg id "$id" 'map(select(.id==$id))' "$f/$file.json" > "$out/one-$file.json"; done
jq -c --arg id "$id" 'map(select(.id==$id))' "$out/packet.json" > "$out/one-packet.json"
good="$out/one-verified.json"
bad="$out/one-wrong.json"
jq '.[0].baseline.passes[1].preemit.offered.byte_start+=1' "$good" > "$out/bad-byte.json"
jq '.[0].baseline.passes[1].preemit.offered.role_start+=1' "$bad" > "$out/bad-role.json"
jq '.[0].baseline.passes[1].preemit|=(.offered=null|.status="missing_witness")' "$bad" > "$out/bad-erasure.json"
jq '.[0].baseline.passes[1].preemit.status="selected"' "$bad" > "$out/bad-accept.json"
jq '.[0].baseline.passes[1].preemit.status="witness_mismatch"' "$good" > "$out/bad-abstain.json"
jq '.[0].baseline.passes[1].terminal="eos"' "$bad" > "$out/bad-eos.json"
jq 'del(.[0].baseline.passes[1].terminal_swap,.[0].baseline.passes[1].terminal_check)' "$bad" > "$out/bad-site.json"
jq '.[0].baseline.passes[1].preemit.candidate=.[0].baseline.passes[1].preemit.selected' "$good" > "$out/bad-candidate.json"
jq '.[0].baseline.passes[1].terminal_check |= (.reread_plan |= (.copy.verb as $v|.copy.verb=.finish.verb|.finish.verb=$v|.order="copy_then_finish")|.requested="home")' "$bad" > "$out/bad-reread.json"
for c in byte role erasure accept abstain eos site candidate reread; do
 arm=wrong; if [[ $c == byte || $c == abstain || $c == candidate ]]; then arm=verified; fi
 if bash score-wick.sh "$r" "$out/one-packet.json" "$out/one-prior-clean.json" "$out/one-prior-persistent.json" "$out/one-prior-transient.json" "$out/bad-$c.json" "$arm" "$out/case-$c" 2>"$out/$c.stderr"; then exit 1; fi
 printf '%s ' "$c"
 rg -o 'persistent inversion, sourced selector, pre-emission boundary or ordinary row disagreement|first pass, unchanged accounting, returned pass or retry budget disagreement|invalid emitted EOS, cap, exhaustion or retry mode' "$out/$c.stderr"
done
