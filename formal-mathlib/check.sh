#!/usr/bin/env bash
# Machine check for formal-mathlib/: build every statement against the pinned mathlib, then
# refuse any proof that rests on `sorry` or on an axiom outside Lean's three standard ones.
# Run from anywhere: `formal-mathlib/check.sh`. Needs `lake` (elan) on PATH or in ~/.elan/bin.
# Mathlib is never built from source here: the prebuilt cache is fetched first.
set -euo pipefail
cd "$(dirname "$0")"
if ! command -v lake >/dev/null 2>&1 && [ -x "$HOME/.elan/bin/lake" ]; then
  PATH="$HOME/.elan/bin:$PATH"
fi

# Fetch mathlib's prebuilt .olean cache (a no-op when it is already unpacked). Without it
# `lake build` would compile mathlib from source for hours.
lake exe cache get

# --wfail turns every warning into a failure, so a `sorry` fails the build however the
# declaration is spelled (private, attributed, indented, `example`).
lake build --wfail

# Spellings the axiom probe below cannot name, or that switch the kernel check off.
# Mathlib adds `lemma` as a second keyword for theorems; the probe only lists `theorem`.
# A declared `axiom` raises no warning, and `public theorem`, a `theorem` that does not start its
# line (after a one-line docstring or `omit ... in`) would not be listed by the probe.
if grep -rnE 'skipKernelTC|^[[:space:]]*(private|protected|public)[[:space:]]+(theorem|lemma)|^[[:space:]]+theorem|^[[:space:]]*(@\[[^]]*\][[:space:]]*)?lemma[[:space:]]|^[[:space:]]*axiom[[:space:]]|[^[:space:]].*[[:space:]]theorem[[:space:]]' ReadMathProb; then
  echo "formal-mathlib check: FAIL, declare statements as plain top-level \`theorem\` in namespace ReadMath; axiom, lemma, private, protected, public theorem, a theorem not at the start of its line and skipKernelTC are refused" >&2
  exit 1
fi

allowed='propext|Classical.choice|Quot.sound'
probe="$(mktemp --suffix=.lean)"
trap 'rm -f "$probe"' EXIT
{
  echo "import ReadMathProb"
  # Every `theorem` declared under ReadMathProb/ is probed; none can be skipped.
  grep -rhoE "^(@\[[^]]*\][[:space:]]*)?theorem +[A-Za-z0-9_.']+" ReadMathProb | awk '{print "#print axioms ReadMath." $NF}'
} > "$probe"

count="$(grep -c '^#print axioms' "$probe" || true)"
if [ "$count" -eq 0 ]; then
  echo "formal-mathlib check: no theorems found; refusing to pass an empty check" >&2
  exit 1
fi

# The probed names must be exactly the statements README.md lists. Adding or renaming a theorem
# means updating this list and the README table in the same change.
expected="bit_law_pairwise bit_law_union bit_law_union_le_eps paraphrase_info_cauchy_schwarz paraphrase_info_optimal paraphrase_info_union paraphrase_info_weighted weighted_margin_tail"
probed="$(grep '^#print axioms' "$probe" | sed 's/^#print axioms ReadMath\.//' | sort | tr '\n' ' ' | sed 's/ $//')"
if [ "$probed" != "$expected" ]; then
  echo "formal-mathlib check: FAIL, probed theorems differ from the expected list" >&2
  echo "  probed:   $probed" >&2
  echo "  expected: $expected" >&2
  exit 1
fi

out="$(lake env lean "$probe")"
echo "$out"
# One report per probed theorem, or a name failed to resolve.
reports="$(echo "$out" | grep -cE "^'ReadMath\.[A-Za-z0-9_.]+' (depends on axioms|does not depend on any axioms)" || true)"
if [ "$reports" -ne "$count" ]; then
  echo "formal-mathlib check: FAIL, $count theorems probed but $reports axiom reports returned" >&2
  exit 1
fi
# Every axiom named inside the brackets must be one of the three standard ones.
# Lean wraps a long axiom list over several lines, so join the output before parsing it.
bad="$(echo "$out" | tr '\n' ' ' | grep -oE '\[[^]]*\]' | tr -d '[] ' | tr ',' '\n' | grep -vE "^($allowed)\$" | sort -u || true)"
if [ -n "$bad" ]; then
  echo "formal-mathlib check: FAIL, a proof uses sorry or a non-standard axiom:" >&2
  echo "$bad" >&2
  exit 1
fi
echo "formal-mathlib check: PASS, $count theorems, no sorry, standard axioms only"
