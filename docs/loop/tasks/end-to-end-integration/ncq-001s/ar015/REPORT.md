# AR-015 REPORT | Joint geometric lexical-lift algebra succeeds; fixed-gain source-to-word design fails

**Disposition: COMPLETED ORIGINAL NATIVE INTEGER DESIGN/FALSIFICATION UNIT, NOT a trained model.** A research-only residual lexical bridge obeys the registered geometric frame, source-value conservation and source-permutation laws on genuine archived original vectors, but **0/96 correct coarse lexical target cells** are selected under either preregistered gain. No new real model-generated next-BPE, optimizer update, checkpoint, serving code or S.21 TEST access.

**Registration transparency:** The original ORDER's opening Q15 shorthand included an inconsistent additional `/32768`, although its immediately following operational definition specifies the single-shift residual used by both Rust implementations. The original ORDER is preserved byte-identically; see `PREREG-CLARIFICATION.md` for the after-execution disclosure and exact limitation. Treat preregistration clarity as **PARTIAL**, not an unqualified pass. No gain was retuned or alternate operator substituted.

## Negative results first

1. **The two registered actor-agnostic lexical lifts fail coarse-cell correctness.** With fixed residual gain 1 and 2, selected expected target coarse cells are **0/96** on the 96 archived AR-013 frozen readout states, covering 48 historical actor questions under original identity/fixed Q8 frame2. Original convex-copy mixed coarse selected **0/96** correct target cells too. Gain1 does not change any original raw coarse winner (**0/96**); gain2 changes raw coarse winners **14/96**, but none becomes the correct target coarse cell. Coarse reciprocal actor-pair episodes remain **0** under gain2.
2. **The operator cannot create missing source relations.** The actor-associated correct original source has positive sparse support and actual correct target-token voted weight in only **21/96** archived states; **75/96** have no positive correct target-token vote. The residual lexical bridge sums votes from actual selected source tokens only, not a gold address. The correct token's own positive contribution is therefore necessarily zero in these 75 cases. Some cells may move because unrelated source tokens were voted.
3. **A dominating rival blocks any unsaturated uniform nonnegative gain in most states.** In a separate **exploratory posthoc proof check** on the saved raw scores and actual voted weights, an admissible rival already has a strictly larger raw coarse score and at least as much residual vote boost as the expected cell in **83/96** cases. Such a rival defeats the target for every nonnegative gain as long as the additive arithmetic does not saturate. This includes **75 zero-target-vote** states and **8 of the 21 positive-target-vote** states. Do not generalize the certificate to arbitrary learned geometry, nonlinear output heads, or integer saturation tie regimes.
4. **This is not generated language.** The input AR-013 data contain native selected coarse/fine logits for only the coarse cells originally chosen by V4. The new residual operator's counterfactual choice is computed offline from those actual native raw coarse scores and votes; the corresponding fine logits and actual new greedy token are **not computed**. No legitimate correct next-BPE generation success can be claimed even if a coarse target happened to match.
5. **The source-order question is only conditionally solved algebraically.** Reversing all voted entry tuples preserves the new lexical sum exactly, but this does not prove actual language-history source-order invariance: original model keys and query can change with fact order, original tie-breaking favors lower physical index, and the advancing cursor has temporal provenance. The saved original checkpoint had one read head and no active cursor in these 96 traces.
6. **Training and learning are not established.** AR-015 is a design law and bounded read-only counterfactual. The conditional joint next-BPE gradient path is specified in `LAW.md` but not implemented or trained, and it does not solve the hard sparsemax/top-eight zero-support problem by itself. No ordinary4/16 performance claim is possible for this untrained operator.

## Evidence and fixed operator

- Stacked branch `ncq/ar015-joint-geometric-lexical-law-20261204` based on AR-014 `1f60e98d595296198e79695f3c6960cca64e004e` PR #4475, behind AR013 #4474 and previous AR002–012/S59 research chain; production code, canonical `main`, all other agent worktrees unchanged.
- Frozen AR-013 native original 98-row input SHA256 `44b6a1a1d5c310e5f0f7a6825f1ad8e5f9e71562b1e35d6c542390b0e33e2e35`. Contains 24 historical exposed S59 TRAIN queries article0/2/3, 24 historically exposed gradient-unseen article1/4/5 queries, each with native original frame0 and fixed frame2, **96 original readout cases**. Their actual raw 64-cell coarse scores, copy gate, physical picked token slots/weights, admissibility, and original reference output are preserved. No new actors are used.
- Frozen AR-009 74-row Q64/K64 provenance SHA256 `ceb35efe267cb812b537f8a8a3d3f2ce579c68aa6d83445bdb3c5ea497cf1eb1`, itself binds UORBFY04 original checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and ByteBPE SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. **No original model or tokenizer was loaded in AR-015**; originals remain on Wick.
- Every source's actual physical value token is mapped using the archived original `vocab_perm` slot in its voted memory tuple, not by looking up the known correct answer. Head vote weights and the original Q15 copy gate remain frozen. The tested residual bridge retains original raw coarse `r_c` and adds `gain × round_shift15(sum_h gate_h × copy_vote_coarse_h[c])`; fixed gains **0,1,2**, no per-row tuning or target-conditioned gain. Exact original native `kv_copy_coarse` and `kv_copy_fine` are used as independently defined original primitives, and native `kv_mix_heads` reconstitutes original archived convex head scores for sanity comparison.

