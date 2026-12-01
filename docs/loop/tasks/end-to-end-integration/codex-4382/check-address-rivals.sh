#!/usr/bin/env bash
# Rejoin a completed inventory to the old, independently sealed writer control.
set -euo pipefail
umask 077
[[ $# -eq 3 ]] || { echo "usage: check-address-rivals.sh INVENTORY_ROOT CASES_JSONL NEW_OUTPUT_DIR" >&2; exit 64; }
unit=$(cd "$(dirname "$0")" && pwd)
input=$(realpath -e "$1")
cases=$(realpath -e "$2")
mkdir -- "$3"
out=$(cd "$3" && pwd)
test -s "$input/COMPLETE"
(
  cd "$input"
  printf '%s  INPUT-ONLY.sha256\n' "$(cat INPUT-ONLY.SEALED)" | sha256sum --strict --status -c -
  sha256sum --strict --status -c INPUT-ONLY.sha256
  cd grading
  sha256sum --strict --status -c members.sha256
)
printf '%s  %s\n' c62d6aa3fc9f0943a31d59a8389f46aa4b40c0dde1af81f4753d8e3b13c17d81 "$cases" | sha256sum --strict --status -c -
jq -ne --slurpfile cases "$cases" --slurpfile candidates "$input/candidates.jsonl" \
  --slurpfile grades "$input/grading/rows.jsonl" -f "$unit/address-rivals.jq" > "$out/rivals.json"
sha256sum "$cases" "$input/candidates.jsonl" "$input/grading/rows.jsonl" "$unit/address-rivals.jq" "$out/rivals.json" > "$out/members.sha256"
