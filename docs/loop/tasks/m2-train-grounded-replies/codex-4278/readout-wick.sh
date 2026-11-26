#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
control=$(realpath "${1:?sealed ordinary control grades}")
learned=$(realpath "${2:?sealed ordinary learned grades}")
out=$(realpath -m "${3:?new compact output}")
test "$(hostname -s)" = wick
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
(cd "$control" && sha256sum --quiet --strict -c SHA256SUMS)
(cd "$learned" && sha256sum --quiet --strict -c SHA256SUMS)
mkdir "$out"
jq -s '[(.[0].lanes[],(.[1].lanes[]|select(.arm!="native")))|
  {arm,cohort,all:(.all|del(.first_error_reasons,.returned_error_reasons)),
   pairs,quartets,delta_native,paired_intervention}]' \
    "$control/summary.json" "$learned/summary.json" > "$out/ordinary.json"
jq -e 'length==30 and (map([.arm,.cohort])|unique|length)==30 and
  all(.[]; .all.issued==(if .cohort=="dev" then 512 elif .cohort=="natural" then 128 else 16 end)
    and .all.reached<=.all.issued and .all.genuine_history<=.all.issued)' "$out/ordinary.json" >/dev/null
for cohort in dev natural; do
    for arm in native correct scope-swap role-swap pending-swap invalid learned-scope learned-first-role learned-pending learned; do
        case "$arm" in learned*) grades=$learned ;; *) grades=$control ;; esac
        jq -nc --slurpfile native "$control/native/$cohort.json" --slurpfile candidate "$grades/$arm/$cohort.json" \
            -f "$here/readout.jq"
    done | jq -s . > "$out/first-error-$cohort.json"
done
sha256sum "$control/SHA256SUMS" "$learned/SHA256SUMS" "$here/readout.jq" "$0" > "$out/inputs.sha256"
(cd "$out" && sha256sum *.json inputs.sha256 > SHA256SUMS)
