# NCQ-001S.50 | Sparse source transport succeeds more often than hierarchical coarse output selection

**Disposition: COMPLETED single pinned original native Mac experiment, read-only independent audit PASS. Readout separation PASS; causal copy-vote ablation/parity PASS; full original geometric language learning qualification FAIL.** Under balanced WQ/WK native copy-credit, 19/32 evaluated prompts have original positive gold-source sparsemax mass **and a positive actual native copy-slot vote**, but only 4/32 select the gold token's correct hierarchical coarse cell and only 4/32 produce the correct greedy next token. The remaining 15 positive-copy-but-wrong responses are **coarse-cell selection failures**, not observed fine-cell failures on these prompts. This is a bounded, causal native-model readout diagnosis, **not a learned universal decoding solution**.

## Immutable preregistration, native code, model and run

- Protocol committed **before S50 harness implementation** in isolated worktree `ncq/001s50-readout-bottleneck-20261203` at `501658c70`. Research-only Rust executable pinned at `b3c816b2f` **before exactly one original frozen checkpoint experiment**. Based on complete S49 research branch head `74943b7dc`, with S46→S49 protected GitHub PRs still pending. No modification to native production read, butterfly layers, copy gate, hierarchical output, native original `loss_and_grad_64`, native AdamW or tokenizer.
- Original read-only UORBFY04 model SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Both hashes independently verified. **S21 TEST remained sealed**, no semantic/source-address target or actor/grammar rule entered training, no checkpoint saved or promoted, no transformer/softmax/dense runtime fallback.
- Original native-vector library **139/139** tests passed; S50 research harness **2/2** tests passed before the original frozen checkpoint was executed. One original native release run exited **0**, after 106.99 seconds; exactly **102 immutable JSONL receipt records**, original SHA-256 `cbd0b47206e8c23d060794fee5ee0148732115d0a513ae797f3943bc5ac596ff`. Independent audit `s50/analyze.py` passed, summary SHA-256 `6260931b27a545585fb42ba7c3a61a42e64f0aff7cdae62cc1403dbbdd46d605`. No after-result retuning, source-targeted intervention or second native run.

## Original next-token-derived balanced learning, independent controls

S49's original frozen balanced article0 eight-example `copy_only` WQ/WK gradient was recomputed from **ordinary next-token token targets only**, normalized by4 toward zero. Arms `zero`, `balanced_copy` and `balanced_reverse`, cloned from byte-identical original checkpoint with fresh optimizer moments, each underwent exactly **128 original native full AdamW steps** with `lr_q8=512,wd_shift20,eps16,seed50,sparse_skip=true,learn_pkm_keys=true`. Only trainable shared WQ/WK gradient slots nonzero in nonzero arms. No labels of *which memory source entry is correct* entered training, optimizer or ablation selection.

At original model step128:

| Original native condition | Balanced eight-prompt article0 TRAIN NTP | Article1 original NTP heldout | 16 novel original NTP | Ordinary unrelated four-sentence NTP |
|---|---:|---:|---:|---:|
| Exact zero-gradient AdamW | 17,671,646 | 16,118,820 | 33,278,818 | **5,232,991** |
| **Balanced original copy-credit descent** | **8,686,790** | **12,248,750** | **21,572,337** | 5,234,261 |
| Exact copy-credit gradient reversal | 17,643,314 | 16,103,670 | 33,560,681 | 5,229,697 |

Original TRAIN, article1 and novel NTP losses improved substantially under correct-label balanced copy-credit. But unrelated ordinary-text NTP **worsened by 1,270** relative zero, and the reverse-gradient control improved ordinary loss. Full original semantic-learning qualification remains **FAIL**, independently of any readout mechanism success.

## Exact original native step/vote/readout parity on 96 prompts

S50 evaluated all **16 original historically exposed S25 source-order/side/swap contexts** (8 article0 and 8 article1) and the **same preregistered S49 16 novel-context article2–5 prompts** (both orders, sides and lexical question variants), for all three arms. Each evaluation compared:

1. Original native `ButterflyV4Model::step()` output and `ButterflyV4Prepared::step_greedy` on the identical prefix, asserting **greedy token equality**.
2. Original actual visible causal KV head0 writer, full rank/top8, strictly positive `kv_sparsemax` mass, read-only historical source-gold step and original writer provenance. The original gold source index was **never used to choose a training direction or vote intervention**.
3. Original native public `copy_votes` using genuine prepared cached `KvStepCache`, `KvMemory`, `vocab_perm`: head gates, slot-weight votes, and original `kv_mix`/multihead composition.
4. Research-only byte-equivalent reproduction of the exact original integer readout dot and native score-mix, asserting **all 64 original mixed coarse scores** and **all 64 chosen-coarse mixed fine scores** equal original `step()` arrays, per prompt.
5. Original exact total `accumulate_sequence_grad` NTP compared to native `research_native_target_loss_probe`, then the exact coarse+fine loss independently reconstructed using native original `loss_and_grad_64`, with **strict equality across every observed prompt**.

All **96/96** parity-sealed native observations passed. No alternate standalone neural serving path was substituted.

### Native head0 source versus output decoder

| Original native result, combined 32 exposed+novel contexts | Zero | Balanced copy-credit descent | Reversed copy-credit |
|---|---:|---:|---:|
| Correct historical source rank1 | 0/32 | **14/32** | 0/32 |
| Correct historical source strictly positive sparsemax | 1/32 | **19/32** | 0/32 |
| Positive *actual native target-slot copy weight* | 1/32 | **19/32** | 0/32 |
| **Correct source positive but greedy wrong** | 1/32 | **15/32** | 0/32 |
| Correct target **coarse** output cell selected | 0/32 | **4/32** | 0/32 |
| Original correct greedy next token | 0/32 | **4/32** | 0/32 |
| Actual head0 copy gate nonzero | 32/32 | **32/32** | 32/32 |

