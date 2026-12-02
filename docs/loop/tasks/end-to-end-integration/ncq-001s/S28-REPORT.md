# NCQ-001S.28 | Learnable reversible integer butterfly fits known actors but does not transfer. Temporally latched actor states remain useful.

**Disposition: registered native experiment COMPLETE, TRAIN-fit positive but ACTUAL-BOUNDARY TRANSFER NEGATIVE. No language-model capability qualified.** S28 uses R4's already implemented, exactly invertible, integer Q15 lifting-Givens butterfly (64D, six sparse stages, 192 trainable Q15 shear angles) as a standalone shared query-geometry transport operator. It is trained from authentic **frozen original V4 recurrent-state snapshots** recorded in S26, without modifying the V4 model, checkpoint, tokenizer or production serving. The two original source writer candidates and correct actor are selected **for offline supervision and grading only**, never supplied to the transform itself.

The complete S28 protocol and timing factorial were committed BEFORE training at c0f46a959. The native code, original archive hash, gradients and selection rules were committed BEFORE training at 02253a06f. The source is s28/src/main.rs. The original S26 raw states are SHA-256 e435196d057944ce5c390cdfa42116f4d11c2717ecb8769d61e9cd365489cce6.

## Native operator, loss and fixed population

The input is an original native normalized recurrent query state n. The output is the same dimensionality after a **learnable structured reversible 3-shear butterfly**. The original integer KV score compares the transformed query against the true original frozen normalized writer state of each source fact. Loss=max(0,1024 - pairwise correct-source score margin); the upstream exact integer butterfly backward implements the parameter adjoints, while one fixed bounded sign-descent updates Q15 shears with steps 1,8,64 and a unit-per-epoch zero tether. All pairwise margin grading uses the original gold source definition; exchanged-label controls invert only TRAIN supervision. No transformer, softmax, dense runtime matrix multiplication, symbolic token-ID lookup, gold source at inference, learned V4 serving or parameter update.

**Four registered causal observation timing conditions:**
- A, **actual**: original final-assistant query state vs original PRE-VALUE key-writing state. This is the primary architecturally relevant frame pair (although the new trained butterfly is still offline).
- B, **read_latch**: query actor-end state vs actual pre-value writer state (analyst-timed reader-latch diagnostic).
- C, **write_latch**: final query state vs source actor-end state (analyst-timed source-latch diagnostic).
- D, **both_latches**: query actor-end vs source actor-end (both boundaries selected using offline token-span indices, **not valid native serving**).

All 56 authentic original native V4 forwards and their source assignment, source order, source key-lag and BPE-span controls were inherited from S26. Each 7 actor-pair article has two value assignments × two source orders × two questions = 8 rows. Split: TRAIN actor pairs0..3 =32 rows, DEV pair4=8, posthoc transfer pairs5..6=16. These actors and values were already exposed in S25/S26, so **transfer is actor-disjoint only within the S28 fitting procedure**, not a new blind TEST. Selected DEV parameters were sealed in a create-new lock before the TEST was opened once. Fixed seeds 11,23,37 and epochs 0,1,2,4,8,16.

## Native result: strict reciprocal two-question conditions

A pair is correct only when **both questions** select the correct assigned source. A complete article must succeed for all four assignment/source-order conditions.

| Original timing condition | Supervision | TRAIN reciprocal /16 | DEV /4 | Posthoc transfer /8 | Complete transfer articles /2 |
|---|---|---:|---:|---:|---:|
| **A: actual final→prevalue** | **Correct** | **11** | 1 | **0** | **0** |
| A: actual final→prevalue | Exchanged | 2 | 1 | 0 | 0 |
| A: actual final→prevalue | Frozen identity | 0 | 0 | 0 | 0 |
| B: actor query→prevalue | Correct | 8 | 0 | 0 | 0 |
| B: actor query→prevalue | Exchanged | 0 | 0 | 0 | 0 |
| B: actor query→prevalue | Frozen identity | 2 | 0 | 1 | 0 |
| C: final query→actor source | Correct | 7 | 0 | 0 | 0 |
| C: final query→actor source | Exchanged | 1 | 2 | 3 | 0 |
| C: final query→actor source | Frozen identity | 0 | 0 | 1 | 0 |
| **D: both actor-end latches** | **Correct** | **16** | 1 | **6** | **1** |
| D: both actor-end latches | Exchanged | 15 | 2 | **6** | 1 |
| D: both actor-end latches | **Frozen identity** | **16** | 1 | **6** | **1** |

