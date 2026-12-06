# AR-027v: frozen original native projected hierarchical output and copy-head test

**Native result: actual original two-stage projected output probes completed. Independent saved-only copy arithmetic audit PASS. Semantic next-BPE generation remains FAIL, so no checkpoint promotion.** The experiment executed the original frozen UORBFY04 model SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and original ByteBPE tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 in actual optimized native Rust on Wick, ring1 and ring7 research geometry. Only the original 24 TRAIN actor questions (article0/2/3; two actor sides, fact order and value assignment), and matched deliberately wrong other-actor original BPE target. Strict articles1/4/5 gradient labels and sealed S21 TEST unopened. No model parameter change, optimizer step, inference arithmetic modification, new training or rented GPU.

## Correct original operator: projected hierarchical head, not U dot R

Unlike the AR027u read-only U1024 dot R1024/cosine comparison, AR027v runs the ORIGINAL learned hidden coarse/fine projection and actual hierarchical 64-cell coarse plus conditional 64-slot fine score heads. The original output-head score is an integer dot of its own projected hidden vector h_coarse or h_fine against that head's learned row, rounded with its original head_dot_shift(dim); optional copy votes are mixed with **separate coarse and fine Q15 gates** via native kv_mix/kv_mix_heads. For each original input the true and wrong next-BPE tokens have DIFFERENT coarse output cells, so naive direct fine-logit subtraction is NOT a global output-vocabulary margin. Original genuine masked next-BPE loss (coarse+fine) is taken from native research_native_target_loss_probe, and actual greedy token from native model.step. We do NOT reduce the hierarchical conditional output to an unearned flat dot-product classifier.

Native original research-only instrumentation on the existing original target-loss probe records the real full projected 1024D h_coarse and h_fine, all 64 original raw and copy-mixed coarse scores, 64 original raw/mixed fine scores for each of true and wrong token's original coarse cells, actual selected copy vote slot-weight pairs, per-head 64-cell coarse and fine vote distributions, actual coarse/fine Q15 gates, original target and wrong-target native coarse/fine loss and actual original admissible greedy next BPE. No extra source-address gradient, scoring change, or new native operator.

## 24 original TRAIN cases per native topology

| Original actual native metric | Ring1 | Ring7 |
| --- | ---: | ---: |
| Correct greedy original next-BPE token | **0/24** | **0/24** |
| Original correct-target next-BPE loss lower than wrong-target loss | **13/24** | **12/24** |
| Actual coarse score of correct token cell greater than wrong token cell | 14/24 | 13/24 |
| Actual target-conditioned fine score of correct token greater than wrong-token fine score in its DIFFERENT cell | 13/24 | 12/24 |
| Original copy votes present | 24/24 | 24/24 |
| Actual copy voting for physical correct-token output slot | 2/24 | **0/24** |
| Actual copy voting for wrong-token output slot | 1/24 | **0/24** |
| Change from raw to copy-mixed coarse margin helps correct token | 11/24 | 11/24 |
| Change from raw to copy-mixed coarse margin hurts correct token | 13/24 | 13/24 |
| Change from raw to copy-mixed conditional fine margin helps correct token | 13/24 | 12/24 |
| Change from raw to copy-mixed conditional fine margin hurts correct token | 11/24 | 12/24 |
| True and wrong next tokens share original output coarse cell | 0/24 | 0/24 |

All 24 cases have nonzero original copy votes/gates; original fine and coarse gate values happened to be identical in every case of THIS frozen checkpoint, despite the architecture supporting distinct gates under session-row filtering. Typical native original Q15 gates were around 20,100 through 20,270. This is an observed model configuration result, not a simplification of the actual native formula. True next-BPE token is never emitted by greedy decoding in these 24 original TRAIN actor questions. The relative native projected loss is only barely better than the intentionally wrong target in ring1 (13/24) and exactly half in ring7 (12/24), so AR027u's raw embedding mismatch is NOT simply rescued by the current learned projected head in these actual original prompts. However, because we did not modify or ablate output projections, this cannot prove output-representation mismatch caused the failure, or that tying embeddings would help.

## Independent audit and limitations

Each native optimized release run exited 0 with 27 original JSONL records (24 actor cases, original checkpoint/tokenizer seal, reference/prepared identity parity, unchanged-model exit seal). Raw SHA256 verified and byte-identical JSONL/stderr/checksum copies mirrored to Plexpool. The saved-only independent audit reconstructs all original copy selected-slot weights into each of the full 64 coarse and both true/wrong conditional fine copy-vote arrays, then exactly reconstructs each copy-mixed original native score using native integer Q15 summation, half-rounding and i32 clipping with correct gate type. It checks 24 unique TRAIN controls, exact permuted 64x64 target slots and native loss sum identities. Independent audit PASS and byte-identical replay. Complete native receipts and compiled source/input hashes are saved on Wick/Plexpool; GitHub includes audit.py and evidence/verified-native-projected-head-audit.json.

**Audit limit:** the independent saved-only checker begins with the ACTUAL original native raw projected head scores emitted by native Rust, then reproduces copy-mixing exactly. It does NOT independently derive h_coarse/h_fine from the full preprojection transformerless trunk or re-dot original 1024D learned R/C output weights, nor rerun the loss-and-grad_64 kernel or verify admissibility-filtered greedy argmax beyond observing the native output. Do not call this a full independent model forward verifier. The original Rust generated those values and executed its own original loss, unchanged. The auditor also reports fine-score margins across two DIFFERENT coarse cells only descriptively; the coarse/fine likelihood is hierarchical, so these conditional fine scores are not directly comparable as logits in one global head.

## Research implication / next falsifier

The actual trained output projection does not overcome the value-memory/lexical and source-election failures on this frozen TRAIN set. Before changing inference or tying output heads to inputs, test the **true token-conditioned coarse/fine output scoring and copy ablation** under exactly the same original native hidden vectors and same original candidate support. A strictly posthoc native no-copy counterfactual on the saved original raw projected scores (not a model runtime mode) can quantify how much active copy mixing changes actual full hierarchical target-versus-wrong loss and generated admissible choice. More importantly, a causal geometric memory/source mechanism needs actual actor-specific key competition and native next-BPE improvements, not merely raw vector alignment. Future changes require strict reciprocal physical source, original second-presented BPE, full generated reciprocal episode and ordinary4 nondegradation gates.

## Raw receipts

Original native JSONL /mnt/nvme2tb/r4-research/run-logs/ar027v-native-projected-head-ring1.jsonl and ar027v-native-projected-head-ring7.jsonl (and .stderr/.sha256), mirrored to /mnt/plexpool/uor-r4-corpus/ncq-ar-scratch/. Source binary and frozen SHA256 receipts in evidence/native-binary-inputs.sha256. Original research program protocol ORDER.md was committed before these real native runs, with no sealed test, no checkpoint promotion and no GPU expense.
