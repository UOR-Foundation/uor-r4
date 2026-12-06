# formal-mathlib: probability statements checked against mathlib

A second Lake package, separate from the core-only `formal/`. It machine-checks the full
exponential forms of two theorems of [READ-MATH](../docs/program/READ-MATH.md) with Lean 4 and
mathlib: Theorem 4.2 (bit law) and Theorem 6.1 (paraphrase information). `formal/` stays
dependency-free; nothing here is imported by it. The core-only package (see [../formal/README.md](../formal/README.md)) holds the exponential-free Chernoff form of the bit law and the integer Cauchy–Schwarz step; this package holds the full exponential forms.

Pinned: mathlib `v4.36.0`, Lean `leanprover/lean4:v4.36.0` (the toolchain that mathlib tag pins).

## What is checked

`X i ω` is the per-coordinate margin: agreement of the query with the gold key minus agreement
with one distractor on coordinate `i`, a real number in `[-1, 1]`. A distractor ties or beats
the gold key exactly when its (weighted) margin sum is `≤ 0`. `μ` is a probability measure,
`ι` a finite type of coordinates (`n = Fintype.card ι`), `κ` a finite type of distractors
(`N - 1 = Fintype.card κ`). All probabilities are `μ.real`, real numbers.

| Lean name (`ReadMath.`) | Plain statement | READ-MATH | Hypotheses beyond the plain statement |
|---|---|---|---|
| `weighted_margin_tail` | Independent `X i ∈ [-1, 1]`, real weights `w`, `0 < m ≤ Σ w_i E[X_i]`: `P(Σ w_i X_i ≤ 0) ≤ exp(−m² / (2 Σ w_i²))`. | core of 6.1 and 4.2 | each `X i` a.e.-measurable; bounds hold almost surely |
| `paraphrase_info_weighted` | With `E[X_i] = δ_i` and `Σ w_i δ_i > 0`: `P(Σ w_i X_i ≤ 0) ≤ exp(−(Σ w_i δ_i)² / (2 Σ w_i²))`. | 6.1, pairwise | same two |
| `paraphrase_info_optimal` | With `w = δ` and `J = Σ δ_i² > 0`: `P(Σ δ_i X_i ≤ 0) ≤ exp(−J / 2)`. | 6.1, optimal weights | same two |
| `paraphrase_info_cauchy_schwarz` | For every `w`, `δ`: `(Σ w_i δ_i)² / Σ w_i² ≤ Σ δ_i²`. | 6.1, "minimised at `w ∝ δ`" | none (pure algebra; true also when `w = 0`, where Lean's `x / 0 = 0`) |
| `paraphrase_info_union` | `N − 1` distractors, each with weighted mean margin `≥ m > 0`: `P(∃ j, Σ w_i X_{j,i} ≤ 0) ≤ (N − 1) exp(−m² / (2 Σ w_i²))`. | 6.1, union | same two, per distractor; no independence between distractors |
| `bit_law_pairwise` | Independent `X i ∈ [-1, 1]`, `δ > 0`, `Σ E[X_i] ≥ n δ`: `P(Σ X_i ≤ 0) ≤ exp(−n δ² / 2)`. | 4.2, pairwise | same two |
| `bit_law_union` | `N − 1` distractors, each as above: `P(∃ j, Σ X_{j,i} ≤ 0) ≤ (N − 1) exp(−n δ² / 2)`. | 4.2 | same two, per distractor; no independence between distractors |
| `bit_law_union_le_eps` | If also `0 < ε` and `n ≥ 2 log(N / ε) / δ²`, that probability is `≤ ε`. | 4.2, code length | `Fintype.card κ + 1 = N` |

Notes on the statements.

- Identical distribution is never assumed. Each coordinate may have its own law.
- The mean hypothesis is `n δ ≤ Σ E[X_i]`, not `=`. This is weaker than equality, so the
  theorem covers the equality case and more.
- No "weights not all zero" hypothesis is needed: `Σ w_i δ_i > 0` already forces it.
- `n = 0` is allowed in `bit_law_pairwise`: the bound is then `1`.
- Measurability is the only hypothesis added to Thm 4.2. It is a.e.-measurability, the weakest
  form mathlib's Hoeffding lemma accepts. Thm 6.1 also needs `Σ w_i δ_i > 0`, which READ-MATH's
  first statement of it omitted and without which it is false (take `w = −δ`, one coordinate,
  `X ≡ 1`: the failure probability is 1, the claimed bound `exp(−1/2)`). Writing the Lean
  statement is what exposed this; READ-MATH now states the condition.
- The proofs use mathlib's `hasSubgaussianMGF_of_mem_Icc` (Hoeffding's lemma) and
  `HasSubgaussianMGF.measure_sum_ge_le_of_iIndepFun` (Hoeffding's inequality) from
  `Mathlib/Probability/Moments/SubGaussian.lean`, applied to `−w_i (X_i − E[X_i])`.

## Run it

Mathlib's prebuilt cache cannot be fetched from a cloud session (the session proxy refuses the
cache host), so run this on Wick or let CI run it
(`.github/workflows/formal-mathlib.yml`, on changes under `formal-mathlib/`, not a required check).

