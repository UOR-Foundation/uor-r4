# NCQ-001S.27 | Learned integer diagonal matching does not transfer source identity

**Disposition: completed negative native on-Mac study. This is NOT a learned geometric induction circuit.** S27 consumed only the historically exposed original frozen V4 recurrent-state archive from S26. The experiment learned one shared 64-dimensional integer diagonal similarity metric, not a native V4 model, and used no actor-specific parameter lookup. Its source labels were available only for offline training and grading. No serving change, checkpoint modification or original S21/S22 prospective TEST opening occurred.

## Registration, implementation and locking

The exact protocol was committed in S27-ORDER.md at 75f7053c9, and the deterministic integer descent and DEV selection recipe in S27-METHOD-LOCK.md at c0390a203. Before model fitting, committed the 64-coordinate standalone Rust source and integer unit tests at 7b8e35845. The source archive was already exposed through S26 and pinned at SHA-256 e435196d057944ce5c390cdfa42116f4d11c2717ecb8769d61e9cd365489cce6.

Split by whole actor-name pair: articles 0-3 TRAIN (32 prompts), article 4 DEV (8), articles 5-6 posthoc transfer TEST (16). Both source orders, both value assignments and both actor questions stay in a single split. **This is an already exposed within-archive transfer test**, not a fresh prospective actor/value population. S27 separately locked the selected g vector before one-opening its own posthoc TEST. Selection-lock SHA-256 7abac64c8742c8fff6ee1be507ba86c231fe7b8946b6787d73cfcffee68ca2ca. One-open transfer SHA-256 d56184d138de7b04832382d08eb3e2685057507970dfe59d92e0520929020846.

The original pre-value writer and final assistant native normalized recurrent states are used as the two observations. An offline label identifies which of the two writer states belongs to the query. A shared integer diagonal g, initialized to +256 per coordinate and bounded to [-1024,1024], produces pairwise margin by one coordinatewise product and sum. Registered deterministic integer sign-descent trains on the correct or deliberately exchanged source label; frozen g is a control. Independently, source ACTOR-END instead of actual pre-value writer was tested as an explicitly oracle-assisted timing diagnostic. Hyperparameters: seeds 11,23,37, steps 1,4,16, epochs 0,1,2,4,8,16,32; only DEV performance determines the frozen choice.

## Actual PRE-VALUE writer result

Strict reciprocal means both actor questions prefer their own original value source within a single assignment/order condition. A complete article must pass all four assignment/order combinations.

| Arm | TRAIN reciprocal /16 | DEV reciprocal /4 | Posthoc transfer reciprocal /8 | Complete articles in any split |
|---|---:|---:|---:|---:|
| Frozen diagonal metric | 0 | 0 | 0 | **0** |
| Correct-label learned metric | 1 | 1 | **1** | **0** |
| Exchanged-label learned metric | 1 | 1 | **1** | **0** |

The posthoc transfer has 8/16 correct individual questions frozen, 9/16 correct-label trained and 9/16 exchanged-label trained. Thus the correct and deliberately incorrect supervision produce **identical primary transfer counts**, despite different selected weights and training seeds. No article achieved reliable reciprocal binding. The selected correct-label configuration used seed 23, step 4, epoch 2; exchanged control used seed 37, step 4, epoch 2.

## Source actor-END diagnostic oracle, not an inference mechanism

| Arm | TRAIN reciprocal /16 | DEV reciprocal /4 | Posthoc transfer reciprocal /8 | Complete article |
|---|---:|---:|---:|---:|
| Frozen actor-end metric | 0 | 0 | 1 | 0 |
| Correct-label learned actor-end metric | 4 | 1 | 1 | 0 |
| Exchanged-label learned actor-end metric | 0 | 2 | 1 | 0 |

The actor-end source state is **located using source-actor labels offline**. It cannot be substituted into normal inference with an analyst-supplied source ID. Its results are not a positive language-model claim.

## Independent evidence verification

The pure Python verifier reimplemented the registered source features, signed integer truncation, 64-dimensional score, frozen/shuffled-label training, exact deterministic SplitMix64 ordering, all DEV candidate scoring and tie-breaks, and the one-open posthoc transfer scoring. It independently reconstructed **all six exact selected 64-element weight vectors** and every TRAIN, DEV and transfer metric. It also verifies immutable protocol/source hashes, final evidence-lock SHA-256 and exact test receipt. See s27/verify.py and s27/evidence/VALIDATED.json.

Native Rust unit tests passed. The frozen original V4 checkpoint SHA-256 remains 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and pinned tokenizer SHA-256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377.

## What this eliminates, and the next test

**It eliminates sufficiency of the specific shared diagonal compatibility metric on this exposed frozen-state corpus.** It does NOT establish information-theoretic loss of actor identity from the original V4 recurrent state, nor impossibility of learnable integer-geometric transport. A coordinate rescaling cannot necessarily rotate two different native representational frames into one another or preserve a latched actor state across intervening language tokens.

A stronger next-stage experiment should construct and learn an actual *shared causal relation-transport operator* in native integer geometry, with state preserved from actor mention to the actual pre-value write boundary and from question actor mention to final answer boundary. It must learn from ordinary token observations, not accept an externally supplied actor ID or gold source at inference. Test true actor/assignment-disjoint held-out examples, full native reader competition, generated answers and EOS separately. Do not claim binding success from a rank change or oracle-timed state substitution.
