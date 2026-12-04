# AR-011 REPORT | Frozen original next-BPE loss responds to Q8 reader frame, but no trainable semantic selector exists

**Disposition: bounded ORIGINAL NATIVE Mac CPU developmental credit-reachability experiment COMPLETE. Full original next-BPE loss and sparse KV source selection change under legal integer Q8 reader-frame interventions; independently audited scores and sparsemax PASS. Actor-agnostic frame inference and correct reciprocal generated language remain NOT ESTABLISHED, no learned checkpoint or original serving model promoted.**

## Negatives first

1. **No frame-selection model was trained.** The experiment enumerates all eight Q8 reader-frame candidates on the final input token and measures their actual original next-BPE loss. The correct target token enters **loss evaluation only**, never a frame selection rule, target-key address, actor classifier or serving lookup. The resulting per-example *posthoc best frame* is **forbidden as a deployment oracle**. No optimizer step, learned descriptor parameters, writer frames or model checkpoint were created.
2. **Lower loss is not equivalent to relationally correct source election or emitted language.** The native frozen TRAIN24 first physical source won **23/24** queries; it selected the correct physically second source for **0/12** such questions. Original fixed Q8 identity (frame0) also has **0/12** reciprocal source pairs. Some other constant-frame counterfactuals yield **1/12** reciprocal source pairs, but none of these frames was selected or learned from causal features, the grading is on historical exposed TRAIN identities, and *changed-frame greedy next-BPE outputs were not independently measured*. The test is a *loss-path instrument*, not a trained language competence result.
3. **Finite Q8 credit is visible, but not yet learnable.** All **24/24** original rows have distinct original real coarse/fine next-BPE losses across the eight candidates. Every row changes the actual native source-score ordering/picks for at least one Q8 frame, and each has a candidate with lower loss than Q8 identity. That is a finite task-loss difference, **not** a gradient through hard Q8 argmax and not evidence that the causal hidden state predicts the beneficial frame. The current native V4 optimizer has no frame parameter or adjoint to update.
4. **The experiment changes the reader head0 frame only.** Source writer keys remain original Q15 vectors, equivalent to an identity frame descriptor for all keys. It does not test a learned per-entry relative writer–reader frame, other read heads' frame choices, earlier-token frame propagation, memory serialization, new phrasing, or fresh identity transfer. It does preserve the existing original heads 1..H and their copy/cursor path during each native forward.
5. **Semantic state sufficiency is not proven.** The saved-only independent auditor searched for contradictory future next-token targets at identical historical byte-BPE prefixes and at identical frozen reader observations (query64 + physical source keys). There were **zero collisions in 24 examples**; this finite non-collision result cannot establish that a frame selector has sufficient information to recover actor–value binding.
6. **Ordinary-language performance and GPU qualification were not run.** The original checkpoint is unchanged, so this unit cannot claim that a trained frame selector preserves ordinary4/16 or matches CPU/GPU/WASM, or that it improves the strict historically heldout 1/4/5 actors. Sealed S.21 TEST was not opened.

## Preregistered native intervention and integrity

- AR-011 branch `ncq/ar011-native-frame-credit-20261204` based on AR-010 `5044dcf3e` PR #4470, itself stacked on AR-009 #4469 through S59 #4459. Existing main and all other agents' worktrees preserved.
- Exact frozen original UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and original tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, originals on Wick and temporarily retrieved on Mac for native run. Model was decoded and losslessly re-encoded to the same SHA.
- Only 24 historical exposed S59 TRAIN article0,2,3 original prompts: 3 articles × 2 original fact physical orders × 2 crossed value assignments × 2 query actors. The value target is the original next-BPE token, never a target memory address. Each original query has real native physical source-entry provenance and previous-step WK key lag checked against the reference/optimized serving model.
- For every original prompt, the harness executes the **unmodified optimized prepared session and original reference** on all prefix tokens. It requires bit-identical native greedy token, coarse/fine hidden activations, recurrent carry and exact KV memory. At the final token, an unmodified research native target-loss probe must also match the original full-sequence `accumulate_sequence_grad` loss for the genuine next-BPE (one supervised position).
- The intervention is a `#[cfg(feature="butterfly-research")]` branch of the **same original** `kv_forward` read: rotate native head0 Q64 by each exact Q8 signed quaternion and score *all* visible original keys with original `kv_score`. The original native `kv_top_k`, integer `kv_sparsemax`, retrieved value combining, advancing cursor, `copy_votes` and original coarse/fine `loss_and_grad_64` execute unchanged after this branch. Other read heads, source keys and source values remain unchanged. No alternative handbuilt ranker or source-address loss.
- **Sham Q8 identity:** 24/24 final native probes equal original unmodified loss, query, every score, picked source, positive sparse support, caller carry and unmodified original source keys. Every candidate runs on a clone of the same original pre-final-token session. Including the newly appended previous-step physical KV key is handled before independent score comparisons.

## True native loss and score findings

