# NCQ-001S.51 | Original native coarse-cell competition versus domain-preserving source-copy gradients

**Preregister before implementing S51 code and before original checkpoint execution.** Isolated research worktree `ncq/001s51-coarse-pareto-20261203` rooted at complete S50 research commit `9a6e9a75f`, pending protected GitHub integration of S46–S50. Frozen original UORBFY04 SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, original tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`; sealed S21 TEST never opened. No modified production native code, source-targeted parameter updates, actor grammar/semantic selector, softmax/transformer/dense runtime, or checkpoint promotion.

## Scientific question

S50 established that **19/32** historically gold-positive native sparsemax sources actually contributed positive native copy-slot votes, but **15/19** lost at original hierarchical coarse-cell selection. Removing the entire copy pathway causally worsened original NTP in 19/32, yet ordinary unrelated-text loss worsened under native 128-step balanced `copy_only` WQ/WK credit. Test whether combining ordinary next-token-only geometric credit with balanced contextual copy-derived credit changes native coarse-cell competition and protects unrelated language without sacrificing reciprocal generalization. Crucially, **do not train on the four ordinary S44 heldout sentences**.

## Fixed training panels and contrasts

**Source-domain TRAIN:** exactly S49 fixed 8 S25 article0 queries crossing queried side × reversed fact order × value swap, with original correct next-token BPE target. Original S36 research-only `copy_only` WQ/WK gradient computed once at frozen original checkpoint, raw 8-row aggregate divided by4 **toward zero**, giving `G_src`.

**Independent ordinary-text *calibration TRAIN*:** four novel predetermined ordinary sentences `A narrow trail curled through the cedar forest`, `The lantern flickered beside the window`, `Several birds crossed the morning sky`, `A wooden boat drifted near the shore`. For each tokenize using unchanged original BPE, mask exactly final original next-token position and compute frozen S36 `copy_only` WQ/WK gradient from correct original next token, sum four and divide by4 toward zero, giving `G_ordinary`. These four calibration examples are **not evaluation heldout** and never treated as independent evidence. No actor/source-label, explicit retrieval location or memory index in gradients. Original S44 **heldout ordinary** sentences stay unchanged and never enter gradient construction.

Fixed **six** original native AdamW arms from byte-identical original checkpoint and fresh moments:
1. `zero`: original full native zero-gradient AdamW.
2. `source_only`: original source-copy `G_src`.
3. `source_plus_ordinary_quarter`: `G_src + trunc(G_ordinary/4)`, integer toward-zero, no adaptive scaling.
4. `source_plus_ordinary_equal`: `G_src + G_ordinary`, integer WQ/WK component addition with checked i64 arithmetic.
5. `ordinary_only`: `G_ordinary`.
6. `source_reverse`: exact negation of `G_src`.

Same native AdamW full steps **128**, `lr_q8=512,wd_shift20,eps16,seed51,sparse_skip=true,learn_pkm_keys=true`; no feedback-based gradient updates, no early stopping or hyperparameter selection. At original step128 evaluate original 8-source TRAIN NTP, 4 calibration ordinary TRAIN NTP (explicitly in-sample), 8 exposed S25 article1 heldout NTP, **the same fixed 16 novel S49 prompt panel** NTP, and untouched 4 ordinary S44 heldout NTP.

## Exact readout and causal comparison

For each arm evaluate original 16 exposed S25 and 16 S49 novel prompts (32 × six=192 total native observations), using the original native source parser exclusively for evaluation. Reuse original S50 **parity-tested native** `ButterflyV4Model::step`, `ButterflyV4Prepared::step_greedy`, original `copy_votes`, original native `research_native_target_loss_probe`, original full next-token `accumulate_sequence_grad`, and byte-identical integer head-dot/mix. Preserve exhaustive **all 64 coarse scores and chosen 64 fine scores parity**, original total/coarse/fine loss equality, original full KV writer provenance, first-head positive sparsemax and true target copy-slot vote. Same fixed all-candidate copy ablations (gate0, all slot weights0, all candidate slots absent; the latter two are numerically redundant integrity controls). Do not inject the correct source into readout or manually repair a coarse cell. Report source-positive + vote-positive + wrong-coarse counts and native readout/gate contributions. Use original fixed reciprocal heldout article1 episodes and novel both-order/side/lexical splits.

## Preregistered gates

- **Integrity:** exact frozen model/tokenizer SHA256, S21 sealed, all six arms and all 192 original readout/parity/ablation rows, fixed ordinary calibration and heldout disjointness, no source/gold-address training, no model weight output.
- **Coarse-cell Pareto:** at least one joint source+ordinary arm must **increase correct target-coarse-cell selections** versus `source_only` on the 32 fixed contexts, and at least maintain source-gold-positive sparsemax and source-target copy slot vote counts; not count NTP improvement alone.
- **Ordinary heldout preservation:** joint arm must score **≤ zero-gradient original heldout ordinary NTP**, *not* just improve its four ordinary calibration TRAIN scores. Show separately article1/novel original NTP, both of which must be **≤ source_only** for a domain-nondegradation gate.
- **Full semantic learning:** original eight-source TRAIN NTP improve versus zero and source_reverse, domain-nondegradation and ordinary-heldout criteria pass, and ≥2 full reciprocal correct **greedy** article1 heldout episodes and ≥4/16 novel greedy answers. Any failed criterion: no qualified geometry-language learning or optimizer promotion.
- All causal ablations are whole-slot, target-agnostic, independent of historical gold memory index. Independent read-only auditor must rederive counts/gates and original experimental grid. Report negative findings as real outcomes; do not open S21 TEST or change protocol after inspecting native result.

Run original native library + standalone harness tests, pin exact code commit before **one** original native Mac frozen-checkpoint experiment; commit immutable receipt SHA256, auditor, full report to isolated research branch, protected dependent draft GitHub PR while ancestors remain queued. Canonical main merges only after protected checks; never merge drafts into ancestors or rerun after viewing results.
