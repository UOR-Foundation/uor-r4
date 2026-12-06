# formal: machine-checked statements about read mechanisms

Mathematical claims about the model's read mechanisms are accepted only when Lean checks them ([operating model](../docs/program/OPERATING-MODEL.md), section 5). This folder is the smallest setup that does that: one Lake package, Lean pinned to v4.28.0 in `lean-toolchain`, no dependencies.

## What is proved today

File [`ReadMath/Hamming.lean`](ReadMath/Hamming.lean). Codes are lists of bits (`true` is +1, `false` is -1). The numbering follows the math thread's `docs/program/READ-MATH.md`, which is not merged yet and may renumber.

| Lean name | Statement | READ-MATH |
|---|---|---|
| `dot_eq_length_sub_two_hamming` | For two codes of equal length n, the sign-code inner product equals n minus twice the popcount of their xor | Thm 4.1 |
| `hamming_le_length` | The Hamming distance is at most n | helper |
| `gold_beats_outside_radius` | If the gold key is within Hamming radius r of the query and another key is outside it, the gold key has the strictly larger score | Prop 1.4 |
| `margin_eq_two_hamming_gap` | The score margin between two keys is twice their gap in Hamming distance | helper |

What this does not show: that any Rust or CUDA kernel computes these objects (that is a harness test, named in the unit's ORDER), or anything about recall on text. The statements are for exact sign codes of equal length; they say nothing about how keys are produced.

## Run it

```
formal/check.sh
```

Needs `lake` on PATH (install [elan](https://github.com/leanprover/elan); it reads `lean-toolchain`). The script builds every file with warnings as errors (so any `sorry` fails the build), refuses `private theorem`, an indented `theorem` and `skipKernelTC`, then prints the axioms of every `theorem` under `ReadMath/` and fails if any proof rests on an axiom other than `propext`, `Classical.choice` and `Quot.sound`. It also fails if it finds no theorem to check. CI runs it on every change under `formal/` (`.github/workflows/formal-lean.yml`).

## The check can fail (planted defects, 6 Dec 2026, Lean 4.28.0, Linux x86-64)

| Planted defect | Command | Diagnostic | Result |
|---|---|---|---|
| False statement: `3 *` in place of `2 *` in `dot_eq_length_sub_two_hamming` | `formal/check.sh` | `error: ReadMath/Hamming.lean:34:58: omega could not prove the goal` | exit 1 |
| `sorry` as the proof of `margin_eq_two_hamming_gap` | `formal/check.sh` | `depends on axioms: [propext, sorryAx]` then `FAIL ... sorryAx` | exit 1 |
| Added `axiom cheat` and a theorem that uses it | `formal/check.sh` | `depends on axioms: [propext, ReadMath.cheat]` then `FAIL ... ReadMath.cheat` | exit 1 |
| A false theorem with a long name closed by `sorry`, which makes Lean wrap the axiom list over four lines (found by the fresh-context review: the first version of the script read one line at a time and passed it) | `formal/check.sh` | `declaration uses 'sorry'` under `--wfail`; with the build step removed, the joined axiom list still gives `FAIL ... sorryAx` | exit 1 |
| `private theorem`, `@[simp] theorem`, an indented `theorem` and an `example`, each proving `(1 : Nat) = 2` by `sorry` | `formal/check.sh` | `declaration uses 'sorry'` | exit 1 each |
| Restored file | `formal/check.sh` | `formal check: PASS, 4 theorems, no sorry, standard axioms only` | exit 0 |

Known limits of the check: the axiom probe names theorems as `ReadMath.<name>`, so a `theorem` in another namespace fails the check (it fails closed). `lemma` does not exist without mathlib; when mathlib is added, extend the probe to `lemma` in the same PR. `hamming` here is a count over a list of bits, not a machine-word popcount.

## Adding a statement

1. One file per claim under `ReadMath/`, imported from `ReadMath.lean`. Use the notation and statement number of the derivation it checks.
2. State the theorem first and open the PR with the ORDER that needs it; a statement with `sorry` does not pass the check and so does not count.
3. Finite, deterministic claims stay in core Lean. The queue from the math thread: the sparsemax plateau (a score margin of one or more gives a one-hot output and zero score gradient), the rank bound on a fixed-width additive memory, then the bit law and bundle capacity. Those need real analysis or probability: add mathlib with the first of them, pinned in `lake-manifest.json`, and keep `Hamming.lean` free of it.