For balanced copy-credit, all 19 gold-positive source cases had a positive original native target-slot copy vote. Of those 19, **15** chose the *wrong target coarse output cell*. The remaining four chose the correct target coarse cell and all **four** generated the correct fine BPE token. **No case of correct coarse cell but incorrect fine slot appeared in this particular fixed 32-prompt panel.** This sharply implicates competition at the *coarse* native output selection as the immediate decision boundary, not an absent gold-source memory or entirely zero copy gate. However, the finding does **not** establish the coarse readout weights themselves as the sole cause: position dependence, shared WQ/WK geometry and copy-score competition may all influence the chosen coarse cell.

The real copy gate was nonzero in all 96 native observations, so a binary gate-off explanation is false. The head0 gate values were approximately 20,012–20,237 out of Q15 32,768 across arms and prompts. A positive selected source can transport copy votes while the final native mixed coarse output remains dominated by another cell.

## Three registered whole-vote ablations (no selected gold entry injected)

For every original model/prompt, recompute original **integer** hierarchical readout loss and exact target Q48 probability with the **same already-produced native hidden states** under:

- `gate_zero`: set every actual head's gate to zero; leaves head scores unscaled, removes all copy mixing.
- `slot_weights_zero`: leave gates unchanged, set **all original copy slot weights** to zero, rebuild source-free coarse votes.
- `all_candidate_slots_removed`: leave gates unchanged, remove **all** slot candidates, rebuilding empty coarse/fine votes.

All three are **source-agnostic** (no gold/rival address selected), applied to all 96 evaluation prompts. Each computed original native `loss_and_grad_64` coarse/fine losses and `target_q48_mass_with_votes` exact probability using the original math; the untouched baseline loss and all original mixed scores were independently cross-checked. **All ablation-recomputed loss and mass values were nonzero and 96/96 complete; all three ablations altered the original target probability.**

| Original arm, 32 observations | Gate-zero aggregate original-loss delta | Removing all copy slots aggregate original-loss delta | Prompts where removing slots worsens original NTP |
|---|---:|---:|---:|
| Zero optimizer | **+2,257,199** | +91,909 | 1/32 |
| **Balanced copy-credit descent** | **+26,815,669** | **+24,652,920** | **19/32** |
| Balanced gradient reversal | +2,019,982 | −145,547 | 0/32 |

Positive delta means higher native original next-token loss under the ablation, so copy was helping original loss. On balanced-copy states, deleting original all-candidate source votes raises original NTP loss in 19/32 contexts and improves it in the other 13/32. Thus the original copy votes are causally useful to prediction on many inputs but **not universally beneficial**. The source-positive/answer-wrong split still strongly favors coarse competition as the *observed* final-selection barrier.

**Crucial equivalence:** `slot_weights_zero` and `all_candidate_slots_removed` are two **numerically identical** all-source ablations in this architecture, verified for every native observation. They are redundant integrity/implementation checks, **not two independent causal effects**. `gate_zero` is numerically different from removing votes while retaining nonzero gates because a nonzero copy gate still scales the original neural score when copy slots are zero. Conflating gate-zero and slot-removal would give a false diagnosis.

## Independent audit, qualification and S51 next step

Receipt stage counts: `input_seal=1,gradient_seal=1,trained_model=3,readout=96,integrity_gate=1`, total **102**. Read-only `s50/analyze.py` verified frozen input hashes, original fixed 3-arm original AdamW and 32-prompt panels, 96/96 strict original coarse/fine/native loss/probe/prepared-greedy parity receipts, original original NTP sums over article0, article1 and novel contexts against arm aggregates, correct target-slot head0 vote transport, all three fixed vote ablations, the exact `slot_weights_zero` ≡ `all_candidate_slots_removed` identity, and every preregistered gate. It did **not** independently rederive entire native BPTT or prove global copy-head semantics.

- **Readout separation PASS:** gold source strictly positive in 19/32, but original prediction greedy wrong in 15 of those and coarse target chosen in only four.
- **Whole-vote causal ablation and original score parity PASS:** all 96 native observations, with no gold-entry selection in intervention, demonstrate measurable effect of original copy votes and exact original hierarchical loss calculation.
- **TRAIN NTP descent versus zero/reverse PASS; article1 and novel native NTP improvement PASS.**
- **Ordinary unrelated-text nondegradation FAIL:** balanced 5,234,261 vs zero 5,232,991.
- **Article1 reciprocal correct greedy answers and 4/16 novel greedy threshold FAIL**. (Balanced model has four greedy successes **across both panels**, not four on the novel panel.)
- **FULL SEMANTIC LEARNING QUALIFICATION FAIL**, no checkpoint/optimizer promotion.

**Recommended S51 (not performed here):** isolate **head-level copy mixture and coarse-cell competition** with fixed, label-blind *head/cell-neutral* diagnostics, an explicit true original-output-loss versus source-positive Pareto comparison, and original next-token-only **multi-panel learning gradients** that jointly preserve unrelated ordinary text and reciprocal outputs. Avoid source-address-targeted training, test-set optimization, hand-coded grammar, score-time oracle reranking, or transformer/softmax. The immediate bottleneck is no longer simply finding source candidates; it is turning correct source-positive **copy votes into the correct coarse output cell**, without degrading unrelated ordinary prediction.
