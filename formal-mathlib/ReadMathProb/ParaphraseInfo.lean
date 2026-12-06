module

/-
READ-MATH Theorem 6.1 (paraphrase information / separation bound), full exponential form.

`X i` is the per-coordinate margin: agreement of the query with the gold key minus agreement
with one distractor on coordinate `i`, so `X i ω ∈ [-1, 1]`. The weighted Hamming score ranks
the distractor at or above the gold key exactly when `∑ i, w i * X i ω ≤ 0`.
-/
public import Mathlib.Probability.Moments.SubGaussian

@[expose] public section

open MeasureTheory ProbabilityTheory Real
open scoped NNReal

namespace ReadMath

variable {Ω : Type*} {mΩ : MeasurableSpace Ω} {μ : Measure Ω} [IsProbabilityMeasure μ]
  {ι : Type*} [Fintype ι]

/-- Core weighted Hoeffding lower-tail bound. Independent coordinates with values in `[-1, 1]`,
any real weights, and a positive lower bound `m` on the weighted mean margin. Identical
distribution is not assumed. -/
theorem weighted_margin_tail {X : ι → Ω → ℝ} (w : ι → ℝ) {m : ℝ}
    (h_indep : iIndepFun X μ) (h_meas : ∀ i, AEMeasurable (X i) μ)
    (h_bdd : ∀ i, ∀ᵐ ω ∂μ, X i ω ∈ Set.Icc (-1 : ℝ) 1)
    (hm : 0 < m) (hle : m ≤ ∑ i, w i * μ[X i]) :
    μ.real {ω | ∑ i, w i * X i ω ≤ 0} ≤ exp (-m ^ 2 / (2 * ∑ i, w i ^ 2)) := by
  have hc : ((‖(1 : ℝ) - (-1)‖₊ / 2) ^ 2 : ℝ≥0) = 1 := by
    have h2 : ‖(1 : ℝ) - (-1)‖₊ = 2 := by
      rw [show (1 : ℝ) - (-1) = 2 by norm_num]
      exact NNReal.eq (by simp)
    rw [h2]
    norm_num
  have hsub : ∀ i ∈ (Finset.univ : Finset ι),
      HasSubgaussianMGF (fun ω ↦ -(w i) * (X i ω - μ[X i])) (‖w i‖₊ ^ 2) μ := by
    intro i _
    have h := hasSubgaussianMGF_of_mem_Icc (h_meas i) (h_bdd i)
    rw [hc] at h
    convert h.const_mul (-(w i)) using 1
    ext
    simp
    exact (mul_one (w i ^ 2)).symm
  have hind : ∀ c : ι → ℝ, iIndepFun (fun i ω ↦ -(w i) * (X i ω - c i)) μ := by
    intro c
    have hg : ∀ i, Measurable (fun x : ℝ ↦ -(w i) * (x - c i)) := fun i ↦ by fun_prop
    exact h_indep.comp (γ := fun _ ↦ ℝ) (fun i x ↦ -(w i) * (x - c i)) hg
  have hH := HasSubgaussianMGF.measure_sum_ge_le_of_iIndepFun
    (hind fun i ↦ μ[X i]) hsub hm.le
  have hsum : ((∑ i, ‖w i‖₊ ^ 2 : ℝ≥0) : ℝ) = ∑ i, w i ^ 2 := by simp
  rw [hsum] at hH
  refine le_trans (measureReal_mono ?_) hH
  intro ω hω
  simp only [Set.mem_ofPred_eq] at hω ⊢
  have hrew : ∑ i, -(w i) * (X i ω - μ[X i])
      = -(∑ i, w i * X i ω) + ∑ i, w i * μ[X i] := by
    rw [← Finset.sum_neg_distrib, ← Finset.sum_add_distrib]
    exact Finset.sum_congr rfl fun i _ ↦ by ring
  rw [hrew]
  linarith

/-- **READ-MATH Theorem 6.1, pairwise form.** With `E[X i] = δ i` and `∑ w i * δ i > 0`,
`P(∑ w i * X i ≤ 0) ≤ exp (-(∑ w i * δ i)² / (2 ∑ w i²))`. -/
theorem paraphrase_info_weighted {X : ι → Ω → ℝ} (w δ : ι → ℝ)
    (h_indep : iIndepFun X μ) (h_meas : ∀ i, AEMeasurable (X i) μ)
    (h_bdd : ∀ i, ∀ᵐ ω ∂μ, X i ω ∈ Set.Icc (-1 : ℝ) 1)
    (hδ : ∀ i, μ[X i] = δ i) (hpos : 0 < ∑ i, w i * δ i) :
    μ.real {ω | ∑ i, w i * X i ω ≤ 0}
      ≤ exp (-(∑ i, w i * δ i) ^ 2 / (2 * ∑ i, w i ^ 2)) := by
  refine weighted_margin_tail w h_indep h_meas h_bdd hpos (le_of_eq ?_)
  exact Finset.sum_congr rfl fun i _ ↦ by rw [hδ i]

