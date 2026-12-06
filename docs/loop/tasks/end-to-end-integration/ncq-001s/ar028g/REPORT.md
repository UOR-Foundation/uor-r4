# AR-028g: Original native BPE gradient grouping versus step-count-matched AdamW

**Disposition: real original native optimizer execution completed, independent numerical audits PASS, and candidate semantic actor binding FAILS. Retain research only. No checkpoint or runtime promotion.**

## Frozen research inputs and intervention

Original UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and original ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Original TRAIN articles0,2,3 only: 24 actor questions, paired into 12 shared factual passages with two queried actors, crossed fact order and value assignments. All underlying native original BPE WQ/WK training gradients were genuinely obtained in earlier AR028f optimized Rust BPTT, with full 11,264-dimensional i64 arrays per 24 correct-target and 24 deliberately WRONG other-actor next-BPE examples, in ring1 and ring7. All AR028f original source receipts re-SHA256 verified and immutable.

This phase does not recompute gradients after each step. It uses authentic FROZEN original native BPE gradients as inputs to real native WQ/WK-only AdamW under unchanged original scoring and original shift8 research-only integer source competition. This is a frozen-gradient optimizer grouping experiment, NOT online BPTT or learned source-index supervision. Physical writer identities serve only as POSTHOC grading, never optimizer targets. Original strict article1/4/5 training labels and sealed S21 TEST unopened.

Two preregistered native experiments, each with correct and deliberately WRONG BPE training controls per topology:

- Full one-step native optimizer: exact sum of 24 saved real original next-BPE WQ/WK gradients, one original AdamW update, lr_q8=8192, wd_shift20, eps16, seed0. The complete source rankings, loss, output and Q15 weights matched previously executed original AR028f native one-step results EXACTLY per example.
- Actor-question paired twelve-step native optimizer: original 12 factual passages in deterministic TRAIN roster order, each step uses the original two BPE gradients for the two questions about the same passage, moments carried across 12 native AdamW updates, seeds0..11.
- Step-count-matched uniform twelve-step native optimizer: EXACT same aggregate 24-case gradient, split independently for each signed i64 WQ/WK coordinate into twelve values by integer truncation and deterministic signed remainder distribution. Every coordinate sums back to the original true or wrong BPE full gradient EXACTLY; moments, 12 native steps, LR/WD/eps and seeds0..11 match actor-paired schedule, but no question pairing enters per-step gradient construction.

Uniform pairing alone preserves the original batch sum EXACTLY, and subtracting each example's global mean gradient makes the sum ZERO by identity, not a useful learning method. Full one-step versus paired twelve-step has DIFFERENT optimizer-step budget; the uniform twelve-step control is essential to interpret differences.

## Native correct-BPE-trained results

| Original TRAIN measure after actual AdamW | Ring1 full 1 step | Ring1 paired 12 | Ring1 uniform 12 | Ring7 full 1 step | Ring7 paired 12 | Ring7 uniform 12 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Requested actor physically TOP1 source | 2/24 | **12/24** | **12/24** | 0/24 | **13/24** | **12/24** |
| OTHER actor physically TOP1 | 2/24 | 12/24 | 12/24 | 0/24 | 11/24 | 12/24 |
| Both reciprocal questions choose respective asked actor TOP1 | **0/12** | **0/12** | **0/12** | **0/12** | **1/12** | **0/12** |
| Real correct original greedy next BPE | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** | **0/24** |
| Correct original BPE next-token loss total (lower better) | 43,723,455 | 39,796,331 | **39,186,829** | 44,406,965 | 40,105,815 | **39,756,111** |
| Ordinary4 last-next-BPE loss (lower better) | 6,643,443 | 6,654,379 | **6,652,986** | 6,532,968 | 6,537,847 | **6,535,100** |

Original frozen nonexperimental shift0 ordinary4 sentinel: 5,223,808 ring1 and 5,226,209 ring7. All shift8 learned alternatives substantially FAIL ordinary-text nondegradation.

## Wrong-target controls and the one ring7 exception

| Original correct-BPE evaluation after deliberately WRONG-target BPE-trained native AdamW | Ring1 paired 12 | Ring1 uniform 12 | Ring7 paired 12 | Ring7 uniform 12 |
| --- | ---: | ---: | ---: | ---: |
| Requested actor physically TOP1 | **12/24** | **12/24** | **12/24** | **12/24** |
| Reciprocal correct actor TOP1 pairs | **0/12** | **0/12** | **0/12** | **0/12** |
| Actual correct greedy BPE | **0/24** | **0/24** | **0/24** | **0/24** |
| Original correct BPE NTP loss | 39,835,665 | **39,205,788** | 40,147,413 | **39,888,890** |
| Ordinary4 last-BPE loss | 6,652,365 | **6,651,662** | 6,537,186 | **6,536,541** |

