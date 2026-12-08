# AR-028f: Original native BPE WQ/WK parameter-gradient and AdamW coupling

**Scientific disposition: native Rust BPTT and original integer AdamW execution PASS; independent full 11,264-dimensional parameter-vector audit PASS; semantic actor source election and generated BPE still FAIL. Research retained, NO checkpoint promotion.**

## Frozen original experiment

Original UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, original tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Native optimized Rust on Wick, 24 original TRAIN actor queries from articles0/2/3, original correct BPE and deliberately wrong other-actor BPE target, independently for ring1 and ring7. Each native correct/wrong arm accumulates 24 actual original masked next-BPE WQ/WK gradients and executes ONE native original WQ/WK-only AdamW step at lr_q8=8192, wd_shift20, eps16 and step_seed0. One separate native WQ/WK zero-gradient AdamW step on the frozen model measures weight decay/rounding without any original NTP gradient. Total **96 actual original native BPTT passes** across both topologies; no source-index labels in gradient or optimizer and no trained checkpoint persisted. Original strict articles1/4/5 receive NO gradient (existing reference/prepared parity only); sealed S21 TEST not accessed. Production nonresearch source-score behavior unchanged; opt-in shift8 competition and Q26 original straight-through derivative are reset at completion.

For each of 48 native per-example BPE gradient cases per topology, complete 11,264D original i64 WQ and WK parameter-gradient vectors were recorded. Native actual 11,264D signed integer parameter changes from AdamW were recorded for both projections, as were the ZERO-gradient AdamW control changes. Original physical source writer TOP1, actor-vs-other and actor-vs-protocol native Q/K margin, original generated next BPE and original true-target next-token hierarchical loss were evaluated BEFORE and AFTER both BPE-trained updates, and after zero-gradient-only update.

## Native gradient and actual optimizer update

| Original native measurement | Ring1 | Ring7 |
| --- | ---: | ---: |
| Correct vs WRONG BPE batch WQ gradient cosine | **+0.993386** | **+0.992317** |
| Correct vs WRONG BPE batch WK gradient cosine | **+0.992018** | **+0.992528** |
| Batch WQ correct-minus-wrong gradient norm divided by mean gradient norm | 0.1334 | 0.1243 |
| Batch WK relative difference over mean norm | 0.1382 | 0.1226 |
| Median per-example true/wrong WQ parameter-gradient cosine | +0.5842 | +0.4753 |
| Median per-example true/wrong WK parameter-gradient cosine | +0.3748 | +0.3715 |
| Correct-target WQ actual AdamW update cosine to its loss gradient | **−0.48177** | **−0.48022** |
| Correct-target WK actual AdamW update cosine to loss gradient | **−0.43928** | **−0.43235** |
| Native WQ updated coordinates (original correct target) | 10,364 | 10,354 |
| Native WK updated coordinates (original correct target) | 10,363 | 10,345 |
| ZERO-gradient native AdamW updated WQ coordinates | **1,903** | **1,903** |
| ZERO-gradient native AdamW updated WK coordinates | **1,907** | **1,907** |

The original quantized integer AdamW updates are broadly loss-descending at the WQ/WK parameter level: all four correct/wrong, ring1/ring7 WQ/WK gradient-dot-update sums are negative. They are not simple Euclidean steepest descent: integer first/second moments, weight decay, rounding, parameter limits and sparse support contribute, so an update cosine of about −0.43 through −0.48 is not automatically a broken optimizer. The zero-grad update changes approximately 1,900 coordinates in each WQ/WK projection, confirming that nonzero parameter changes cannot alone prove an NTP-directed source gradient.

The critical distinction is between *individual* and *aggregated* source supervision: individual 24 TRAIN examples show substantially different correct/wrong BPE parameter gradients (median cosine ~0.37–0.58), but aggregate batch correct/wrong gradients are nearly PARALLEL (~0.992–0.993). This is direct numerical evidence of a dominant shared batch-gradient direction masking a smaller target-conditioned contrast; not proof that the current code has a particular mathematical bug.

## Score margins and actual generated BPE

Original actor score difference is the actual native shift8 score for the requested actor writer minus that of the OTHER actor writer at the final prompt read. All changes below sum across 24 original TRAIN actor prompts.

