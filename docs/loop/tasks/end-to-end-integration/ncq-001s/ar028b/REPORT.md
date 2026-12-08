# AR-028b: Native integer source competition learns source participation, not actor binding

**Scientific disposition: REAL original next-BPE-trained WQ/WK optimization completed on Wick; independent evidence audit PASS; proposed geometric score-competition change NOT PROMOTED.** Falsified sufficiency of broader nonzero source-gradient support to produce actor-conditioned correct BPE generation or ordinary-text nondegradation.

## Frozen original experiment

Original native UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, original ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN articles0/2/3 with 24 actor questions, both query actor sides, both fact orders, both value assignments. Four cloned-model arms per ring1/ring7: original shift0 and research score shift8, each learning from either correct native next-BPE or deliberately WRONG other-actor next-BPE. Exactly one original native WQ/WK AdamW update per arm with 24 masked original BPTT cases (lr_q8=8192, wd_shift20, eps16, step_seed0), 96 real backward passes per topology, 192 total. All other model parameters frozen and no checkpoint serialization/promotion. Source addresses used only to grade native source participation AFTER actual inference and never as supervised learning labels.

The new strictly research-feature-gated, thread-local integer competition operator scores each original native source with original Q18 kv_score first, then applies round_shift8 to scores before original deterministic top8 and native integer Q15 sparsemax; backward adjusts original source-score straight-through derivative shift to Q(18+8). The original shift0/nonresearch path is unchanged. No transformer, softmax, matmul, special actor-source labels, learned source-address oracle or arbitrary score substitution. Because the score path is rounded/clamped, the Q26 straight-through gradient is an approximation and not an exact discrete Jacobian. The native research shift is reset to zero after all arms, never written into a model file.

Four ordinary text controls were evaluated as **last-token next-BPE probes** from the original ORDINARY16 first four strings; this is a bounded TRAIN-era ordinary nondegradation sentinel, not an entire production language benchmark. The harness also performs the pre-existing reference/prepared identity-parity read on six original strict-pool cases; those cases receive **no gradient, WQ/WK update, or promotion evaluation**. The sealed S21 TEST is not accessed.

## Actual frozen native ring1 outcomes

| Ring1 actor measurement | Original shift0, before | Original shift0, after correct BPE update | Shift8, before | Shift8, after correct BPE update | Shift8, after WRONG BPE update |
| --- | ---: | ---: | ---: | ---: | ---: |
| Correct asked actor physical source in positive support | 2/24 | 6/24 | 17/24 | **21/24** | **21/24** |
| Paired reciprocal asked-actor physical source **participation** | 0/12 | 0/12 | 5/12 | **9/12** | **9/12** |
| Positive sparsemax support singleton | 19/24 | 12/24 | 0/24 | **0/24** | 0/24 |
| Actual correct greedy original next BPE | 0/24 | **2/24** | 0/24 | **0/24** | **0/24** |
| Later-presented actor correct greedy BPE | 0/12 | 0/12 | 0/12 | **0/12** | 0/12 |
| Complete correct reciprocal BPE generation pairs | 0/12 | 0/12 | 0/12 | **0/12** | 0/12 |
| Actual original 24-case correct-BPE loss sum | 49,551,202 | 45,114,098 | 45,110,765 | 43,723,455 | 43,725,758 |
| Ordinary4 last-BPE loss sum (lower better) | **5,223,808** | 5,223,884 | 6,643,031 | **6,643,443** | 6,643,347 |

Ring1 SHIFT0 under the original WQ/WK optimizer reduces TRAIN loss and yields two correct greedy tokens, but the WRONG-target trained shift0 model also generates two correct greedy tokens and the same physical source-support counts. Neither correct token is for the later-presented actor, and no reciprocal episode is correct. Thus even those two generated tokens are not controlled evidence of learning the actor relation from the correct supervision.

## Actual frozen native ring7 outcomes

| Ring7 actor measurement | Original shift0, before | Shift0, after correct BPE | Shift8, before | Shift8, after correct BPE | Shift8, after WRONG BPE |
| --- | ---: | ---: | ---: | ---: |
| Actual asked actor physical source positive support | **0/24** | 0/24 | 14/24 | **19/24** | **19/24** |
| Reciprocal actor **participation**, not exclusive correct election | **0/12** | 0/12 | 2/12 | **7/12** | **7/12** |
| Positive support singleton | **24/24** | 24/24 | 0/24 | **0/24** | 0/24 |
| Actual generated correct BPE | 0/24 | 0/24 | 0/24 | **0/24** | **0/24** |
| Later-presented/complete reciprocal generated correct episodes | 0 | 0 | 0 | **0** | 0 |
| 24-case actual original true BPE loss sum | 50,434,738 | 50,434,738 | 46,063,347 | 44,406,965 | 44,408,719 |
| Ordinary4 last-BPE loss sum | **5,226,209** | 5,226,209 | 6,532,708 | **6,532,968** | 6,533,061 |

