/-
Read mechanism, statement 3: the bit law (READ-MATH Thm 4.2), in a form with
no exponential.

Setting. A query code of n bits is compared with the gold key and with one
distractor key. For each bit let D = (agrees with gold) - (agrees with
distractor), a value in {-1, 0, +1}. The bits are independent and identically
distributed: D = -1, 0, +1 with probabilities wm/m, w0/m, wp/m, where
m = wm + w0 + wp. If the two agreements are independent with probabilities
p+ and p-, then wm/m = (1-p+)p-, wp/m = p+(1-p-). Top-1 picks the distractor,
or ties, exactly when the sum of D over the n bits is at most 0.

`failWeight wm w0 wp n n 0` is the total weight of the bit outcomes with
sum D <= 0, out of m^n (`failWeight_eq_failSum` shows it is that sum over all
3^n outcome sequences, and `failWeight_total` that the weights total m^n).

What is proved (`chernoff_bit_law`): for any natural numbers 0 < u <= v,

    P(distractor wins or ties) <= ((wm * v/u + w0 + wp * u/v) / m)^n.

This is the Chernoff bound with t = u/v. Its infimum over rational t is
(w0/m + 2 sqrt(wm wp)/m)^n, that is (P(D=0) + 2 sqrt(P(D=-1) P(D=+1)))^n; the
best t = sqrt(wm/wp) is in general irrational, so the infimum is approached,
not attained. That infimum is at most the exp(-n delta^2 / 2) of Thm 4.2, with
delta = P(D=+1) - P(D=-1), by Hoeffding's lemma. That last comparison
needs the exponential and is NOT proved here; the Lean statement is the
stronger bound, stated with rational numbers only.

`countP_any_le` is the union bound in counting form: the outcomes on which
some distractor wins number at most the sum over distractors.

`bit_law_instance` is one worked cell: p+ = 3/4, p- = 1/2, N = 4096.

Core Lean only: no mathlib, no axioms beyond Lean's own, no `sorry`.
-/

namespace ReadMath

/-- Weight of the outcomes of k further bits for which the running total t of
(D + 1) ends at or below c. With c = n and t = 0 this is "sum of D is at most 0". -/
def failWeight (wm w0 wp c : Nat) : Nat → Nat → Nat
  | 0, t => if t ≤ c then 1 else 0
  | k + 1, t =>
      wm * failWeight wm w0 wp c k t + w0 * failWeight wm w0 wp c k (t + 1)
        + wp * failWeight wm w0 wp c k (t + 2)

/-- The weights of all outcomes of k bits total (wm + w0 + wp)^k. -/
theorem failWeight_total (wm w0 wp c : Nat) :
    ∀ (k t : Nat), t + 2 * k ≤ c → failWeight wm w0 wp c k t = (wm + w0 + wp) ^ k
  | 0, t, h => by simp [failWeight]; omega
  | k + 1, t, h => by
      have h0 := failWeight_total wm w0 wp c k t (by omega)
      have h1 := failWeight_total wm w0 wp c k (t + 1) (by omega)
      have h2 := failWeight_total wm w0 wp c k (t + 2) (by omega)
      simp only [failWeight, h0, h1, h2, Nat.pow_succ]
      grind

/-- The indicator of "t <= c" is at most (u/v)^(t-c) when u <= v, cleared of fractions. -/
theorem chernoff_base (u v c t : Nat) (huv : u ≤ v) :
    (if t ≤ c then 1 else 0) * u ^ c * v ^ t ≤ u ^ t * v ^ c := by
  split
  · rename_i htc
    obtain ⟨d, rfl⟩ := Nat.exists_eq_add_of_le htc
    have hd : u ^ d ≤ v ^ d := Nat.pow_le_pow_left huv d
    have : u ^ t * u ^ d * v ^ t ≤ u ^ t * v ^ d * v ^ t :=
      Nat.mul_le_mul_right _ (Nat.mul_le_mul_left _ hd)
    simp only [Nat.pow_add, Nat.one_mul]
    grind
  · simp

