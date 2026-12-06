/-
Read mechanism, statement 2: the sparsemax plateau (READ-MATH Prop 5.1,
sparsemax case).

Sparsemax of a score vector z is p_j = (z_j - tau)+ where tau is the threshold
at which the weights sum to one (Martins and Astudillo 2016). Scores here are
integers in fixed point: `one` is the integer that stands for 1.0, so the
weights sum to `one`. The score vector is split into the gold score `a` and the
list `zs` of all other scores.

What is proved: if the gold score leads every other score by at least `one`,
the threshold is forced to be `a - one`, the gold weight is `one` and every
other weight is 0; so the output is the same one-hot vector for every score
vector in that region, and any finite difference of the output inside the
region is 0. That is the "zero score gradient at a one-entry pick".

Core Lean only: no mathlib, no axioms beyond Lean's own, no `sorry`.
-/

namespace ReadMath

/-- The clipped excess (z - tau)+ : the sparsemax weight of score z at threshold tau. -/
def clip (z tau : Int) : Int := if 0 < z - tau then z - tau else 0

/-- Total weight of a list of scores at threshold tau. -/
def mass : List Int → Int → Int
  | [], _ => 0
  | z :: zs, tau => clip z tau + mass zs tau

/-- Weights are never negative. -/
theorem mass_nonneg : ∀ (zs : List Int) (tau : Int), 0 ≤ mass zs tau
  | [], _ => by simp [mass]
  | z :: zs, tau => by
      have ih := mass_nonneg zs tau
      simp only [mass, clip]
      split <;> omega

/-- Scores at or below the threshold carry no weight. -/
theorem mass_eq_zero_of_le :
    ∀ (zs : List Int) (tau : Int), (∀ z, z ∈ zs → z ≤ tau) → mass zs tau = 0
  | [], _, _ => by simp [mass]
  | z :: zs, tau, h => by
      have hz : z ≤ tau := h z (by simp)
      have ih := mass_eq_zero_of_le zs tau (fun w hw => h w (by simp [hw]))
      simp only [mass, clip, ih]
      split <;> omega

/-- Prop 5.1, existence. With a margin of at least `one`, the threshold
`a - one` satisfies the sparsemax constraint: the weights sum to `one`. -/
theorem sparsemax_plateau_threshold
    (a one : Int) (zs : List Int) (hone : 0 < one)
    (hmargin : ∀ z, z ∈ zs → z + one ≤ a) :
    clip a (a - one) + mass zs (a - one) = one := by
  have h0 := mass_eq_zero_of_le zs (a - one) (fun z hz => by have := hmargin z hz; omega)
  simp only [clip, h0]
  split <;> omega

/-- Prop 5.1, uniqueness. With a margin of at least `one`, any threshold at
which the weights sum to `one` equals `a - one`. -/
theorem sparsemax_threshold_unique
    (a one tau : Int) (zs : List Int) (hone : 0 < one)
    (hmargin : ∀ z, z ∈ zs → z + one ≤ a)
    (hsum : clip a tau + mass zs tau = one) :
    tau = a - one := by
  have hnn := mass_nonneg zs tau
  by_cases hlt : tau < a - one
  · -- threshold too low: the gold weight alone exceeds one
    simp only [clip] at hsum
    split at hsum <;> omega
  · -- threshold at least a - one: every other score is at or below it
    have h0 := mass_eq_zero_of_le zs tau (fun z hz => by have := hmargin z hz; omega)
    simp only [clip, h0] at hsum
    split at hsum <;> omega

/-- Prop 5.1, sparsemax case. With a margin of at least `one`, sparsemax is
one-hot on the gold entry: its weight is `one` and every other weight is 0. -/
theorem sparsemax_onehot_of_margin
    (a one tau : Int) (zs : List Int) (hone : 0 < one)
    (hmargin : ∀ z, z ∈ zs → z + one ≤ a)
    (hsum : clip a tau + mass zs tau = one) :
    clip a tau = one ∧ ∀ z, z ∈ zs → clip z tau = 0 := by
  have ht := sparsemax_threshold_unique a one tau zs hone hmargin hsum
  subst ht
  refine ⟨?_, ?_⟩
  · simp only [clip]; split <;> omega
  · intro z hz
    have := hmargin z hz
    simp only [clip]; split <;> omega

/-- Prop 5.1, zero gradient. Two score vectors that both have a margin of at
least `one` get the same sparsemax output (gold weight `one`, all others 0),
whatever their scores are. The output is constant on the margin region, so
every finite difference inside it is 0. No derivative is defined here; that the
Jacobian of real-valued sparsemax vanishes on the interior is the paper step. -/
theorem sparsemax_constant_on_margin_region
    (a a' one tau tau' : Int) (zs zs' : List Int) (hone : 0 < one)
    (hmargin : ∀ z, z ∈ zs → z + one ≤ a)
    (hmargin' : ∀ z, z ∈ zs' → z + one ≤ a')
    (hsum : clip a tau + mass zs tau = one)
    (hsum' : clip a' tau' + mass zs' tau' = one) :
    clip a tau - clip a' tau' = 0 ∧
      (∀ z, z ∈ zs → clip z tau = 0) ∧ (∀ z, z ∈ zs' → clip z tau' = 0) := by
  have h := sparsemax_onehot_of_margin a one tau zs hone hmargin hsum
  have h' := sparsemax_onehot_of_margin a' one tau' zs' hone hmargin' hsum'
  exact ⟨by omega, h.2, h'.2⟩

end ReadMath