```bash
ssh wick
cd <a checkout of this repository>
TMPDIR=~/work/claude/formal-mathlib/tmp formal-mathlib/check.sh
```

`check.sh` fetches mathlib's prebuilt cache (`lake exe cache get`), builds with `--wfail`,
refuses `sorry`, `axiom`, `lemma`, `private`/`protected`/`public theorem` spellings, a
`theorem` that does not start its line and `skipKernelTC`, requires the probed names to equal
the eight in the table above, runs `#print axioms` on every `theorem`, and fails on any axiom other than `propext`,
`Classical.choice`, `Quot.sound`, on a missing axiom report, or on zero theorems. Mathlib is
never built from source. Wick's `/tmp` has a quota, so point `TMPDIR` at a work folder.
`elan` is in `~/.elan/bin`; the script adds it to `PATH` if `lake` is not already there.

Last line of a passing run:

```
formal-mathlib check: PASS, 8 theorems, no sorry, standard axioms only
```

## Measured cost (Wick, 6 Dec 2026)

From an empty copy of this folder and an empty cache directory, toolchain already installed:

| Step | Wall clock |
|---|---|
| `lake exe cache get` (clones mathlib and 7 dependencies, downloads and unpacks 9,117 files) | 73 s |
| `check.sh` (cache already present, build 3 files, axiom probe) | 15 s |
| Total | 88 s |

A repeat `check.sh` with everything in place takes 10 s. Disk: the downloaded cache is 458 MB,
the unpacked `.lake` is 7.4 GB (mathlib 7.0 GB), the Lean v4.36.0 toolchain is 3.1 GB. The
toolchain download is not in the 88 s.

## Planted defects (gate quality)

Each defect was planted alone on Wick, `check.sh` run, and the file restored; the restored tree
passes.

| Defect | Result | Diagnostic |
|---|---|---|
| Drop the factor 2: `bit_law_pairwise` claims `exp(−n δ²)` | exit 1 | `error: ReadMathProb/BitLawPairwise.lean:41:4: Type mismatch: After simplification, term` |
| Drop the independence hypothesis from `bit_law_pairwise` | exit 1 | `error: ReadMathProb/BitLawPairwise.lean:35:38: Unknown identifier 'h_indep'` |
| Replace the Cauchy–Schwarz proof by `sorry` | exit 1 | `warning: ReadMathProb/ParaphraseInfo.lean:91:8: declaration uses 'sorry'`, then `error: build failed` |
| Spell a statement `lemma` (would escape the axiom probe) | exit 1 | `formal-mathlib check: FAIL, declare statements as plain top-level 'theorem' ...` |

The first two fail because the proof no longer type-checks, not because Lean proves the altered
statement false. A statement that is false but still provable from wrong hypotheses is outside
what this check can see; the hypotheses in the table above are what a reader must agree with.

## Not machine-checked

- The modelling step: that the Hamming-score read fails exactly when some margin sum is `≤ 0`,
  and that bit agreements of a real trunk are independent across coordinates. Independence is a
  hypothesis here; READ-MATH §6 and harness H-A test it, Lean does not.
- The derivation of `X i` from `p₊`, `p₋` (that `E[X_i] = p₊,i − p₋,i`). The theorems take the
  means as given.
- Tightness: that `w ∝ δ` attains the minimum is checked only as the inequality
  `paraphrase_info_cauchy_schwarz` plus the value at `w = δ`; no lower bound on the failure
  probability is proved.
- Every other numbered statement of READ-MATH. `formal/` covers the exact combinatorial ones.