/-- Chernoff bound for a general running total, cleared of fractions. -/
theorem chernoff_general (wm w0 wp c u v : Nat) (huv : u ≤ v) :
    ∀ (k t : Nat),
      failWeight wm w0 wp c k t * u ^ c * v ^ (t + 2 * k)
        ≤ u ^ t * v ^ c * (wm * (v * v) + w0 * (u * v) + wp * (u * u)) ^ k
  | 0, t => by
      simpa [failWeight] using chernoff_base u v c t huv
  | k + 1, t => by
      have h0 := chernoff_general wm w0 wp c u v huv k t
      have h1 := chernoff_general wm w0 wp c u v huv k (t + 1)
      have h2 := chernoff_general wm w0 wp c u v huv k (t + 2)
      have e0 := Nat.mul_le_mul_left (wm * (v * v)) h0
      have e1 := Nat.mul_le_mul_left (w0 * v) h1
      have e2 := Nat.mul_le_mul_left wp h2
      have e := Nat.add_le_add (Nat.add_le_add e0 e1) e2
      simp only [failWeight]
      have hl : (wm * failWeight wm w0 wp c k t + w0 * failWeight wm w0 wp c k (t + 1)
            + wp * failWeight wm w0 wp c k (t + 2)) * u ^ c * v ^ (t + 2 * (k + 1))
          = wm * (v * v) * (failWeight wm w0 wp c k t * u ^ c * v ^ (t + 2 * k))
            + w0 * v * (failWeight wm w0 wp c k (t + 1) * u ^ c * v ^ (t + 1 + 2 * k))
            + wp * (failWeight wm w0 wp c k (t + 2) * u ^ c * v ^ (t + 2 + 2 * k)) := by
        have p0 : v ^ (t + 2 * (k + 1)) = v ^ (t + 2 * k) * (v * v) := by
          rw [show t + 2 * (k + 1) = (t + 2 * k) + 2 by omega, Nat.pow_add]; grind
        have p1 : v ^ (t + 1 + 2 * k) = v ^ (t + 2 * k) * v := by
          rw [show t + 1 + 2 * k = (t + 2 * k) + 1 by omega, Nat.pow_succ]
        have p2 : v ^ (t + 2 + 2 * k) = v ^ (t + 2 * k) * (v * v) := by
          rw [show t + 2 + 2 * k = (t + 2 * k) + 2 by omega, Nat.pow_add]; grind
        rw [p0, p1, p2]; grind
      have hr : wm * (v * v) * (u ^ t * v ^ c * (wm * (v * v) + w0 * (u * v) + wp * (u * u)) ^ k)
            + w0 * v * (u ^ (t + 1) * v ^ c * (wm * (v * v) + w0 * (u * v) + wp * (u * u)) ^ k)
            + wp * (u ^ (t + 2) * v ^ c * (wm * (v * v) + w0 * (u * v) + wp * (u * u)) ^ k)
          = u ^ t * v ^ c * (wm * (v * v) + w0 * (u * v) + wp * (u * u)) ^ (k + 1) := by
        have q1 : u ^ (t + 1) = u ^ t * u := Nat.pow_succ ..
        have q2 : u ^ (t + 2) = u ^ t * (u * u) := by rw [Nat.pow_add]; grind
        rw [q1, q2, Nat.pow_succ]; grind
      rw [hl, ← hr]; exact e

/-- Thm 4.2, tail bound without an exponential. For 0 < u <= v,
failWeight * (u v)^n <= (wm v^2 + w0 u v + wp u^2)^n,
that is P <= ((wm v/u + w0 + wp u/v) / m)^n, with P = failWeight / m^n the
probability that the sum of D over n bits is at most 0. -/
theorem chernoff_bit_law (wm w0 wp n u v : Nat) (hu : 0 < u) (huv : u ≤ v) :
    failWeight wm w0 wp n n 0 * (u * v) ^ n
      ≤ (wm * (v * v) + w0 * (u * v) + wp * (u * u)) ^ n := by
  have h := chernoff_general wm w0 wp n u v huv n 0
  have hv : 0 < v ^ n := Nat.pow_pos (by omega)
  apply Nat.le_of_mul_le_mul_right _ hv
  have e1 : failWeight wm w0 wp n n 0 * (u * v) ^ n * v ^ n
      = failWeight wm w0 wp n n 0 * u ^ n * v ^ (0 + 2 * n) := by
    rw [Nat.mul_pow, show 0 + 2 * n = n + n by omega, Nat.pow_add]; grind
  rw [e1]
  have e2 : u ^ 0 * v ^ n * (wm * (v * v) + w0 * (u * v) + wp * (u * u)) ^ n
      = (wm * (v * v) + w0 * (u * v) + wp * (u * u)) ^ n * v ^ n := by grind
  rw [← e2]; exact h

/-- All outcome sequences of k bits; each outcome is D + 1 in {0, 1, 2}. -/
def seqs : Nat → List (List Nat)
  | 0 => [[]]
  | k + 1 => (seqs k).map (0 :: ·) ++ (seqs k).map (1 :: ·) ++ (seqs k).map (2 :: ·)

/-- Weight of one outcome sequence: the product of its per-bit weights. -/
def seqWeight (wm w0 wp : Nat) : List Nat → Nat
  | [] => 1
  | e :: s => (if e = 0 then wm else if e = 1 then w0 else wp) * seqWeight wm w0 wp s

