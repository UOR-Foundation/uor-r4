# formal: machine-checked statements about read mechanisms

Mathematical claims about the model's read mechanisms are accepted only when Lean checks them ([operating model](../docs/program/OPERATING-MODEL.md), section 5). This folder is the smallest setup that does that: one Lake package, Lean pinned to v4.28.0 in `lean-toolchain`, no dependencies.

## What is proved today

Four files under `ReadMath/`. Codes are lists of bits (`true` is +1, `false` is -1). The numbering follows [`docs/program/READ-MATH.md`](../docs/program/READ-MATH.md). The third column says how much of the numbered claim the Lean statement covers; "part" rows do not prove the claim as written.

| Lean name | Statement | READ-MATH |
|---|---|---|
| `dot_eq_length_sub_two_hamming` | For two codes of equal length n, the sign-code inner product equals n minus twice the popcount of their xor | Thm 4.1 |
| `hamming_le_length` | The Hamming distance is at most n | helper |
| `gold_beats_outside_radius` | If the gold key is within Hamming radius r of the query and another key is outside it, the gold key has the strictly larger score | Prop 1.4 |
| `margin_eq_two_hamming_gap` | The score margin between two keys is twice their gap in Hamming distance | helper |
| `sparsemax_plateau_threshold`, `sparsemax_threshold_unique` ([`Sparsemax.lean`](ReadMath/Sparsemax.lean)) | Integer fixed-point scores, `one` standing for 1.0. If the gold score leads every other by at least `one`, the threshold `a - one` makes the weights sum to `one`, and it is the only threshold that does | Prop 5.1, sparsemax case |
| `sparsemax_onehot_of_margin` | In that region the gold weight is `one` and every other weight is 0 | Prop 5.1, sparsemax case |
| `sparsemax_constant_on_margin_region` | Any two score vectors in that region get the same output, so every finite difference inside it is 0 | Prop 5.1, sparsemax case (the zero gradient, as constancy; no derivative is defined in Lean). The entmax15 and top-k cases are not proved |
| `chernoff_bit_law` ([`BitLaw.lean`](ReadMath/BitLaw.lean)) | Per-bit outcome D in {-1, 0, +1} with integer weights wm, w0, wp out of m, bits independent and identically distributed. For naturals 0 < u <= v: P(sum of D over n bits <= 0) <= ((wm v/u + w0 + wp u/v)/m)^n, stated cleared of fractions | **Part** of Thm 4.2: the pairwise tail bound in Chernoff form with a rational parameter. Its infimum over rational parameters is at most the `exp(-n delta^2 / 2)` of Thm 4.2, but that comparison (Hoeffding's lemma) needs the exponential and is not proved. Identically distributed bits only |
| `failWeight_eq_failSum`, `failWeight_total` | The recursion used above equals the weight summed over all 3^n outcome sequences with sum <= 0, and all weights total m^n | model check for the row above |
| `countP_any_le` | Union bound in counting form: outcomes on which some event of a list holds number at most the sum of the individual counts | **Part** of Thm 4.2: the union step, for a uniform finite sample space. It is not composed with `chernoff_bit_law` into one statement over N keys |
| `bit_law_instance` | p+ = 3/4, p- = 1/2 with independent agreements (weights 1, 4, 3 of 8), N = 4,096: at n = 164 bits, 4,095 times the pairwise failure probability is at most 1/20 | One worked cell, by kernel arithmetic. Not a table cell of READ-MATH: the exact figure there is 110 bits, Hoeffding's 363 |
| `weighted_gap_sq_le` ([`Separation.lean`](ReadMath/Separation.lean)) | For integer weights w and gaps d: (sum w d)^2 <= (sum w^2)(sum d^2) | **Part** of Thm 6.1: no weighting raises the exponent above J/2. The tail bound of Thm 6.1 (Hoeffding with unequal weights) is not proved |
| `weighted_gap_eq_at_gap_weights` | With w = d the three sums coincide, so the bound holds with equality | Thm 6.1, the optimum |

Thm 4.2 and Thm 6.1 in their exponential form are proved in the separate package [`formal-mathlib/`](../formal-mathlib/README.md), which depends on mathlib; this folder stays core-only. Not machine-checked from READ-MATH in either package: the exact bit table of 4.1, Thm 3.1 (rank bound), Prop 3.2, Prop 1.3, Prop 5.2, the entmax15 and top-k cases of Prop 5.1, the train-on-angle corollary of section 5, every other numbered claim except Thm 4.1, the radius form of Prop 1.4 and the rows above, and everything about real text. The rank bound needs mathlib; mathlib's build cache cannot be fetched from a cloud session (the cache host is refused by the session proxy), so such proofs have to be developed on a machine that can fetch it (Wick) and go in `formal-mathlib/`.

What this does not show: that any Rust or CUDA kernel computes these objects (that is a harness test, named in the unit's ORDER), or anything about recall on text. The Hamming statements are for exact sign codes of equal length; they say nothing about how keys are produced. The sparsemax statements are about the threshold form of sparsemax on integers, not about the in-house integer sparsemax code.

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
| Restored file | `formal/check.sh` | `formal check: PASS, 4 theorems, no sorry, standard axioms only` (26 theorems since the sparsemax, bit-law and separation files were added) | exit 0 |

Known limits of the check: the axiom probe names theorems as `ReadMath.<name>`, so a `theorem` in another namespace fails the check (it fails closed). `lemma` does not exist without mathlib; when mathlib is added, extend the probe to `lemma` in the same PR. `hamming` here is a count over a list of bits, not a machine-word popcount.

## Adding a statement

1. One file per claim under `ReadMath/`, imported from `ReadMath.lean`. Use the notation and statement number of the derivation it checks.
2. State the theorem first and open the PR with the ORDER that needs it; a statement with `sorry` does not pass the check and so does not count.
3. Finite, deterministic claims stay in core Lean. The queue from the math thread: the sparsemax plateau (a score margin of one or more gives a one-hot output and zero score gradient), the rank bound on a fixed-width additive memory, then the bit law and bundle capacity. Those need real analysis or probability: add mathlib with the first of them, pinned in `lake-manifest.json`, and keep `Hamming.lean` free of it.

## Planted defects for the added files (6 Dec 2026, Lean 4.28.0, Linux x86-64)

| Planted defect | Diagnostic | Result |
|---|---|---|
| `bit_law_instance` restated at 150 bits in place of 164 | `Tactic decide proved that the proposition ... is false` | exit 1 |
| Margin hypothesis of `sparsemax_threshold_unique` weakened to `z + one ≤ a + 1` | `ReadMath/Sparsemax.lean: omega could not prove the goal` | exit 1 |
| Restored files | `formal check: PASS, 26 theorems, no sorry, standard axioms only` | exit 0 |