| Observable after native WQ/WK update | Ring1 | Ring7 |
| --- | ---: | ---: |
| Change in actor-relative margin sum after CORRECT-BPE training | **+31** | **+28** |
| Change after deliberately WRONG-BPE training | **−29** | **−31** |
| Change from ZERO-gradient AdamW only | **+2** | **0** |
| Correct-minus-WRONG trained actor margin difference | **+60** | **+59** |
| Requested actor writer physically TOP1 after CORRECT training | **2/24** | **0/24** |
| Requested actor writer physically TOP1 after WRONG training | **2/24** | **0/24** |
| Reciprocal correct actor TOP1 source pairs | **0/12** | **0/12** |
| Correct actual generated greedy next BPE after either target | **0/24** | **0/24** |
| True-target original 24-case NTP loss BEFORE updates | 45,110,765 | 46,063,347 |
| True-target original NTP loss AFTER CORRECT update | 43,723,455 | 44,406,965 |
| True-target original NTP loss AFTER WRONG update | 43,725,758 | 44,408,719 |
| Ordinary4 last-BPE loss AFTER CORRECT update | 6,643,443 | 6,532,968 |
| Frozen nonexperimental shift0 ordinary4 reference | **5,223,808** | **5,226,209** |

For all 24 same-input original TRAIN queries, correct-target-trained actor score exceeds the WRONG-target-trained score on **16/24** ring1 and **19/24** ring7 examples; lower on 5 and 4, with 3 and 1 ties. Median relative shift is +3 native quantized competition-score units ring1 and +2 ring7, ranges [−5,+8] and [−1,+11]. Despite this small real target-conditioned actor score difference, the actual FIRST selected physical writer is IDENTICAL for correct and wrong training on **all 24 same inputs in BOTH topologies**. Thus the target-specific gradient signal survives quantization as a very small source-score difference, not a changed retrieved relationship or correct BPE generation.

The source score margin contrast does not prove useful end-to-end learning. Both target variants have identical actual actor TOP1 winner counts and zero correct greedy BPE, while ordinary4 is materially worse under the shift8 source competition than the original baseline. No model promotion or generated reciprocal episode is justified.

## Independent audit, provenance and limits

Original preregistered ORDER.md was committed on a branch from canonical origin/main BEFORE new native source edits or experiment. Research-only score scaling and original BPE WQ/WK-only harness were ported surgically; optimized offline Rust cargo check and release build PASSED. Actual ring1/ring7 native runs each exited successfully with **202 original JSONL records**: frozen input seal and reference/prepared parity; 5 real original 24-case evaluations (correct before/after, wrong before/after, frozen zero-gradient optimizer after), 20 bounded original ordinary4 cases, 48 complete original per-case WQ/WK gradient vectors, 2 full original batched gradient and actual parameter change arrays, 2 original AdamW receipt rows, 1 zero-gradient AdamW control and original unchanged-model research exit seals.

Independent saved-only Python audit.py independently re-sums every i64 11,264D WQ/WK batch gradient from 24 actual original NTP case gradients, verifies exact original batch gradient dot actual signed integer parameter change, computes correct/wrong batch and per-case gradient cosines, actual optimizer update alignment and zero-gradient control-corrected direction, actual physical writer causal TOP1/support, original native actor score margin and next-BPE loss/greedy outputs, ordinary4 totals and frozen model/checkpoint source hashes. Every result PASS and audit reran byte-identically. The Python auditor does NOT replay original native AdamW moment arithmetic, stochastic quantization, full model forward or BPTT. Native Rust performed these computations unchanged.

Both raw original ring1/ring7 JSONL and stderr SHA256 passed and are mirrored byte-identically to Plexpool. Original native binary/source/checkpoint/tokenizer SHA256 receipt in evidence/native-binary-source-inputs.sha256. Full native raw gradient/update and original independently reconstructed audit JSON also mirrored Plexpool with digest evidence. GitHub contains evidence/native-parameter-coupling-summary.json and original-native-48-matched-actor-score-margins.csv; full 11,264D vectors remain in original native receipts and full independent audit. No trained checkpoint was promoted, no strict training gradients or sealed S21 TEST were used, and no rented GPU.

## Next falsifier

The next useful track is a frozen, source-index-free **batch common-mode cancellation versus actor-conditioned differential gradient** comparison, using exact original BPE target-only gradients without introducing the known actor source as a new loss teacher. Distinguish full-batch averaging from paired question-specific parameter gradients under identical NTP budgets, and measure signed actual physical actor source ranking and generated BPE after real native optimizer updates. Alternatively, a bounded native directional finite-difference test of source-score margins along the actual full trainable WQ/WK parameter update would help isolate whether the gradient projection versus quantization is the remaining bottleneck. Ordinary4 and complete reciprocal generated BPE gates remain necessary. Do NOT simply increase epochs or claim the model is solved.
