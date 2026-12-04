# NCQ-001S.58 | Physical-key-fixed source-margin attribution and original native query-conditioned training

**Preregisration before executable code and original frozen checkpoint run.** Isolated research branch ncq/001s58-fixed-key-geometry-20261203, from completed S57 head 82becf2c9. Original frozen UORBFY04 model SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e, tokenizer SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. S21 TEST remains sealed. No production native changes, actor-specific grammar, gold memory-address supervised gradients, transformer, softmax, manually strengthened copy gate, inference-time oracle or checkpoint promotion.

## Scientific failure and necessary correction

S57 demonstrated that same-passage actor-query swaps preserve full actor identity in actual native head0 Q64, but its signed gold-minus-rival score changes the gold label when the actor query changes. Therefore those score sign changes alone do **NOT** demonstrate physical source-key preference switches. S58 fixes both **physical** source keys (first and second presented fact, actual KV memory writer entries) for identical-passage query actor swaps. Only the native Q64 differs. Measure exact original native score for key_first and key_second under both actor queries, including whether their physical first-minus-second margin changes sign, real top8 sparsemax, actual copy vote and real next-token correctness. Source memory addresses are used ONLY for read-only diagnostic provenance and scoring, never to choose model gradients or output corrections.

## Frozen genuine identity and ordinary panels

Exact previous historical S25 TRAIN actors articles [0,2,3] 24 contexts, 12 same-passage paired actor swaps, both source orders and value assignments, both queried sides, original correct next-token BPE training labels. Strict S58 gradient-heldout articles [1,4,5] 24 prompts / 12 reciprocal pairs; extra article6 eight; alternative "Which item did NAME carry?" query for articles1,4,5,6 32 prompts. All 88 fixed prompts are original full model readouts at step128. Original S44 unrelated four and extended 16 S55 unrelated ordinary final-next-token BPE sentences evaluated only. Four separate predefined S51 calibration ordinary sentences supply original native fine readout gradient and remain separate from both heldouts. S21 TEST never opened. Historical S25 fixtures are NOT pristine program-wide unseen actor tokens, only excluded from this experiment's frozen gradient when held out.

## Physical-key-score and native geometric path protocol

At every original full native readout, obtain the actual KV memory keys from original production prepared session, exact source writer entry steps for first and second **physical** source facts in the fixed passage. Require native writer entry_step evidence, actual native key token and genuine key-lag provenance, retain same immutable first/second source key Q64 under actor swaps. For the original final query Q64 and source key arrays Kfirst, Ksecond, compute BOTH original exact production kv_score(q,Kfirst) and kv_score(q,Ksecond), and record their integer signed physical margin M = score_first-score_second, actual native top8 winner and positive sparsemax weights for the two source entries, copy votes, original greedy next token. For paired queries to actor0 versus actor1 with *identical source passage*, require exactly the same source key vectors and writer steps; evaluate M_actor0 and M_actor1 keeping their physical ordering fixed. Record M_actor1-M_actor0, first-versus-second winner (ties explicit) and genuine source-election switch. A mere sign change in gold-minus-rival after swapping labels DOES NOT count. Also record actor query full BPE trace and final native Q64 from prior S57 mechanism.

An evaluation-only source-agnostic geometric midpoint Qmid = signed integer trunc_toward_zero((Q_actor0+Q_actor1)/2) is scored against BOTH physically fixed keys using original kv_score, plus original exact i128 dot((Q_actor1-Q_actor0),(Kfirst-Ksecond)) and observed integer source-margin change. These are descriptive native score probes, NOT native serving or training outputs, not source-label-based reranking. Preserve actual original native top8 sparsemax and all original 64-cell mixed coarse and selected-cell fine readout parity and original true total/coarse/fine next-token objective.

## Predeclared four actual native original AdamW arms

Frozen original S36 copy_only source WQWK original next-token gradients on genuine 24 TRAIN prompts, separate first-fact12 and second-fact12 group gradient normalized /6 toward zero. Balanced WQWK = (Gfirst + Gsecond)/2 toward zero. Original full source24 default next-token coarse and fine native gradients /12; original four ordinary calibration fine gradient /4 and quarter-added. Exactly **four full genuine original native AdamW arms** from byte-identical frozen checkpoint/fresh moments, exactly 128 full native steps at lr_q8=512,wd_shift20,eps16,seed58,sparse_skip=true,learn_pkm_keys=true:
zero: zero gradient;
balanced_source: original BPE loss-derived balanced WQWK only;
second_source: original next-token loss-derived second-fact WQWK Gsecond only;
second_plus_readout_ordinary: second WQWK plus original full native coarse/fine and 1/4 ordinary-calibration fine readout credit.
No model checkpoint writes. No training on strict heldout identity, lexical prompts, unrelated ordinary heldout, or source memory position.

Original native evaluation: 4×88 = **352 real original greedy/readout and physical-key diagnostic rows**, **176 physically fixed query-swap pairs**, original 64 coarse and selected fine score parity and genuine total/coarse/fine loss, plus ordinary4 and ordinary16 native NTP each independently. One pinned original release Mac run and independent read-only audit.

## Hard gates

1. Frozen original input SHA, S21 sealed, prior evidence preserved, original core/harness tests, four actual 128-step original native models, 352 full original score/greedy/source readouts, 176 physical identical-source-key paired trace checks, original integer parity, independent audit.
2. Each actor-swap source passage is byte-identical, Kfirst and Ksecond physically identical in both query sessions, exactly one original fixed physical margin per query, real source-score sign switch correctly evaluated without changing labels. Report all source-switch counts and source-positive sparsemax and copy-vote behavior; even a physical margin switch is only a diagnostic if real output fails.
3. **Second-fact breakthrough:** at least ONE actually correct next-token greedy BPE for a strict heldout second-presented query under second_source or second_plus_readout_ordinary, not merely a gold-positive source vote.
4. **Reciprocal semantic gate:** >=3/12 complete original heldout actor-side query episodes AND >=3/12 strict rephrased reciprocal episodes, spanning >=2 identity pairs each.
5. Original4 AND expanded16 unrelated-text NTP each <= matched zero, TRAIN24 NTP below zero, strict and lexical heldout NTP <= balanced_source. Full semantic learner qualification requires all conditions. If not, **FAIL, no checkpoint or serving promotion**.

No retroactive thresholds or extra tuned original native arms. Commit preregistration before code, code before original run, one original run before immutable evidence and independently verified audit, dependent draft PR behind S57, protected canonical main preserved.