Ring1 paired correct and paired WRONG native optimizers select the SAME physical TOP1 source across all 24 same-input comparisons; their greedy outputs are also identical. Within each of all 12 factual passages, the same actor key wins for BOTH questions, so one query correctly ranks that actor and the other fails. The resulting 12/24 correct TOP1 count does not demonstrate relational actor discrimination. The uniform-12 control gives the same 12/24 and zero reciprocal source pairs. Hence the large 2/24 to 12/24 TOP1 change arises predominantly from repeated original AdamW updates, not uniquely question pairing.

Ring7 has a narrow, genuine TRAIN exception. Correct-target paired twelve-step optimization changes native top1 with the question for exactly ONE original passage: article0 with reversed fact order and unswapped assignments. It yields 1/12 reciprocal physical source TOP1 pairs, compared with 0/12 for WRONG-target paired optimization and both correct/wrong uniform twelve-step controls. Correct-vs-WRONG paired target changes selected first writer for 1/24 original queries, but never changes the actual greedy BPE, which is WRONG in 24/24. This is a single TRAIN passage effect, not heldout generalization or a functioning geometric language model.

With matched twelve-step optimizer budget and exact equal gradient total, UNIFORM source-independent training yields LOWER original next-BPE loss and LOWER ordinary4 loss than passage pairing in both rings: correct-target paired-minus-uniform original NTP loss is +609,502 ring1, +349,704 ring7; ordinary4 difference +1,393 and +2,747. Therefore paired grouping is NOT a generally superior optimization mechanism. The ring7 1/12 result is worth further targeted falsification but fails generated-answer and ordinary-language gates.

## Native integrity and independent verification

AR028g ORDER.md and later supplementary STEP_MATCHED_ORDER.md were separately committed to GitHub BEFORE their respective original native runs. Origin/main was the source branch, with strictly research-feature-gated integer source score shift8 ported into the frozen original Rust harness; nonresearch shift0, original model weights/serialization, output head and ByteBPE remain unchanged. Actual optimized offline native Rust build and two ring1/ring7 paired-vs-full runs completed with 241 JSONL rows each; two 12-step native uniform control runs completed with 125 JSONL rows each. No NEW BPTT was run in AR028g: 48 per-topology genuine original BPTT gradient observations from AR028f were REUSED, not silently described as new gradients. Actual native WQ/WK original AdamW optimized steps were executed on Wick with moments retained as specified.

Independent saved-only audit.py recomputes original full 11,264D WQ/WK gradients from every original TRAIN actor-pair BPE vector, checks exact sum parity and mean-centering-zero identity. native_audit.py checks original genuine one-step AdamW forward RESULTS bit-for-bit against the pinned AR028f native receipt for every original TRAIN question, and verifies actual physical source causal lag/selected TOP1, Q15 sparsemax positive support, original next BPE loss/greedy, 12 reciprocal paired actors and original ordinary4. step_matched_audit.py independently reconstructs the full 12-way signed i64 uniform gradient division and EXACT gradient sum parity, matching real native optimizer step count/seeds/hyperparams, and independently recalculates every real native source/greedy/ordinary result and compares with the completed paired native pilot. ALL THREE independent audits PASS and reproduce byte-identically. Saved auditor does NOT rerun the original native full model, BPTT, AdamW moment math or stochastic rounding; original Rust executed those operations.

Original AR028f source gradient receipts, all four new original native JSONL+stderr files, and all independent audit JSON passed SHA256 and were mirrored byte-identically from Wick NVMe research storage to Plexpool research ZFS. GitHub evidence contains compact step-matched numerical summary, all 288 after-optimizer actor-source/greedy case records, native source/binary/model/tokenizer hashes and three independently replayed audit digests.

**Hard disposition: KILL / RETAIN RESEARCH ONLY.** Exact original BPE source TOP1 reciprocity, later-presented generated BPE, complete generated reciprocal passage and ordinary4 nondegradation remain insufficient for model promotion. No checkpoint created or promoted; S21 TEST stays sealed; no rented GPU.

## Next falsifier

The next useful test should isolate why source TOP1 election and the actual generated BPE remain so disconnected. On frozen native user prompts, instrument source-value contributions through the real projected coarse/fine output readout, optionally comparing a read-only source-value ablation with source ranking unchanged. Use the ORIGINAL hierarchical native next-BPE objective and real source memory values, not a source-index-labelled training oracle. Compare both actor question presentations and wrong-output target controls, with no promotion until reciprocal actual generated BPE and ordinary4 nondegradation pass. Another blind training-rate or pairing sweep is not justified by AR028g.
