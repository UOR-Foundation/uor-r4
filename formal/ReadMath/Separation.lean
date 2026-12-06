/-
Read mechanism, statement 4: the weighting step of the separation bound
(READ-MATH Thm 6.1).

Thm 6.1 bounds the failure of a weighted Hamming read by
(N-1) * exp(-(sum w_i d_i)^2 / (2 * sum w_i^2)), where d_i is the agreement
gap of coordinate i, and says no weighting beats J = sum d_i^2.

What is proved here is the second half, for integer weights w and gaps d
(so for rational gaps after scaling to a common denominator, not for real ones),

    (sum w_i d_i)^2 <= (sum w_i^2) * (sum d_i^2),

so the exponent (sum w d)^2 / (2 sum w^2) never exceeds J / 2, with equality
at w = d (equality for every w proportional to d is not proved). The tail bound itself (Hoeffding) is not proved in this file; see
`BitLaw.lean` for the machine-checked tail bound in the equal-weight case with
identically distributed bits.

A coordinate is a pair (w, d). Core Lean only: no mathlib, no `sorry`.
-/

namespace ReadMath

/-- Sum of squared weights. -/
def sumWW : List (Int × Int) → Int
  | [] => 0
  | (w, _) :: l => w * w + sumWW l

/-- J: the sum of squared agreement gaps. -/
def sumDD : List (Int × Int) → Int
  | [] => 0
  | (_, d) :: l => d * d + sumDD l

/-- The weighted gap: sum of w_i * d_i. -/
def sumWD : List (Int × Int) → Int
  | [] => 0
  | (w, d) :: l => w * d + sumWD l

theorem int_mul_self_nonneg (w : Int) : 0 ≤ w * w := by
  rcases Int.le_total 0 w with h | h
  · exact Int.mul_nonneg h h
  · exact Int.mul_nonneg_of_nonpos_of_nonpos h h

theorem sumWW_nonneg : ∀ (l : List (Int × Int)), 0 ≤ sumWW l
  | [] => by simp [sumWW]
  | (w, _) :: l => by
      have h1 := sumWW_nonneg l
      have h2 := int_mul_self_nonneg w
      simp only [sumWW]; omega

/-- If all weights are zero the weighted gap is zero. -/
theorem sumWD_eq_zero_of_sumWW_eq_zero :
    ∀ (l : List (Int × Int)), sumWW l = 0 → sumWD l = 0
  | [], _ => by simp [sumWD]
  | (w, d) :: l, h => by
      have h1 := sumWW_nonneg l
      have h2 := int_mul_self_nonneg w
      simp only [sumWW] at h
      have hw : w * w = 0 := by omega
      have hl : sumWW l = 0 := by omega
      have hw0 : w = 0 := by
        rcases Int.mul_eq_zero.mp hw with h | h <;> exact h
      have ih := sumWD_eq_zero_of_sumWW_eq_zero l hl
      simp [sumWD, hw0, ih]

/-- The sum over coordinates of (t * w_i - u * d_i)^2, expanded; it is never negative. -/
theorem quad_nonneg (t u : Int) :
    ∀ (l : List (Int × Int)), 0 ≤ t * t * sumWW l - 2 * (t * u * sumWD l) + u * u * sumDD l
  | [] => by simp [sumWW, sumWD, sumDD]
  | (w, d) :: l => by
      have ih := quad_nonneg t u l
      have hsq : 0 ≤ (t * w - u * d) * (t * w - u * d) := int_mul_self_nonneg _
      simp only [sumWW, sumWD, sumDD]
      grind

/-- Thm 6.1, weighting step (Cauchy-Schwarz). For any weights,
(sum w d)^2 <= (sum w^2) * J. No weighting raises the exponent above J / 2. -/
theorem weighted_gap_sq_le (l : List (Int × Int)) :
    sumWD l * sumWD l ≤ sumWW l * sumDD l := by
  have hA := sumWW_nonneg l
  by_cases hA0 : sumWW l = 0
  · have hs := sumWD_eq_zero_of_sumWW_eq_zero l hA0
    simp [hA0, hs]
  · have h1 := quad_nonneg (sumWD l) (sumWW l) l
    have hpos : 0 < sumWW l := by omega
    have h3 : 0 ≤ sumWW l * (sumWW l * sumDD l - sumWD l * sumWD l) := by grind
    have h4 := Int.nonneg_of_mul_nonneg_right h3 hpos
    omega

/-- Thm 6.1, the optimum. With weights equal to the gaps the three sums coincide,
so the bound above holds with equality: the exponent equals J / 2. -/
theorem weighted_gap_eq_at_gap_weights :
    ∀ (ds : List Int),
      sumWD (ds.map fun d => (d, d)) = sumDD (ds.map fun d => (d, d)) ∧
      sumWW (ds.map fun d => (d, d)) = sumDD (ds.map fun d => (d, d))
  | [] => by simp [sumWD, sumDD, sumWW]
  | d :: ds => by
      have ih := weighted_gap_eq_at_gap_weights ds
      simp only [List.map, sumWD, sumDD, sumWW]
      omega

end ReadMath
