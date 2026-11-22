#!/usr/bin/env bash
# Post-archive readback: use the original sealed raw passes and reference.
set -euo pipefail
root=$(realpath "$1")
out=$(realpath -m "$2")
mkdir "$out"
cd "$root"
(cd results && sha256sum -c raw.sha256) > "$out/raw.check"
(cd capture && sha256sum -c PRESEAL.sha256 CAPTURE.sha256) > "$out/capture.check"
for arm in prior baseline entry advance both wrong stale; do
  for item in nothing:stop home:continue; do
    state=${item%:*}
    intent=${item#*:}
    jq --arg arm "$arm" --arg intent "$intent" --slurpfile refs capture/reference-final.json '
      ($refs[0]|INDEX(.id)) as $gs|
      map(. as $row|$gs[.id] as $g|select($g.intent==$intent)|.baseline.passes as $ps|
        if ($ps[-1].discarded or $row.baseline.reply!=$ps[-1].reply or $g.gold[-1]!=1)
          then error("invalid retained/reference") else
          {arm:$arm,id,ending:$g.ending,wording:$g.wording,intent:$g.intent,retry:(($ps|length)>1),
           first:($ps[0].reply==$g.gold and $ps[0].terminal=="eos"),
           returned:($ps[-1].reply==$g.gold and $ps[-1].terminal=="eos")} end)' \
        "results/$arm-$state.json" > "$out/$arm-$state.json"
  done
done
jq -s 'add|group_by([.wording,.intent,.ending,.arm])|
  map(if (length!=16 or (map(.id)|unique|length)!=16) then error("unbalanced wording stratum") else
    {wording:.[0].wording,intent:.[0].intent,ending:.[0].ending,arm:.[0].arm,rows:length,
     retried:(map(select(.retry))|length),exact_first:(map(select(.first))|length),
     exact_returned:(map(select(.returned))|length)} end)|
  if length==168 then . else error("incomplete design") end' \
  "$out"/{prior,baseline,entry,advance,both,wrong,stale}-{nothing,home}.json > "$out/wording.json"