/-- **READ-MATH Theorem 6.1, optimal weights.** With `w = δ` the bound is `exp (-J / 2)`,
`J = ∑ δ i²`. -/
theorem paraphrase_info_optimal {X : ι → Ω → ℝ} (δ : ι → ℝ)
    (h_indep : iIndepFun X μ) (h_meas : ∀ i, AEMeasurable (X i) μ)
    (h_bdd : ∀ i, ∀ᵐ ω ∂μ, X i ω ∈ Set.Icc (-1 : ℝ) 1)
    (hδ : ∀ i, μ[X i] = δ i) (hJ : 0 < ∑ i, δ i ^ 2) :
    μ.real {ω | ∑ i, δ i * X i ω ≤ 0} ≤ exp (-(∑ i, δ i ^ 2) / 2) := by
  have hsq : ∑ i, δ i * δ i = ∑ i, δ i ^ 2 :=
    Finset.sum_congr rfl fun i _ ↦ by ring
  have h := paraphrase_info_weighted δ δ h_indep h_meas h_bdd hδ (by rw [hsq]; exact hJ)
  rw [hsq] at h
  have hexp : -(∑ i, δ i ^ 2) ^ 2 / (2 * ∑ i, δ i ^ 2) = -(∑ i, δ i ^ 2) / 2 := by
    field_simp
  rwa [hexp] at h

/-- **READ-MATH Theorem 6.1, no weights beat `w ∝ δ`.** Cauchy–Schwarz: for every weight
vector the exponent's numerator-over-denominator is at most `J = ∑ δ i²`. -/
theorem paraphrase_info_cauchy_schwarz (w δ : ι → ℝ) :
    (∑ i, w i * δ i) ^ 2 / (∑ i, w i ^ 2) ≤ ∑ i, δ i ^ 2 := by
  refine div_le_of_le_mul₀ (Finset.sum_nonneg fun i _ ↦ sq_nonneg _)
    (Finset.sum_nonneg fun i _ ↦ sq_nonneg _) ?_
  rw [mul_comm]
  exact Finset.sum_mul_sq_le_sq_mul_sq Finset.univ w δ

/-- **READ-MATH Theorem 6.1, union form.** `κ` indexes the distractors (`N - 1` of them).
Each distractor has its own independent family across coordinates and weighted mean margin at
least `m > 0`; nothing is assumed about dependence between distractors. -/
theorem paraphrase_info_union {κ : Type*} [Fintype κ] {X : κ → ι → Ω → ℝ} (w : ι → ℝ) {m : ℝ}
    (h_indep : ∀ j, iIndepFun (X j) μ) (h_meas : ∀ j i, AEMeasurable (X j i) μ)
    (h_bdd : ∀ j i, ∀ᵐ ω ∂μ, X j i ω ∈ Set.Icc (-1 : ℝ) 1)
    (hm : 0 < m) (hle : ∀ j, m ≤ ∑ i, w i * μ[X j i]) :
    μ.real {ω | ∃ j, ∑ i, w i * X j i ω ≤ 0}
      ≤ (Fintype.card κ : ℝ) * exp (-m ^ 2 / (2 * ∑ i, w i ^ 2)) := by
  have hset : {ω | ∃ j, ∑ i, w i * X j i ω ≤ 0} = ⋃ j, {ω | ∑ i, w i * X j i ω ≤ 0} := by
    ext ω
    simp
  rw [hset]
  refine le_trans (measureReal_iUnion_fintype_le _) ?_
  have hsum : ∑ j : κ, μ.real {ω | ∑ i, w i * X j i ω ≤ 0}
      ≤ ∑ _j : κ, exp (-m ^ 2 / (2 * ∑ i, w i ^ 2)) :=
    Finset.sum_le_sum fun j _ ↦
      weighted_margin_tail w (h_indep j) (h_meas j) (h_bdd j) hm (hle j)
  simpa using hsum

end ReadMath