**Primary finding:** A native structured reversible geometric operator has enough degrees of freedom to learn reciprocal source preference for the *four familiar TRAIN actor pairs*: correct-label A fits 11/16 reciprocal conditions and two of four complete TRAIN articles. The exchanged control fits 2/16 and zero complete articles; the frozen identity fits 0/16. This demonstrates actual native integer parameter optimization with label sensitivity **on the fitted examples**. But the DEV selection achieved only 1/4 and held-out-within-S28 transfer achieved **0/8 reciprocal pairs**, exactly the frozen and exchanged-label transfer count. Therefore it is **not transferable relational source binding**.

**Timing finding:** D, using original actor-end states on *both* sides, scores **6/8** reciprocal conditions and 1/2 complete articles on posthoc transfer **without any learned butterfly rotation**. Its frozen identity operator achieves the same transfer score as the learned correct and exchanged-label D variants. This is not a learned architecture: both source actor-end and queried actor-end states are selected by offline analyst BPE position, bypassing the actual native value-writing and final answering boundaries. It is nonetheless a useful positive diagnostic of actor-state compatibility when those observation coordinates are already available.

No other arm passes a complete posthoc transfer article. C's exchanged-label arm scores 3/8, better than its corresponding correct-label 0/8, a further warning against equating geometric movement with meaningful relational learning.

## Verification and numerical custody

- Registered S28-ORDER.md: commit c0f46a959.
- Native experiment compiled/tested and pinned source s28/src/main.rs: commit 02253a06f, SHA-256 fed113a69db38130a4fae7ed515803fa62efc56879683d8df83e03b4ca786f09.
- S28 native DEV lock: s28/evidence/S28-DEV-LOCK.json, SHA-256 a7934d3523c5636c60ff97c4210baa1a38020a5ab0bd7f02a6dc35680563c99b.
- Exactly one-open S28 posthoc transfer: s28/evidence/S28-TRANSFER-ONCE.jsonl, SHA-256 37645773a448ea6c8a5dfc80c8eac33f59bad879bb42aa89a7850ab2e027a121.
- Independent Python integer replay s28/verify.py reimplements native 64D lifting butterfly forward (six stages, Q15 integer Givens beta, integer rounding and native KV scoring), then verifies all 12 selected 192-angle vectors' hashes, complete TRAIN/DEV/TEST metrics, frozen gates and archived code/order/lock hashes. The archived receipt is s28/evidence/INDEPENDENT-VERIFY.json, SHA-256 3b867ed87e66539838cb4f76304b5f6f642566c74e2bb77975939ef064c33884.
- Two S28 Rust structural tests passed. Original V4 model, tokenizer and production paths were untouched. The original S21 reserved TEST remains unopened. No CUDA or self-fed generation parity is claimed.

The independent Python verifier reconstructs the **native integer forward scores and fixed selected weights**, not the complete native training gradient trajectory. The original Rust executable contains the training algorithm and native reverse-mode; no independent full-gradient parity claim is made.

## Mathematical and architectural implication

The experiment strengthens a specific distinction: **optimization capacity is not the same as relational transport**. Reversible learned butterfly motion can make familiar frozen recurrent views pair correctly, yet does not learn transferable compatibility across new actor identities. Using both oracle-timed actor-end states restores substantial reciprocal performance without fitting, suggesting that **state availability and timing** are first-class problems. It does not prove information-theoretic actor identity loss at any later stage.

**Next experiment:** build a genuinely causal, trainable actor-conditioned state register on an isolated native research branch. Its gate must infer when the actor-conditioned representation should be captured/retained using ordinary token-conditioned recurrent observations (not an externally supplied source-ID dictionary), carry it through the source-to-value and question-to-answer gaps, and use its *same* learned binding coordinates to write/read original native value-token memory. Factorial negative controls must include false latch timing, exchanged actors and values, matched final-BPE subtokens, full visible memory competition, natural-token self-fed answer and EOS. A diagnostic oracle actor-end latch should be included only as a mathematical ceiling, never accepted as a serving solution. All data should be prospectively sealed for that later trained architecture.
