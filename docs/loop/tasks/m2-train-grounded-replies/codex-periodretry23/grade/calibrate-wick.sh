#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?candidate Wick run}")
out=$(realpath -m "${2:?new calibration output}")
mkdir "$out"
cd "$root/grade"
old="$(dirname "$root")/20261123-codex-openerspan"
f="$root/writer/finite"
(cd "$old/results" && sha256sum --quiet --strict -c raw.sha256)
(cd "$f" && sha256sum --quiet --strict -c inputs.sha256 finite.sha256)
for arm in native native-wrong; do
 file=span
 if [[ $arm == native-wrong ]]; then file=wrong; fi
 bash score-wick.sh "$root" "$old/grade/packet.json" "$old/results/$file.json" "$old/results/$file.json" "$arm" "$out/old-$arm"
done
jq -ne --slurpfile a "$out/old-native.rows.json" --slurpfile b "$out/old-native-wrong.rows.json" '
  all([$a[0],$b[0]][];length==128 and (map(select(.target and .retry))|length)==32 and
    (map(select(.attempts[-1].original_exact))|length)==128) and
  ($a[0]|map(select(.attempts[0].original_exact))|length)==128 and ($b[0]|map(select(.attempts[0].original_exact))|length)==96'
jq -ce --slurpfile raw "$f/native.json" '[.[]|select(.id as $id|any($raw[0][];.id==$id))]' "$old/grade/packet.json" > "$out/finite-packet.json"
for arm in native native-wrong job job-wrong gated gated-wrong gated-home-rival gated-value-rival gated-incomplete gated-stale; do
 peer=native
 if [[ $arm == *-wrong ]]; then peer=native-wrong; fi
 cmp "$f/$arm.json" "$f/$arm-replay.json"
 bash score-wick.sh "$root" "$out/finite-packet.json" "$f/$peer.json" "$f/$arm.json" "$arm" "$out/$arm"
done
jq -ne --slurpfile n "$out/native.rows.json" --slurpfile s "$out/gated.rows.json" --slurpfile w "$out/gated-wrong.rows.json" \
 --slurpfile j "$out/job-wrong.rows.json" --slurpfile h "$out/gated-home-rival.rows.json" '
 ($n[0]|map(select(.target))|length) as $k | $k>0 and $k<($n[0]|length) and
 ($s[0]|map(select(.period_evidence.status=="accepted" and .qualified))|length)==$k and
 ($w[0]|map(select(.target and .retry and (.qualified|not)))|length)==$k and
 ($j[0]|map(select(.target and (.retry|not) and (.attempts[0].original_exact|not)))|length)==$k and
 ($h[0]|map(select(.target and .period_evidence.status!="accepted" and .retry))|length)==$k'
id=$(jq -er 'first(.[]|select(.target)).id' "$out/gated.rows.json")
for arm in native gated gated-home-rival; do jq -ce --arg id "$id" 'map(select(.id==$id))' "$f/$arm.json" > "$out/one-$arm.json"; done
jq -c --arg id "$id" 'map(select(.id==$id))' "$out/finite-packet.json" > "$out/one-packet.json"
jq --slurpfile p "$out/one-packet.json" '.[0].baseline.passes[0].period_evidence.offered_source=$p[0][0].job[1]' "$out/one-gated.json" > "$out/bad-address.json"
jq '.[0].baseline.passes[0].period_evidence.period_index-=1' "$out/one-gated.json" > "$out/bad-period.json"
jq '.[0].baseline.passes[0].job_evidence.events[0].ordinal+=1' "$out/one-gated.json" > "$out/bad-ordinal.json"
jq '.[0].baseline.passes[0].miss_events[-1].resolution="job_opener_alternative"' "$out/one-gated.json" > "$out/bad-blanket.json"
jq '.[0].baseline.passes[0].steps[2].proposal_raw[0]+=1 | .[0].baseline.steps[2].proposal_raw[0]+=1' "$out/one-gated.json" > "$out/bad-prefix.json"
jq '.[0].baseline.empty_read_retry |= not' "$out/one-gated.json" > "$out/bad-selection.json"
jq '.[0].baseline.passes[0].period_evidence.status="accepted"' "$out/one-gated-home-rival.json" > "$out/bad-control.json"
for c in address period ordinal blanket prefix selection control; do
 arm=gated
 if [[ $c == control ]]; then arm=gated-home-rival; fi
 if bash score-wick.sh "$root" "$out/one-packet.json" "$out/one-native.json" "$out/bad-$c.json" "$arm" "$out/case-$c" 2>"$out/$c.stderr"; then exit 1; fi
 printf '%s ' "$c"
 rg -o 'invalid period gate, offer or physical consumption|first-pass isolation, endpoint, retry or fallback disagreement|raw input, read interval or returned attempt mismatch|unrelated changed miss or invalid job evidence' "$out/$c.stderr"
done
jq -ne --slurpfile w "$out/one-packet.json" --slurpfile a "$out/one-gated.json" '
 $a[0][0].baseline.passes[0].period_evidence.period_index as $i |
 {i:$i,rival:$w[0][0].job[1]} | select(.i!=null and .rival!=null)' > "$out/altered-period.json"
for arm in native gated; do
 jq --slurpfile c "$out/altered-period.json" '
  $c[0] as $x |
  def mutate: .[$x.i].source=$x.rival | .[$x.i].raw[21]=$x.rival |
   .[$x.i+1].incoming_cursor=$x.rival | .[$x.i+1].lookup_cursor=$x.rival |
   .[$x.i+1].cursor=$x.rival | .[$x.i+1].raw[14]=$x.rival;
  .[0].baseline.passes[0].steps |= mutate |
  if .[0].baseline.empty_read_retry then . else .[0].baseline.steps |= mutate end
 ' "$out/one-$arm.json" > "$out/altered-$arm.json"
done
if bash score-wick.sh "$root" "$out/one-packet.json" "$out/altered-native.json" "$out/altered-gated.json" gated "$out/physical-substitute" 2>"$out/physical-substitute.stderr"; then exit 1; fi
rg -o 'invalid period gate, offer or physical consumption' "$out/physical-substitute.stderr"
echo 'rejected accepted evidence when generated first pass read equal period from the earlier job instead of original home'
cmp "$f/gated-unrelated-replay.json" "$f/gated-unrelated.json"
jq -e --slurpfile old "$f/native.json" --slurpfile gate "$f/gated.json" '
 ($old[0]|INDEX(.id)) as $n | ($gate[0]|INDEX(.id)) as $g |
 all(.[]; . as $r | $r.baseline.passes[0] as $p | $g[$r.id].baseline.passes[0] as $good | $n[$r.id].baseline as $base |
   if $p.period_evidence!=null then
    ($good.miss_events|to_entries|map(select(.value.index==1 and .value.resolution=="direct_anchor"))|first.key) as $ordinal |
    $ordinal!=null and $r.baseline.empty_read_retry and $r.baseline.passes[1]==$base.passes[1] and
    $p.period_evidence.status=="accepted" and $p.period_evidence.resolved_ordinals==$good.period_evidence.resolved_ordinals and
    $p.period_evidence.outstanding_ordinals==[$ordinal] and $p.direct_retry_evidence.retry_event_ordinals==[$ordinal] and
    $p.miss_events==($good.miss_events|.[$ordinal].resolution="unresolved") and $p.steps==$good.steps and $p.reply==$good.reply
   else $r==$n[$r.id] end)' "$f/gated-unrelated.json"
echo 'withheld earlier direct-anchor event survives accepted period evidence and triggers identical fallback'
