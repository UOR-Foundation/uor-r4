# claude-500 REPORT — Q0: V4 masses through the D87 instrument on DEV-tune [claude]

**Result: f0 is behind the count reference at this size.** On all DEV-tune records `f0` scores 2.376 micro-BPB against R* 1.432, a ratio of 1.659 (band 1.634–1.682). On novel targets it scores 2.608 against R* 1.747, a ratio of 1.493 (band 1.475–1.509). The decision table's branch is "all ≥ 1.0 × R*: the trained geometric line is behind the count reference at this size. Not a mechanism closure." Q1 is not started.

## Negatives first
1. **Both trained V4 models are worse than the two-token (order-2) KN control T2**, on all targets and on novel targets, with paired bands that exclude 0.
   - `f0 − T2`: all +0.355 to +0.387 BPB, novel +0.395 to +0.432.
   - `c0 − T2`: all +0.564 to +0.594, novel +0.594 to +0.629.
   - T2 itself is at 1.400 × R* (all) and 1.256 × R* (novel). T2 counts the reference's full 2.09B-token TRAIN; the models read 735M (`f0`) and 250M (`c0`) tokens. See the confounds.
2. **The untrained control `u0` fails the pre-gate.** 75,214 of 10,807,417 targets (6.96‰) are at the floor, above the 1‰ bar. Under the PROTOCOL its numbers are "no result" for `u0`. The stop rule "untrained beats trained" therefore has no valid `u0` to read. For the record, its masses (k = −2) score 6.219 BPB all and 5.961 novel, and both trained models are better by 3.3 to 3.9 BPB, with paired bands that exclude 0.
3. **The instrument gate (c) reproduces N=1 and N=2 only.** The N=10 R* masses were not regenerated on CPU (Deviation 1). The R* values used are the published ones, so R*'s own variance is not in the ratio band. UNVERIFIED.
4. **DEV-tune shares 64-token windows with R*'s TRAIN.** 1,125 records hold one or more such windows. It shares fewer with f0/c0's training stream proto2 (978 records). No exact record matches anywhere. On the 1,545 records that no stream holds a window of, every model is worse, by about the same amount:
   - `f0`: 2.745 all, 2.778 novel
   - `c0`: 2.938 all, 2.971 novel
   - T2: 2.298 all, 2.326 novel

   R* has no clean-record number, because it was not regenerated.
5. The ORDER's "where the model is worst by token class, if cheap" was not done.

## Gates
**Pre-gate.** Every scored position's 4,096 masses sum to exactly 2^48, for all 10,807,417 targets, and every mass lies in [1, 2^48].

| model | k | floor targets | floor ‰ | coarse num. 0 | fine num. 0 | both 0 | pre-gate |
|---|---|---|---|---|---|---|---|
| f0 | 0 | 56 | 0.005 | 32,172 | 35,208 | 924 | PASS |
| c0 | 0 | 80 | 0.007 | 32,015 | 42,387 | 1,020 | PASS |
| u0 | −2 | 75,214 | 6.96 | 5,780,550 | 5,939,295 | 3,197,330 | FAIL |

**Instrument gate** on the first 2,000 DEV-tune targets. Committed in `evidence/gate-*.json` and `evidence/kn*.json`:
- (a) Bit-identical across two runs and across 4 and 1 threads, for every model:
  - f0 `695bb44d…`
  - c0 `4b659b4a…`
  - u0 `d61abf1a…`
- (b) The hierarchical argmax equals `step_greedy` at 2,000 of 2,000 positions for every model, with ties handled per Clarification 1: 0 disagreements. At k = 0 the target mass equals `target_q48_mass_with_votes` at 2,000 of 2,000 positions (the served head). In the full runs: strict 0, ties 0, disagree 0, parity_bad 0.
- (c) The P0 scorer reproduces published values bit for bit (masses `acd374cb…` and `4593dd93…`):

  | order | all | novel |
  |---|---|---|
  | N = 1 | 2,757,974 | 2,859,024 |
  | N = 2 | 2,004,736 | 2,194,312 |

  N = 10 is UNVERIFIED (negative 3).
- (d) Every mass is at least 1: 0 out of bounds, 0 unit failures.

**Score scale (TRAIN only, before any DEV-tune number):** `f0` k = 0, `c0` k = 0, `u0` k = −2. See `evidence/scale-*.json`.

## U3 — micro-BPB on all 2,670 DEV-tune records (10,807,417 targets; novel 7,566,174)
Bands are 95% complete-record block bootstrap intervals: 1,000 resamples, splitmix64 seed 4390. All values are in micro-BPB.

