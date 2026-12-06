#!/usr/bin/env bash
# Machine check for formal/: build every statement, then refuse any proof that
# rests on `sorry` or on an axiom outside Lean's three standard ones.
# Run from anywhere: `formal/check.sh`. Needs `lake` (Lean v4.28.0) on PATH.
set -euo pipefail
cd "$(dirname "$0")"

lake build

allowed='propext|Classical.choice|Quot.sound'
probe="$(mktemp --suffix=.lean)"
trap 'rm -f "$probe"' EXIT
{
  echo "import ReadMath"
  # Every `theorem` declared under ReadMath/ is probed; none can be skipped.
  grep -rhoE '^theorem +[A-Za-z0-9_.]+' ReadMath | awk '{print "#print axioms ReadMath." $2}'
} > "$probe"

count="$(grep -c '^#print axioms' "$probe" || true)"
if [ "$count" -eq 0 ]; then
  echo "formal check: no theorems found; refusing to pass an empty check" >&2
  exit 1
fi

out="$(lake env lean "$probe")"
echo "$out"
# Every axiom named inside the brackets must be one of the three standard ones.
bad="$(echo "$out" | grep -oE '\[[^]]*\]' | tr -d '[] ' | tr ',' '\n' | grep -vE "^($allowed)\$" | sort -u || true)"
if [ -n "$bad" ]; then
  echo "formal check: FAIL, a proof uses sorry or a non-standard axiom:" >&2
  echo "$bad" >&2
  exit 1
fi
echo "formal check: PASS, $count theorems, no sorry, standard axioms only"
