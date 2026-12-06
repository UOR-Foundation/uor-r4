/-
Read mechanism, statement 1: the Hamming score identity, and the radius form
of exact recall that follows from it.

Notation follows docs/program/READ-MATH.md (Thm 4.1 and Prop 1.4): keys and
queries are sign codes of length n, stored as bits (`true` is +1, `false` is -1).
`dot a b` is the sign-code inner product <a, b>. `hamming a b` is the number of
positions where the codes differ, which is popcount (a xor b).

Core Lean only: no mathlib, no axioms beyond Lean's own, no `sorry`.
-/

namespace ReadMath

/-- Sign-code inner product: +1 where the bits agree, -1 where they differ. -/
def dot : List Bool → List Bool → Int
  | a :: as, b :: bs => (if a = b then 1 else -1) + dot as bs
  | _, _ => 0

/-- Hamming distance: popcount of the bitwise xor. -/
def hamming : List Bool → List Bool → Nat
  | a :: as, b :: bs => (if (a ^^ b) = true then 1 else 0) + hamming as bs
  | _, _ => 0

/-- Thm 4.1. For codes of equal length n, <a, b> = n - 2 * popcount (a xor b). -/
theorem dot_eq_length_sub_two_hamming :
    ∀ (a b : List Bool), a.length = b.length →
      dot a b = (a.length : Int) - 2 * (hamming a b : Int)
  | [], [], _ => by simp [dot, hamming]
  | [], _ :: _, h => by simp at h
  | _ :: _, [], h => by simp at h
  | x :: as, y :: bs, h => by
      have ih := dot_eq_length_sub_two_hamming as bs (by simpa using h)
      cases x <;> cases y <;> simp [dot, hamming, ih] <;> omega

/-- The distance never exceeds the code length. -/
theorem hamming_le_length :
    ∀ (a b : List Bool), a.length = b.length → hamming a b ≤ a.length
  | [], [], _ => by simp [hamming]
  | [], _ :: _, h => by simp at h
  | _ :: _, [], h => by simp at h
  | x :: as, y :: bs, h => by
      have ih := hamming_le_length as bs (by simpa using h)
      cases x <;> cases y <;> simp [hamming] <;> omega

/-- Prop 1.4, radius form. If the gold key lies within Hamming radius r of the
query and another key lies outside it, the gold key has the strictly larger
score, so a top-1 read by score never returns that other key. -/
theorem gold_beats_outside_radius
    (q kg kj : List Bool) (r : Nat)
    (hg : q.length = kg.length) (hj : q.length = kj.length)
    (hin : hamming q kg ≤ r) (hout : r < hamming q kj) :
    dot q kj < dot q kg := by
  rw [dot_eq_length_sub_two_hamming q kg hg, dot_eq_length_sub_two_hamming q kj hj]
  omega

/-- The read margin in score units is twice the gap in Hamming distance. -/
theorem margin_eq_two_hamming_gap
    (q kg kj : List Bool)
    (hg : q.length = kg.length) (hj : q.length = kj.length) :
    dot q kg - dot q kj = 2 * ((hamming q kj : Int) - (hamming q kg : Int)) := by
  rw [dot_eq_length_sub_two_hamming q kg hg, dot_eq_length_sub_two_hamming q kj hj]
  omega

end ReadMath