| Registered original TRAIN24 measurement | Result |
|---|---:|
| Genuine original frozen correct next-BPE aggregate loss | **49,505,138** |
| Native counterfactuals (24 × 8 exact Q8 frames) | **192** |
| Rows where a nonidentity frame changes genuine next-BPE loss | **24/24** |
| Rows where a frame changes native top-eight sparse source picks | **24/24** |
| Rows where at least one posthoc candidate has lower genuine loss | **24/24** |
| **Posthoc per-row oracle** minimum loss aggregate (not a usable selector) | **40,468,082** |
| Posthoc apparent decrease versus frozen aggregate | **9,037,056 (18.255%)** |
| Original visible source score cells independently recomputed | **6,240** |
| Independent native top-eight + sparsemax checks | **192** |
| All frozen queries' visible KV entries across 24 rows | **780** |
| Zero contradictory prefix/reader-feature collisions in historical 24 | 0, **no sufficiency proof** |

The summed posthoc rowwise minima are an **upper-bound training diagnostic with target-label access**, not achievable evidence for an actor-agnostic causal model. We must not use the minimum frame from each example at runtime, and we cannot report it as a learned loss reduction.

### Non-oracle fixed-frame controls, same original TRAIN data only

The auditor also evaluates **each one constant Q8 reader frame across all 24 historical examples**, without using per-question source identity, and separately computes source-election behavior from actual original physical actor keys. These are untrained counterfactuals, evaluated on their same design panel, not transfer results.

| Fixed Q8 frame index | Sum real native next-BPE losses | Correct actor-associated source decisions /24 | Correct reciprocal source pairs /12 |
|---:|---:|---:|---:|
| 0, original sham identity | 49,505,138 | 11 | 0 |
| 1 | 50,411,668 | 13 | 1 |
| 2 | **45,404,329** | 11 | 0 |
| 3 | 50,371,094 | 13 | 1 |
| 4 | 46,107,561 | 13 | 1 |
| 5 | 49,969,670 | 11 | 0 |
| 6 | 47,743,222 | 12 | 0 |
| 7 | 48,149,885 | 12 | 0 |

This is an especially important separation: **frame2 improves original next-token loss substantially but leaves actor-associated source accuracy unchanged at 11/24 and reciprocity at 0/12**. Frame1 and frame3 gain one reciprocal source pair but *worsen* total true next-token loss relative to the original frozen model. Source-election margins and lexical prediction are related but not interchangeable causal targets.

## Independent Rust auditor and finite controls

- Original native Mac run exited successfully and retained **26 original JSONL records** (one input seal, 24 full original+eight-frame receipts, one summary), SHA256 `1689d6f7fa36cfea41338c8aaa30246622922e82b152802ec6191254a908de90`. Source keys and 64D original query vectors are stored in the evidence along with every candidate's actual 32-ish visible source scores, original picked/positive source supports, each candidate's true native next-token loss and the identity result. Frozen source keys were asserted equal across all candidate probes; no model weights changed.
- Separate independently written Rust saved-only auditor imports native `quat_mul_q15`, `kv_score`, `kv_top_k` and `kv_sparsemax`. It **recomputes** 6,240 native integer score cells from saved exact original Q15 key coordinates and candidate-rotated queries, validates 192 exact ordered top-eight picks, independently recomputes every positive sparsemax support, sums 192 original integer native loss receipts, verifies same-pass original sham equivalence, and reconstructs all eight constant-frame diagnostic source-election counts and paired reciprocity. It does **not independently rerun the coarse/fine original model loss**, which was verified by the original native harness against the original BPTT baseline for frame identity. The retained independent evidence is a separate arithmetic verifier, not a fresh-context adversarial reviewer.
- One preregistered complete original TRAIN prompt was re-executed after formatting and its input seal, original visible KV state, all eight counterfactual queries/scores/next-token losses and pick supports match the original full-run receipt **byte-for-byte**.
- The existing native library suite (139 tests), two standalone harness tests and no-research-feature production build have been run. No original codec change, no GPU milestone, no new training or strict actor/S.21 access.

## Research decision

**AR-011 passes the narrow frame-credit *sensitivity/reachability instrument* gate:** discrete Q8 reader-frame changes causally alter the actual original correct-next-token loss through the lawful original integer read/copy path while leaving original model weights and writer keys fixed.

**AR-011 does not pass the frame-learning, semantic sufficiency, reciprocity or output-language qualification gates.** Next AR-012 should preregister a small actor-agnostic causal frame classifier whose parameters receive *only* actual native candidate next-token loss differences. It must predict a frame from causal available state without knowing the correct source, actor address or future answer. First test deterministic source-label leakage refusal, original current-token/key lag and ordinary4/16 before any model promotion. Require fresh identity transfer and genuinely improved **native reciprocal source selection and emitted next-BPE** over the frozen model. If prediction-derived selection credit collapses to a single context/position frame or cannot generalize, stop the local frame route and reassess geometric relation representations; do not graduate an oracle per-row frame table into the model.
