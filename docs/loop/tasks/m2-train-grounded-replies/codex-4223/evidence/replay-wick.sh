#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "$1")
replay=$(realpath -m "$2")
mkdir "$replay"
bash "$root/analysis/dispatch-wick.sh" "$root" "$replay/results"
for arm in prior-literal supplied literal relation literal-negative relation-negative; do
  cmp "$root/results/$arm.json" "$replay/results/$arm.json"
done
bash "$root/grade/grade-wick.sh" "$root" "$replay/results" "$replay/grade"
for file in joined.json summary.json READBACK.sha256; do
  cmp "$root/grade/results/$file" "$replay/grade/$file"
done
echo 'Six raw output arrays, joined grades, summary and readback manifest reproduced byte for byte.'
