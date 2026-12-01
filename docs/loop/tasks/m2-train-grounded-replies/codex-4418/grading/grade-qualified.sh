#!/usr/bin/env bash
# Bind the outcome grade to a successful independent physical/ordinary comparison.
set -euo pipefail
umask 077
[[ $# -eq 6 ]] || { echo 'expected GPU SHA ORDINARY SHA UNBUNDLED SHA' >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
r=/mnt/plexpool/uor-r4-corpus/runs
d=$(mktemp -d "$r/codex-4418-qualified-grade.XXXXXXXX")
echo "$d"
bash "$here/compare-cold.sh" "$1" "$2" "$3" "$4" > "$d/parity.log" 2>&1 || { cat "$d/parity.log" >&2; exit 1; }
read -r parity < "$d/parity.log"
jq -e '.schema=="uor-r4.4418-ordinary-physical-parity/1" and .turns==80 and .matched_steps>=80 and
    .same_original_ids_and_stop and .source_routes_and_carries and .lexical_slots_and_q48_scores' "$parity/parity.json" >/dev/null
bash "$here/run.sh" "$3" "$4" "$5" "$6" > "$d/grading.log" 2>&1 || { cat "$d/grading.log" >&2; exit 1; }
read -r grade < "$d/grading.log"
(cd "$grade" && sha256sum --strict --status -c members.sha256)
(cd "$parity" && sha256sum --strict --status -c members.sha256)
cd "$d"
sha256sum "$grade/members.sha256" "$parity/members.sha256" > linked.sha256
cp "$grade/grade/summary.json" "$parity/parity.json" .
sha256sum parity.log grading.log linked.sha256 parity.json summary.json > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256
