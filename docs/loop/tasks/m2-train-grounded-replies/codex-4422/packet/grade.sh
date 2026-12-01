#!/usr/bin/env bash
# The detached grade reads the frozen packet and completed capture directories.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
[[ $# == 3 || $# == 7 || $# == 8 ]] || {
    echo "usage: grade.sh PACKET BASELINE BASELINE_SEAL [ALIGNED ALIGNED_SEAL EXCHANGED EXCHANGED_SEAL [UNSUPPORTED_ADJUDICATION.jsonl]]" >&2
    exit 2
}
verify() {
    (cd "$1"
    printf '%s  members.sha256\n' "$2" | sha256sum --strict --status -c -
    sha256sum --strict --status -c members.sha256
    shift 2
    for member in "$@"; do
        awk -v f="$member" 'substr($0,67)==f || substr($0,67)=="./" f {n++} END {exit n!=1}' members.sha256
    done)
}
packet=$1
baseline=$2
verify "$packet" bc76bc495704b4acb954d0aa13aec64b5ddaeb6247e6df7f8f594c2fa51e5a76 fresh-grade.jsonl retention-grade.jsonl
verify "$baseline" "$3" fresh.jsonl retention.jsonl
aligned_f=/dev/null; aligned_r=/dev/null
exchanged_f=/dev/null; exchanged_r=/dev/null
if [[ $# -ge 7 ]]; then
    verify "$4" "$5" fresh.jsonl retention.jsonl
    verify "$6" "$7" fresh.jsonl retention.jsonl
    aligned_f=$4/fresh.jsonl; aligned_r=$4/retention.jsonl
    exchanged_f=$6/fresh.jsonl; exchanged_r=$6/retention.jsonl
fi
jq -n --slurpfile fresh_labels "$packet/fresh-grade.jsonl" --slurpfile retain_labels "$packet/retention-grade.jsonl" \
    --slurpfile old_f "$baseline/fresh.jsonl" --slurpfile old_r "$baseline/retention.jsonl" \
    --slurpfile new_f "$aligned_f" --slurpfile new_r "$aligned_r" \
    --slurpfile swap_f "$exchanged_f" --slurpfile swap_r "$exchanged_r" \
    --slurpfile judgments "${8:-$here/baseline-adjudication.jsonl}" -f "$here/grade.jq"
