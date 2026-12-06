# claude-530 BASIS [claude]

Masses are integers in units of 2^-48. P is the model's distribution over the 4,096 output slots after a step (64 coarse masses times 64 fine masses per cell, each row summing to 2^24, so P sums to 2^48 exactly; test `the_distribution_is_the_served_one_and_sums_to_one`). v is the token the read proposes from the tokens before the target, g in 0..=511 a constant looked up from the vote's bucket. Neither reads the target.

## 1. The mixed distribution
Q(x) = floor(((512 - g) P(x) + g [x = v] 2^48) / 512), raised to 1 where it would be 0.

Without the floor the sum is ((512 - g) 2^48 + g 2^48) / 512 = 2^48. Each floor removes less than one unit and each raise adds at most one, over 4,096 slots, so |sum Q - 2^48| <= 4,096 units, a relative error of 2^-36. Gate P4 checks this bound on every 64th target. It checks the formula and its rounding only: the sum is made with the same function that writes the tape, so a wrong proposal or a wrong table still sums to 2^48 and P4 does not see it (gates P2 and P3b and the unit tests cover those). Planted in the unit test, not in the gate: the hit term doubled fails `the_mixed_distribution_sums_to_one_and_scores_by_the_formula`.

Where the read proposes nothing (no earlier token, or the bucket's vote is the exact match and there is no match) the decoder sets g = 0 and Q = P. claude-529's formula took the weight off P there all the same, so its masses summed to (512 - g)/512 on those targets. On every other target the two formulas give the same target mass. So with equal constants the decoder's tape is never below the census tape on any target. Gate P2 therefore uses claude-529's own form (`pick`), and the decoder uses `pick_served`.

## 2. What the decoder emits
Let s be the stock decoder's token (largest coarse cell, then largest fine mass in it). The decoder emits v instead of s when v is another admissible token and Q(v) > Q(s), that is when (512 - g) P(v) + g 2^48 > (512 - g) P(s), up to the floor: the code compares the two floored masses, so a difference of under one unit of 2^-48 counts as a tie and the stock token stays. With l = g/512 this is l > (P(s) - P(v)) / (1 + P(s) - P(v)): a sure model (P(s) near one) is overruled only by a weight above one half, an unsure one by a small weight.

This compares two candidates, not all 4,096. The true largest Q is either v or the slot with the largest P; the stock decoder's s is the hierarchical choice, which can differ from the largest P. The rule keeps s so that weight zero is the stock client token for token (gate P3, test `weight_zero_is_the_stock_decoder`; planted: the comparison reversed fails `the_decoder_emits_a_sure_vote`).

## 3. Integer keys
claude-529 summed float rows, divided by the float norm and rounded to 8 bits. The decoder holds the rows times 2^16 as integers, sums them exactly, takes the integer square root of the sum of squares and rounds 127 a / |a| half away from zero. Row rounding moves a coordinate of the sum by at most 9 x 2^-17 of a row unit; both paths then round to the same 1/127 grid, so a key coordinate can differ by one step only when the exact value lies next to a rounding boundary (test `integer_keys_track_the_float_keys`: every coordinate within one step, 97% or more equal). I have no useful bound on how many votes change; the run counts them, and the bar is on the integer path.

## 4. Constants fitted outside the scored set
There are 65 (D) and 320 (ED) buckets, each with one of 67 weights, ED also with a choice of vote. claude-529 chose them on one half of DEV-tune and applied them to the other. Here they come from stream records that share no 64-token window with DEV-tune and lie past token 300M of the training stream, which the model, the read and the count tables never saw (they used a slice of the first 250M; gate P5, replaced in amendment 1, rests on claude-506's pinned ranges and is a document, not a byte check). A record of 64 tokens or fewer is compared whole. Near-duplicates that differ in one token per window are not caught. The fit set has about 4M targets, about 12,000 per ED bucket on average; small buckets will be noisier than in the census (5.4M targets per fold). The tolerance of 20,000 is my choice: 4.7% of the census gain of D, and about 14 times the half-width of the census's paired bands.

## 5. What a pass shows and does not
A pass shows that one program computes the model's distribution, the read and the mix with integer arithmetic, that the census number survives constants from other text, and what replies come out. It does not show a model trained with the read, a read keyed on trunk state, or a model that beats the table when both copy. Replies are read by me; no panel is scored.

## 6. Rules
D is a bounded integer dot over stored in-context keys (D94, CHARTER 3.3). No softmax or exponential: the head's masses are the served Hui-Belkin posterior, the mix is the formula in section 1. The float search for the constants runs offline and yields integers; training the read in floats was claude-529's and is recorded there as a limit. ED adds exact suffix matching. D92/D93 dropped a reader that matches tokens outside the model; Casey later allowed reads built inside a model. An output mix that matches tokens exactly sits between the two, so ED is reported and not adopted.

## 7. Cost
Per token: 64 + 4,096 head dots of the model (unchanged), one query, up to 4,096 dots of 128 8-bit coordinates, and a pass over at most 4,096 distinct tokens. No constant-size address is tested here.
