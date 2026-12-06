# Red team: bet Q (Q0 ORDER claude-500), Skeptic

Verdict: **START WITH CHANGES**. As written, Q0 measures the floor, not language quality, and its own stop rule will fire on an artifact. Items marked UNVERIFIED were not readable at the stated path or were not in the allowed reading list.

## Negatives first

**1. The sparsemax normaliser measures the floor (Critical).**
- `kv_sparsemax` (butterfly_kvread.rs:68) returns exact zeros outside a support of a few cells. A target outside the support gets mass 0, then the one-Q48-unit floor, which is 48 bits. R* averages 43,326,982 B / 21,349,576 targets = 2.03 B per token, so about 2.88 bits per token. One floored target costs about 17 average tokens. Even with every other token perfect, passing 0.8 x R* (about 2.3 bits per token) needs under about 5% of targets at the floor. A small head's miss rate outside a sparsemax support is plausibly 20 to 40% (UNVERIFIED estimate), which gives roughly 5 to 9 BPB.
- The result is decided by the floor fraction. ">= 1.0 x R*: behind the count reference" would be certain and uninformative.
- Other flaws:
  - `kv_sparsemax` assumes its input is sorted descending, and `sum p` lies in ONE..ONE+k-1, so the masses are not normalised. Bits are understated and Kraft is not respected.
  - Q15 x Q15 is Q30, not Q48. The ORDER does not say how it is scaled.
  - The trained head is not a logit head. The default loss is Hui-Belkin rescaled square (z_t toward 1, others toward 0; butterfly_rotor.rs:1011). Sparsemax over those scores is a different map from the one that trained them, and its support depends on an unregistered scale or temperature.
  - Fine scores are trained only inside the true coarse cell. The ORDER's "admissible cells" would give mass 0 to every token outside the argmax cell, or use untrained fine scores for wrong cells. The coarse x fine mass needs all 64 x 64 fine blocks, not the 64+64 served candidates.
- The repo already has a registered positive, exactly-normalised integer map: `scores_64_to_q24_probs` (butterfly_rotor.rs:1222). It sums to 2^24 and has a positive floor. For Hui-Belkin it uses the exact rational Bayes posterior. The bet's claim that V4 has "no normalised likelihood" is partly wrong, and the ORDER ignores this map. It is Q24, so the 2^-24 floor is 24 bits, not 48, and still large.
- CHARTER §3.2 versus §3.3: sparsemax is allowed as a weight source for routing, KV reads and hierarchical heads (§3.3, D94). §3.2 bans "normalized exponential ... including renamed or table forms" in "comparators". Sparsemax is not an exponential, so the lock holds literally. Using it as a likelihood over the vocabulary is outside the three D94 uses, so it is a judgement call. AGENTS §5.10 says to decide, not park. Record it as a logged decision review, not a Casey card, and prefer the existing registered map to remove the question.

**2. Tokenizer and target comparability (High, UNVERIFIED).**
- HIER_VOCAB is 64 x 64 = 4,096, and D87 ids are 12-bit with BOS=0, EOS=1, V=4096 (antigravity-5). The vocab size matches. Same tokenizer is not shown. U0 correctly makes this a stop condition, so keep it.
- V4's head excludes token 0 (`is_admissible_output_token`). R* normalises over 4,096. This is minor but must be stated.
- Bytes per target must use R*'s byte count (43,326,982 B over non-BOS targets, with EOS bytes defined as in the P0 scorer). Context must also match: V4 sees the whole record from BOS, with lookback, while R* sees 10 tokens.
- "Novel" is defined against D87 TRAIN. A V4 trained on other data (c0 was reportedly trained on about 200M tokens, UNVERIFIED) has a different novelty set.
- Leakage: nothing in the ORDER checks that c0's training records are disjoint from DEV-tune. Require a record-hash disjointness check.

**3. The decision rule is not sound (High).**
- Floor-driven chance behaviour: an untrained V4 has small score magnitudes, so sparsemax gives near-uniform full support. That costs about 12 bits per token (about 5.9 BPB). A sharp trained model that misses the support scores worse than that. So the "untrained scores better than trained, stop" rule will fire as a normaliser artifact. This is the L-007 pattern, a failed measurement read as a mechanism result.
- Asymmetric controls: unigram and T2 count tables go through the masses-to-bits path only and are not sparsemaxed. A floored V4 will lose to unigram (about 8 bits per token or less), which also triggers the stop rule.
- Undefined cells: "all and novel" must both hold for each branch. A split such as all 0.9 and novel 1.05 is not assigned a branch. The ratio is taken against R*(DEV-tune). R*'s N was tuned on DEV-tune, so the reference is favoured against an untuned V4. A temperature or scale chosen on DEV-tune would be a second fit on the same split.
- The score has a 0.8 x R* pass bar and no calibration target. Nothing tests that the metric can pass: the count model reaches 0.978 x R* (antigravity-5). A control that passes does not exist for the V4 normaliser.
- "In between goes to Q1" is a decision on a number that the floor fraction decides.
- A data-size confound is left unstated. R* sees 2.09B training tokens and V4 about 200M (UNVERIFIED), so any gap is data, capacity or normaliser. It cannot be read as geometry.

**4. Variant check (Medium, UNVERIFIED).**
- JOURNAL rows 15-19 and ARCHITECTURE-GAP-ANALYSIS.md were not found at the given paths (`docs/program/ARCHITECTURE-GAP-ANALYSIS.md` does not exist), so I could not check them.
- The bet reads as new relative to the count line: no earlier unit scores V4 against R* in bits. It overlaps row 15 (0.292 bits behind a transformer, on a different metric) and any V4 loss-comparison work. Someone who read those rows must confirm that no earlier unit already scored V4's own Q24 probabilities. The existing `scores_64_to_q24_probs` suggests a similar path may exist.

**5. Which model, and is it informative (High, UNVERIFIED).**
- The model that tests the goal is the best V4 trained on D87 TRAIN at the largest affordable size with a disjoint DEV-tune. c0 is a chat model on a different, smaller corpus (about 200M tokens, UNVERIFIED), so its BPB against R* mostly measures corpus and size, not whether geometry reaches frontier-class quality. Frontier-class quality is not a 1.0 x R* comparison with a 10-gram count model anyway.
- c0 is informative as an instrument smoke test and for a floor-fraction reading. It is not informative for the goal. Score both only if the D87 model exists, and state the confounds.

## The single required change

Replace U1: do not use `kv_sparsemax` as the likelihood. Use the existing registered `scores_64_to_q24_probs` for the coarse head and for every one of the 64 fine blocks, so every token has a positive mass summing to exactly 2^24 (extend to Q48 by a fixed integer scale). Add a pre-gate before any BPB is reported: floor-fraction under 1 per mille, masses summing to exactly the unit, and the same normaliser applied to the controls. Above that fraction, the result is "no result" and not "behind R*".

## Other required changes

1. U0 adds record-hash disjointness of the model's training data from DEV-tune, and a stop if the tokenizer differs.
2. The decision rule assigns every (all, novel) pair: mixed outcomes go to "in between".
3. Pre-register how the score scale is fixed (before seeing DEV-tune), and add a control that can pass: score the count reference through the same normaliser.
4. State the data-size confound in the reported negatives.
5. Confirm JOURNAL rows 15-19 and the gap analysis before the ORDER is sealed.
