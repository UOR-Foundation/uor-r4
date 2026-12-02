#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths.sh"
served=$(realpath "${1:?sealed ordinary captures}")
out=$(realpath -m "${2:?new serving cost directory}")
on_wick
case "$out" in "$root"/ordinary-costs-*) ;; *) exit 2 ;; esac
(cd "$served" && sha256sum --strict --quiet -c serving.sha256)
mkdir "$out"
(lscpu | awk -F ': *' '$1=="Architecture" || $1=="CPU(s)" || $1=="Model name"') > "$out/cpu.txt"
for lane in "$served"/*/; do
    name=$(basename "$lane")
    (cd "$lane" && sha256sum --strict --quiet -c lane.sha256)
    for mode in plain trace replay; do
        cat "$lane"/fold-*/raw/"$mode"/*.resources |
            awk -v lane="$name" -v mode="$mode" '{p++; elapsed+=$1; us+= $2; ss+= $3; if ($4>rss) rss=$4}
                END {printf "%s\t%s\t%d\t%.2f\t%.2f\t%.2f\t%d\n", lane,mode,p,elapsed,us,ss,rss}'
    done
done > "$out/processes.tsv"
jq -R -se --arg start "$(cat "$served/start.utc")" --arg stop "$(cat "$served/complete.utc")" '
    {start_utc:$start,stop_utc:$stop,rows:[split("\n")[]|select(length>0)|split("\t") |
      {lane:.[0],mode:.[1],processes:(.[2]|tonumber),elapsed_sum_s:(.[3]|tonumber),cpu_user_sum_s:(.[4]|tonumber),
       cpu_system_sum_s:(.[5]|tonumber),maxrss_kib:(.[6]|tonumber)}]}' "$out/processes.tsv" > "$out/costs.json"
sha256sum "$0" "$served/serving.sha256" > "$out/inputs.sha256"
(cd "$out" && sha256sum costs.json processes.tsv cpu.txt inputs.sha256 > costs.sha256)