/-- Sum of (D + 1) over a sequence. -/
def seqTotal : List Nat → Nat
  | [] => 0
  | e :: s => e + seqTotal s

/-- Total weight of the sequences in L whose total, started at t, ends at or below c. -/
def failSum (wm w0 wp c t : Nat) : List (List Nat) → Nat
  | [] => 0
  | s :: L => (if t + seqTotal s ≤ c then seqWeight wm w0 wp s else 0) + failSum wm w0 wp c t L

theorem failSum_append (wm w0 wp c t : Nat) :
    ∀ (L M : List (List Nat)),
      failSum wm w0 wp c t (L ++ M) = failSum wm w0 wp c t L + failSum wm w0 wp c t M
  | [], M => by simp [failSum]
  | s :: L, M => by
      have ih := failSum_append wm w0 wp c t L M
      simp only [List.cons_append, failSum, ih]; omega

theorem failSum_cons (wm w0 wp c t e : Nat) :
    ∀ (L : List (List Nat)),
      failSum wm w0 wp c t (L.map (e :: ·))
        = (if e = 0 then wm else if e = 1 then w0 else wp) * failSum wm w0 wp c (t + e) L
  | [] => by simp [failSum]
  | s :: L => by
      have ih := failSum_cons wm w0 wp c t e L
      simp only [List.map, failSum, seqTotal, seqWeight, ih, Nat.mul_add, Nat.add_assoc]
      split <;> simp

/-- `failWeight` is the total weight, over all 3^k outcome sequences, of those
whose total ends at or below c: it is the failure probability times m^k. -/
theorem failWeight_eq_failSum (wm w0 wp c : Nat) :
    ∀ (k t : Nat), failWeight wm w0 wp c k t = failSum wm w0 wp c t (seqs k)
  | 0, t => by simp [failWeight, seqs, failSum, seqTotal, seqWeight]
  | k + 1, t => by
      have h0 := failWeight_eq_failSum wm w0 wp c k t
      have h1 := failWeight_eq_failSum wm w0 wp c k (t + 1)
      have h2 := failWeight_eq_failSum wm w0 wp c k (t + 2)
      simp [failWeight, seqs, failSum_append, failSum_cons, h0, h1, h2, Nat.add_assoc]

/-- The points where p or q holds number at most those where p holds plus those where q holds. -/
theorem countP_or_le {α : Type} (p q : α → Bool) :
    ∀ (Ω : List α), Ω.countP (fun ω => p ω || q ω) ≤ Ω.countP p + Ω.countP q
  | [] => by simp
  | ω :: Ω => by
      have ih := countP_or_le p q Ω
      simp only [List.countP_cons]
      cases p ω <;> cases q ω <;> simp <;> omega

/-- Union bound, counting form: the sample points on which at least one of the
events B j (j in js) holds number at most the sum of the individual counts. -/
theorem countP_any_le {α : Type} (Ω : List α) (B : Nat → α → Bool) :
    ∀ (js : List Nat),
      Ω.countP (fun ω => js.any (fun j => B j ω)) ≤ (js.map (fun j => Ω.countP (B j))).sum
  | [] => by simp
  | j :: js => by
      have ih := countP_any_le Ω B js
      have hor := countP_or_le (B j) (fun ω => js.any (fun j => B j ω)) Ω
      simp only [List.any_cons, List.map_cons, List.sum_cons]
      omega

/-- One worked cell of the bit law. p+ = 3/4, p- = 1/2 (per-bit weights 1, 4, 3
out of 8), N = 4096, n = 164 bits: 4095 times the pairwise failure probability
is at most 1/20. In integers: 20 * 4095 * (failure weight) <= 8^164. Uses
t = 4/7. By the union bound, which is not composed with this statement in
Lean, the top-1 failure probability is then at most 1/20 as well. -/
theorem bit_law_instance : 20 * 4095 * failWeight 1 4 3 164 164 0 ≤ 8 ^ 164 := by
  have h := chernoff_bit_law 1 4 3 164 4 7 (by decide) (by decide)
  have hnum : 20 * 4095 * (1 * (7 * 7) + 4 * (4 * 7) + 3 * (4 * 4)) ^ 164
      ≤ 8 ^ 164 * (4 * 7) ^ 164 := by decide
  have h2 := Nat.mul_le_mul_left (20 * 4095) h
  have h3 : 20 * 4095 * failWeight 1 4 3 164 164 0 * (4 * 7) ^ 164 ≤ 8 ^ 164 * (4 * 7) ^ 164 := by
    rw [Nat.mul_assoc]; exact Nat.le_trans h2 hnum
  exact Nat.le_of_mul_le_mul_right h3 (Nat.pow_pos (by decide))

end ReadMath