| model / control | all | band | novel | band | ratio to R*, all (ppm) | ratio to R*, novel (ppm) |
|---|---|---|---|---|---|---|
| **f0** (D87, 735M tokens) | 2,375,664 | 2,339,978–2,409,450 | 2,608,006 | 2,576,292–2,636,463 | 1,658,614 (1,633,700–1,682,203) | 1,492,720 (1,474,568–1,509,007) |
| c0 (250M tokens) | 2,584,079 | 2,549,758–2,617,019 | 2,806,165 | 2,774,401–2,834,574 | 1,804,123 | 1,606,138 |
| T2 (KN, N=2, R* TRAIN) | 2,004,736 | 1,976,245–2,035,275 | 2,194,312 | 2,171,510–2,217,215 | 1,399,644 | 1,255,937 |
| KN N=1 | 2,757,974 | 2,730,584–2,787,365 | 2,859,024 | 2,833,720–2,885,916 | 1,925,531 | 1,636,392 |
| unigram (KN, N=0) | 4,299,785 | 4,263,911–4,341,030 | 4,233,656 | 4,199,286–4,268,559 | 3,001,976 | 2,423,178 |
| u0 (pre-gate FAIL) | 6,219,092 | 6,150,777–6,289,438 | 5,960,663 | 5,896,417–6,026,422 | — | — |
| R* (published, N=10) | 1,432,318 | — | 1,747,150 | — | 1,000,000 | 1,000,000 |

Paired differences on complete records:

| pair | all | novel |
|---|---|---|
| f0 − unigram | −1.963 to −1.887 | −1.654 to −1.601 |
| c0 − unigram | −1.754 to −1.680 | −1.454 to −1.404 |
| f0 − T2 | +0.355 to +0.387 | +0.395 to +0.432 |

So the trained models beat unigram, as the stop rule requires.

**Mass concentration:**

| model | mean top-1 mass share | targets that are the top-1 id |
|---|---|---|
| f0 | 363,885 ppm | 3,728,076 (34.5%) |
| c0 | 319,505 ppm | 3,343,362 (30.9%) |
| u0 | 3,265 ppm | 2,419 (0.02%) |

The trained maps are not collapsed: the floor is ≤ 0.007‰ and the top-1 share is about a third.

**Masses files.** They are on Wick at `/mnt/plexpool/uor-r4-archive/c500/out/`, outside git, 86,459,336 B each (u64 per target):

| file | sha256 |
|---|---|
| `full-f0.u64` | `783049fd7d1718e946f3e320af252c4a4e9499eac980113061e38bf7caf73211` |
| `full-c0.u64` | `41862131fe83152ca4efbdd34f94ba3a2e486e4d49e5c73ab6d6752d41efa7a0` |
| `full-u0.u64` | `78490f7148ef734c84c9c6fd7c8da2bbd24b3a86b3740d9526fe050147aae34f` |
| `kn0.u64` | `996f163abc3a64b953a2e465fa9c4e71774494c0fe7000fd91b9034ceea9a9c6` |
| `kn1.u64` | `acd374cb327eb14ec288b4cff3a83c3bb71ed622fefa73dd46f2911272347c45` |
| `kn2.u64` | `4593dd9308e61c981bfe6c8181440558b29dae462ebf371874c8d56d7b6d0917` |

Binary `claude500-q0` sha256 `fa0f32b46e8b93175e69bdefe217b5259631c584f3d0f1a90aa30b2cf32d2ee4`, built on Wick from this folder's `q0/`. Every run and tally JSON is in `evidence/`.

## Confounds (beside every number)
- **Data size.** R* counts all 2,091,560,001 reference TRAIN tokens at order 10, and T2 counts the same TRAIN at order 2. `f0` read 735M tokens and `c0` read 250M, each with 10,863,104 parameters.
- **Framing.** The models trained on `protocol-v2-answer`-framed records, while DEV-tune records are plain `BOS … EOS` text.
- **Shared windows.** R*'s and T2's TRAIN share more 64-token windows with DEV-tune than the models' proto2 does (negative 4). The clean-record numbers keep the order f0 < c0 and both behind T2.
- **Tuning.** R*'s N was tuned on DEV-tune. The models' scale k was picked on TRAIN only.

## Decision review: a normalised likelihood used for measurement
The ORDER logs this as my own decision, not as a card for Casey. The masses come from the repo's registered map `scores_64_to_q24_probs`, the exact Bayes posterior of the Hui-Belkin training loss at k = 0, in integers. That map is a measurement here and is never served: the served path stays `step_greedy`. Gate (b) shows that the argmax of the masses is the served token, and parity shows the target mass is the served head's. It is not a softmax, an exponential or a float. It is the only way to put a geometric head on the same bits-per-byte scale as R*. I keep it. The alternative, kv_sparsemax, gives exact zeros, which would turn the floor into the metric.

## Decision table branch
The branch is read on `f0`: all = 1.659 × R*, which is ≥ 1.0. **"Behind the count reference at this size."** It is not a mechanism closure. The stop rules do not fire: both trained models beat unigram, and the untrained control has no valid result because its pre-gate failed. The DEV-test pre-registration is not opened, and Q1 is not started, as the ORDER says.

## UNVERIFIED
- The N = 10 R* reproduction, and R*'s own variance in the ratio band.
- Any `u0` comparison, because it failed the pre-gate.
- Error by token class (not run).

## Erratum (5 Dec 23:10Z)
The first version of this report called T2 "the KN bigram control". In the counter "order N" means N tokens of context (PROTOCOL, Deviation 2: "`N = 2`, two tokens of context"), so T2 is the two-token-context table, a trigram in the usual naming. The one-token table is the KN N=1 row (2,757,974 all, 2,859,024 novel), and both `f0` and `c0` are ahead of it. No number changed. Found by the claude-506 red team and verified by the lead.
