#!/usr/bin/env bash
# Machine check for formal/: build every statement, then refuse any proof that
# rests on `sorry` or on an axiom outside Lean's three standard ones.
# Run from anywhere: `formal/check.sh`. Needs `lake` (Lean v4.28.0) on PATH.
set -euo pipefail
cd "$(dirname "$0")"

# --wfail turns every warning into a failure, so a `sorry` fails the build however the
# declaration is spelled (private, attributed, indented, `example`).
lake build --wfail

# Spellings the axiom probe below cannot name, or that switch the kernel check off.
if grep -rnE 'skipKernelTC|^[[:space:]]*private[[:space:]]+theorem|^[[:space:]]+theorem' ReadMath; then
  echo "formal check: FAIL, declare statements as plain top-level \`theorem\` in namespace ReadMath; skipKernelTC is refused" >&2
  exit 1
fi

allowed='propext|Classical.choice|Quot.sound'
probe="$(mktemp --suffix=.lean)"
trap 'rm -f "$probe"' EXIT
{
  echo "import ReadMath"
  # Every `theorem` declared under ReadMath/ is probed; none can be skipped.
  grep -rhoE '^(@\[[^]]*\][[:space:]]*)?theorem +[A-Za-z0-9_.]+' ReadMath | awk '{print "#print axioms ReadMath." $NF}'
} > "$probe"

count="$(grep -c '^#print axioms' "$probe" || true)"
if [ "$count" -eq 0 ]; then
  echo "formal check: no theorems found; refusing to pass an empty check" >&2
  exit 1
fi

out="$(lake env lean "$probe")"
echo "$out"
# Every axiom named inside the brackets must be one of the three standard ones.
# Lean wraps a long axiom list over several lines, so join the output before parsing it.
bad="$(echo "$out" | tr '\n' ' ' | grep -oE '\[[^]]*\]' | tr -d '[] ' | tr ',' '\n' | grep -vE "^($allowed)\$" | sort -u || true)"
if [ -n "$bad" ]; then
  echo "formal check: FAIL, a proof uses sorry or a non-standard axiom:" >&2
  echo "$bad" >&2
  exit 1
fi
echo "formal check: PASS, $count theorems, no sorry, standard axioms only"