## Native numerical results

| Archived original panel | Read frame | Actual correct target-token vote cases /24 | Original convex target coarse /24 | Residual gain1 target coarse /24 | Residual gain2 target coarse /24 | Gain2 raw-winner changes /24 |
|---|---|---:|---:|---:|---:|---:|
| Historical TRAIN | Original identity | 4 | 0 | 0 | 0 | 8 |
| Historical TRAIN | Fixed Q8 frame2 | 8 | 0 | 0 | 0 | 1 |
| Historical gradient-unseen | Original identity | 0 | 0 | 0 | 0 | 5 |
| Historical gradient-unseen | Fixed Q8 frame2 | 9 | 0 | 0 | 0 | 0 |
| **Total** | | **21/96** | **0/96** | **0/96** | **0/96** | **14/96** |

Original historical identities were previously exposed in other research units and are not truly blind. This table shows **coarse-only counterfactual feasibility**, not native generated BPE correctness.

**Concrete native-source counterexample:** For original TRAIN article0, unswapped normal fact order, actor0, fixed reader frame2, the real correct value token had **3,011 Q15 voted weight** and the raw target coarse cell44 scored **−3,797**. The registered residual produces **−1,937** at gain1 and **−77** at gain2. But original raw cell3 remains at **34,374** and still wins at gain2. The correct source value is not absent in this trace; its strength is simply insufficient to overcome the raw lexical prior. These are archived-source counterfactual coarse logits, not new generated tokens.

## Algebraic tests passed

| Original native integer law | Result |
|---|---:|
| Exact shared Q8 transformation of original query/key scores | **384/384 PASS** |
| Exact independent Q8 writer/reader frames restored by relative quaternion transport | **3,072/3,072 PASS** |
| Coarse/fine vote mass partitions from recorded native source-value tokens | **6,144/6,144 PASS** |
| Reversal of complete physical source vote tuples at gains1 and2 | **192/192 PASS** |
| Null gain0, zero copy gate and empty source vote lists | **96/96 each PASS** |
| Reconstructed native original convex coarse output score cells | **6,144/6,144 PASS** |

The full residual output includes 64 signed integer scores per real archived trace for both registered gains, and ties use the original admissible lower-cell-index priority. No dense runtime matrix product, softmax, floating-point serving operator, learned source-address lookup or model checkpoint modification is involved.

## Independent saved-only review and falsification

- Original research-only Rust harness wrote **103 JSONL records**: one immutable input seal, one exact Q8-law summary, 96 full original-state residual-score receipts, four group summaries and one final summary, SHA256 `38ded3b62e4ddf1b17ca73357f75fed4fbdf0c896fa3d7af04f497865e9eb4c9`.
- A separately implemented Rust source-only auditor independently rebuilds **18,432 residual coarse-score cells** across gains0/1/2, **6,144 original convex-copy score cells**, **6,144 coarse/fine mass partition identities**, **192 tuple permutation checks**, **384 exact common-Q8 scores** and **3,072 exact independent-frame relative restores**. It re-evaluates all 96 original actor target coarse comparisons and checks the saved counters. **PASS**, SHA256 `c362d133fc3d2bb06f6a4b1318f1942a023991cefcdedcca23684d0ffc340e20`.
- It also computes the **83/96 unsaturated fixed-gain rival domination certificate** as a clearly marked exploratory analysis, without training or choosing additional gains.
- Existing native library and no-research build will be reverified in this unit, reusing the S59 Cargo target; standalone two operator regression tests PASS. The original saved AR013 readout provenance and per-token reference/prepared parity remain a prerequisite. The AR-015 independent auditor **does not** load learned model weights or rerun the original native output decoder, and must not be treated as attesting real generated BPE under a new operator.
- Internal adversarial critique is recorded in `REVIEW.md` and is **not** a separate fresh-context independent reviewer approval. Publish dependent draft PR only.

## Research verdict and next step

The proposed uniform **residual** source-to-lexical bridge preserves geometric and lexical mass identities yet fails the same actor coarse-choice test even when the source token is sometimes positively voted. AR-015 therefore **rejects the hypothesis that merely replacing convex copy with a uniform residual gain of 1 or 2 supplies a useful joint binding mechanism**.

The mathematical design requirements for the next unit are now clearer: causal actor-conditioned source discrimination must reach the sparse support, lexical value transport must be conditioned on **the same relation** rather than globally amplify arbitrary source votes, and genuine next-token credit must reach both the geometric support and the lexical coarse/fine head. An unselected correct source cannot be rescued by a final global gain.

**AR-016 proposal, not executed:** Formalize a *relation-conditioned geometric value transport* with a source-support/credit mechanism (for currently unselected sources) that is actor-agnostic and learns from actual next-BPE loss. Require independent mathematical review, explicit quaternion/observer covariance and integer backward/finite-difference evidence before any native model training. Then apply fresh actor/phrasing reciprocal generated-token and ordinary-language nondegradation gates. **Do not** conduct another gain/learning-rate sweep on AR-015 as a substitute for that mechanism.