## Actual gradient and optimizer evidence

At original shift0, ring1 has nonzero final native original Q-score gradients in **5/24** TRAIN cases and ring7 in **0/24**. Shift8 produces **24/24 nonzero final original Q-score gradients in BOTH topologies**. Native WQ/WK update is real and changes thousands of i16 projector coordinates. In ring7 shift0 the native optimizer still changes approximately 1,903 WQ and 1,907 WK coordinates despite zero final query score gradients; these are NOT evidence of gradient-directed actor learning, since native AdamW may apply weight decay/other accumulated credit. None of the experimental changes is persisted to the frozen UORBFY04 checkpoint.

Most crucially, the shift8 **wrong-target learning control has the SAME actor-source-support and reciprocal-participation counts** as correct-target learning: 21/24 and 9/12 ring1, 19/24 and 7/12 ring7. Ring1 SHIFT8 correct-target total NTP loss is only 2,303 lower than the deliberately wrong-target trained model on the original TRAIN true BPE evaluation, while ring7 differs by 1,754. Correct-target training does improve loss relative to its own shift8 before state, but not the actual generated target or reciprocal binding. This is a negative falsifier against interpreting broader competition or source participation as semantic learning.

**Precise terminology:** the 9/12 and 7/12 counts measure whether the *requested actor's physical key belongs to the positive sparsemax support in each of a passage's two questions*. They DO NOT establish that the requested actor outranks the other actor, wins as top1, or that the source is correctly copied/decoded. Wider support by construction can include both actors independent of the question. The actual greedy outputs and deliberate wrong-supervision controls expose exactly that limitation.

The original bounded ordinary-text sentinel is substantially degraded by shifted source competition: ring1 SHIFT8 correct after 6,643,443 vs original shift0 5,223,808, an increase of 1,419,635; ring7 6,532,968 vs 5,226,209, an increase of 1,306,759. Both shifted correct-target updates also slightly increase their ordinary loss relative to their own shift8 PRETRAIN state. Hence the research candidate fails the preregistered nondegradation gate even before strict heldout promotion testing.

## Verification and audit scope

Original Rust release Cargo check and optimized build completed offline on Wick. Real ring1 and ring7 native runs exited 0 and emitted **239 JSONL records each**: frozen input seal, pre-existing reference/prepared identity parity, four arms of 24 pre-update and 24 post-update actor observations, four arms of 4 original ordinary probes before/after, four native WQ/WK optimizer receipts, eight summary rows and final no-promotion seal. Original binary/native source, checkpoint and tokenizer SHA256 recorded. Full native JSONL/stderr SHA256 passed and were copied bit-identically to Plexpool with checksums. Independent saved-only Python audit.py validates original input and output schemas, all 24 actor TRAIN inputs/4 arms/2 phases and correct-vs-wrong before-state matching, physical writer causal lag, actual original positive Q15 sparsemax support and membership, exact per-case aggregate next-BPE losses and greedy tokens, ordinary4 metrics, all native training/update budgets and original shift0 baseline original loss parity (49,551,202 ring1; 50,434,738 ring7), and the frozen promotion gates. The audit PASS and bit-identical replay, mirrored to Plexpool. It does NOT reimplement native AdamW, gradient BPTT or full inference independently; Rust ran those.

Evidence files: evidence/verified-native-learning-audit.json, evidence/actual-native-before-after-cases.csv, evidence/native-binary-inputs.sha256, evidence/full-independent-audit.sha256. Full raw original model outputs preserved on Wick NVMe run-logs/ar028b-real-native-NTP-source-training-ring{1,7}.jsonl with byte-identical mirrored Plexpool originals. No optimizer continuation, model checkpoint promotion, or GPU rental.

## Hard-gate outcome and next falsifier

**KILL / RETAIN RESEARCH ONLY.** Shift8 passes increased gradient and physical source participation gates but FAILS later-presented greedy BPE, complete generated reciprocal actor pairs and original ordinary4 nondegradation. It also cannot distinguish correct from deliberately wrong BPE supervision by physical source participation. We should not merge these results into a promoted geometric runtime or claim frontier language capability.

The next research step must focus on a **query-conditioned relative source ranking** rather than widening positive support. A useful new preregistered actor-*label-free* loss would have to derive competition from actual next-BPE output and state while preserving the true vs wrong BPE control, and demonstrate that changing the question changes which actor key is top-ranked. It must NOT use the known physical actor writer step as a training target, and must pass full generated reciprocal and ordinary4 gates before promotion.
