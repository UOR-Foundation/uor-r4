#!/usr/bin/env bash
# Reduce only complete, sealed cohorts. This command never invokes the client.
set -euo pipefail
test "$#" -eq 2
root=$(realpath "$1")
out=$(realpath "$2")
recipe=$(realpath "$(dirname "$0")")
arms=(stock previous native-all native-left native-right ordered-all ordered-left ordered-right permuted-all)
for cohort in held regress stops; do
  for arm in "${arms[@]}"; do
    grade="$root/ordinary-v1/$arm/grade/$cohort"
    if [[ -f "$grade/grade.sha256" && ! -e "$out/$arm-$cohort" ]]; then
      bash "$recipe/read-wick.sh" "$root" "$arm" "$cohort" "$out/$arm-$cohort"
      printf '%s\n' "$arm-$cohort"
    fi
  done
  for before in stock previous native-all ordered-all; do
    if [[ ! -f "$out/$before-$cohort/readback.sha256" ]]; then continue; fi
    for after in "${arms[@]:1}"; do
      if [[ "$before" == "$after" || ! -f "$out/$after-$cohort/readback.sha256" ||
            -e "$out/$cohort-$before-to-$after" ]]; then continue; fi
      bash "$recipe/compare-wick.sh" "$out/$before-$cohort" "$out/$after-$cohort" "$out/$cohort-$before-to-$after"
    done
  done
done
