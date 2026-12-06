module

/-
READ-MATH Theorem 4.2 (bit law), pairwise form with the full exponential.

`X i` is agreement with the gold key minus agreement with one distractor on bit `i`, so
`X i ω ∈ [-1, 1]`. The distractor ties or beats the gold key exactly when `∑ i, X i ω ≤ 0`.
This is Theorem 6.1 with all weights equal to one.
-/
public import ReadMathProb.ParaphraseInfo

@[expose] public section

open MeasureTheory ProbabilityTheory Real

namespace ReadMath

variable {Ω : Type*} {mΩ : MeasurableSpace Ω} {μ : Measure Ω} [IsProbabilityMeasure μ]
  {ι : Type*} [Fintype ι]

/-- **READ-MATH Theorem 4.2, pairwise form.** `n = Fintype.card ι` independent bits, not
necessarily identically distributed, with mean margins summing to at least `n * δ`, `δ > 0`.
Then `P(∑ X i ≤ 0) ≤ exp (-n δ² / 2)`. -/
theorem bit_law_pairwise {X : ι → Ω → ℝ} {δ : ℝ}
    (h_indep : iIndepFun X μ) (h_meas : ∀ i, AEMeasurable (X i) μ)
    (h_bdd : ∀ i, ∀ᵐ ω ∂μ, X i ω ∈ Set.Icc (-1 : ℝ) 1)
    (hδ : 0 < δ) (hmean : (Fintype.card ι : ℝ) * δ ≤ ∑ i, μ[X i]) :
    μ.real {ω | ∑ i, X i ω ≤ 0} ≤ exp (-(Fintype.card ι : ℝ) * δ ^ 2 / 2) := by
  rcases Nat.eq_zero_or_pos (Fintype.card ι) with h0 | hpos
  · rw [h0]
    simp only [Nat.cast_zero, neg_zero, zero_mul, zero_div, exp_zero]
    exact measureReal_le_one
  · have hn : (0 : ℝ) < Fintype.card ι := by exact_mod_cast hpos
    have h := weighted_margin_tail (μ := μ) (X := X) (fun _ ↦ (1 : ℝ))
      (m := (Fintype.card ι : ℝ) * δ) h_indep h_meas h_bdd (mul_pos hn hδ) (by simpa using hmean)
    have hexp : -((Fintype.card ι : ℝ) * δ) ^ 2 / (2 * ∑ _i : ι, (1 : ℝ) ^ 2)
        = -(Fintype.card ι : ℝ) * δ ^ 2 / 2 := by
      simp only [one_pow, Finset.sum_const, Finset.card_univ, nsmul_eq_mul, mul_one]
      field_simp
    rw [hexp] at h
    simpa using h

end ReadMath
