module

/-
READ-MATH Theorem 4.2 (bit law), union form over the `N - 1` distractors, and the
code-length corollary `n ≥ 2 log (N / ε) / δ²`.

`κ` indexes the distractors. Each distractor `j` has its own family `X j i` that is independent
across bits `i`; nothing is assumed about dependence between distractors.
-/
public import ReadMathProb.BitLawPairwise

@[expose] public section

open MeasureTheory ProbabilityTheory Real

namespace ReadMath

variable {Ω : Type*} {mΩ : MeasurableSpace Ω} {μ : Measure Ω} [IsProbabilityMeasure μ]
  {ι : Type*} [Fintype ι] {κ : Type*} [Fintype κ]

/-- **READ-MATH Theorem 4.2, union form.** Top-1 by Hamming score fails with probability at most
`(N - 1) * exp (-n δ² / 2)`, where `N - 1 = Fintype.card κ` and `n = Fintype.card ι`. -/
theorem bit_law_union {X : κ → ι → Ω → ℝ} {δ : ℝ}
    (h_indep : ∀ j, iIndepFun (X j) μ) (h_meas : ∀ j i, AEMeasurable (X j i) μ)
    (h_bdd : ∀ j i, ∀ᵐ ω ∂μ, X j i ω ∈ Set.Icc (-1 : ℝ) 1)
    (hδ : 0 < δ) (hmean : ∀ j, (Fintype.card ι : ℝ) * δ ≤ ∑ i, μ[X j i]) :
    μ.real {ω | ∃ j, ∑ i, X j i ω ≤ 0}
      ≤ (Fintype.card κ : ℝ) * exp (-(Fintype.card ι : ℝ) * δ ^ 2 / 2) := by
  have hset : {ω | ∃ j, ∑ i, X j i ω ≤ 0} = ⋃ j, {ω | ∑ i, X j i ω ≤ 0} := by
    ext ω
    simp
  rw [hset]
  refine le_trans (measureReal_iUnion_fintype_le _) ?_
  have hsum : ∑ j : κ, μ.real {ω | ∑ i, X j i ω ≤ 0}
      ≤ ∑ _j : κ, exp (-(Fintype.card ι : ℝ) * δ ^ 2 / 2) :=
    Finset.sum_le_sum fun j _ ↦
      bit_law_pairwise (h_indep j) (h_meas j) (h_bdd j) hδ (hmean j)
  simpa using hsum

/-- **READ-MATH Theorem 4.2, corollary.** With `N` keys (`N - 1` distractors) and
`n ≥ 2 log (N / ε) / δ²` bits, top-1 fails with probability at most `ε`. -/
theorem bit_law_union_le_eps {X : κ → ι → Ω → ℝ} {δ ε : ℝ} {N : ℕ}
    (h_indep : ∀ j, iIndepFun (X j) μ) (h_meas : ∀ j i, AEMeasurable (X j i) μ)
    (h_bdd : ∀ j i, ∀ᵐ ω ∂μ, X j i ω ∈ Set.Icc (-1 : ℝ) 1)
    (hδ : 0 < δ) (hmean : ∀ j, (Fintype.card ι : ℝ) * δ ≤ ∑ i, μ[X j i])
    (hN : Fintype.card κ + 1 = N) (hε : 0 < ε)
    (hn : 2 * log (N / ε) / δ ^ 2 ≤ (Fintype.card ι : ℝ)) :
    μ.real {ω | ∃ j, ∑ i, X j i ω ≤ 0} ≤ ε := by
  refine le_trans (bit_law_union h_indep h_meas h_bdd hδ hmean) ?_
  have hNpos : (0 : ℝ) < N := by
    have : 0 < N := by omega
    exact_mod_cast this
  have hKN : (Fintype.card κ : ℝ) ≤ N := by
    have : Fintype.card κ ≤ N := by omega
    exact_mod_cast this
  have hδ2 : 0 < δ ^ 2 := by positivity
  have hlog : log (N / ε) ≤ (Fintype.card ι : ℝ) * δ ^ 2 / 2 := by
    rw [div_le_iff₀ hδ2] at hn
    linarith
  have hexp : exp (-(Fintype.card ι : ℝ) * δ ^ 2 / 2) ≤ ε / N := by
    have h1 : exp (-(Fintype.card ι : ℝ) * δ ^ 2 / 2) ≤ exp (-log (N / ε)) :=
      exp_le_exp.mpr (by linarith)
    have h2 : exp (-log (N / ε)) = ε / N := by
      rw [exp_neg, exp_log (div_pos hNpos hε), inv_div]
    rwa [h2] at h1
  calc (Fintype.card κ : ℝ) * exp (-(Fintype.card ι : ℝ) * δ ^ 2 / 2)
      ≤ (N : ℝ) * (ε / N) :=
        mul_le_mul hKN hexp (exp_pos _).le hNpos.le
    _ = ε := by field_simp

end ReadMath
