# NCQ-001S.54 | Original native fine readout repairs one fine-token error; quarter ordinary credit preserves heldout text, but reciprocal binding fails

**Disposition: COMPLETE, preregistered one native original-checkpoint Mac run exit0; independent read-only audit PASS. Native fine-credit reachability PASS; true original output-greedy improvement PASS; a predeclared context+ordinary partial loss Pareto PASS in the quarter ordinary fine arm; strict reciprocal/novel semantic learning qualification FAIL. No model checkpoint/serving/operator promoted.**

## Provenance and original native integrity

- Preregistration `S54-ORDER.md` committed **before executable work** at `fcf204f45`. Research-only Rust standalone harness pinned **before original frozen-model execution** at `feb695426`, on isolated branch `ncq/001s54-fine-readout-20261203` based on complete S53 head `37894b6b8`. Preserve parent protected GitHub PR chain S46–S53 and all immutable previous evidence.
- Original frozen UORBFY04 model SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, original tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, both verified by the native Rust experiment and independent auditor. Original reserved **S21 TEST unopened**. No source-address/gold memory-index gradient, actor/grammar selector, transformer or softmax fallback, inference-time oracle adjustment, production native serving/backward/AdamW modifications, or checkpoint promoted.
- Original native library **139/139 tests PASS**, S54 standalone harness **2/2 tests PASS** before the original execution. One original release run on the authorized Mac completed **exit0 in 292.29 seconds**, producing **458 immutable JSONL records** with original SHA256 `f824b7b1d876c0130c7c03d0b3571baf9158792892b639357f98c449cebcf762`. Independent read-only `s54/analyze.py` audit **PASS**, summary SHA256 `526afb438bc158442a1ec2b0bd45055469518c68788448446fa19f292e4f5179`. One original pinned run, no after-result retuning/repetition.

## Seven original integer native AdamW arms (128 steps each)

Each arm starts from the **same original frozen model** and fresh native optimizer moments. Native `lr_q8=512,wd_shift20,eps16,seed54,sparse_skip=true,learn_pkm_keys=true`, 128 **full original native AdamW updates** per arm, no adaptive selection.

Training uses only the frozen original S25 article0 **eight counterbalanced ordinary correct-next-token BPE labels** (both queried sides, reversed source order, swapped values), with the original default `accumulate_sequence_grad` fine and coarse gradient, original S36 `copy_only` WQ/WK credit, each eight-row aggregate normalized /4 toward zero. Additionally **four predefined, disjoint ordinary calibration TRAIN sentences** provide original default next-token BPE gradients isolated to fine-readout slots. These ordinary calibration sentences do **not** overlap the four S44 independent ordinary-text heldouts. No source or actor address supervision enters any gradient.

Original native frozen gradients have **20,352 nonzero WQ/WK**, **71,945 nonzero coarse-head**, **136,351 nonzero contextual fine-head**, and **237,763 nonzero ordinary-calibration fine-head** coordinates after /4. The original fine head comprises native `g_readout_emb` and `g_head_proj_fine`; only these original integer parameter slots are updated in fine arms, with checked integer mixing for the quarter ordinary calibration arm.

Exactly **seven arms**, including the explicitly preregistered **source gradient reversal** missing from S53: `zero`, `source_reverse`, `source_wqwk`, `source_coarse`, `source_coarse_fine`, `source_coarse_ordinary_fine`, `source_coarse_fine_ordinary_quarter`.

### Real native original NTP, step128

| Native full original trained state | Source8 TRAIN total | Source8 TRAIN coarse | Source8 TRAIN fine | Article1 8 heldout | Novel16 NTP heldout | Original ordinary4 NTP heldout |
|---|---:|---:|---:|---:|---:|---:|
| Matched **zero** | 17,638,025 | 8,829,417 | 8,808,608 | 16,052,392 | 33,266,717 | **5,235,904** |
| **Source reversal** | 17,609,770 | 8,802,261 | 8,807,509 | 16,037,449 | 33,541,132 | **5,232,083** |
| Source WQ/WK only | 8,803,906 | 4,387,170 | 4,416,736 | 12,317,905 | 22,033,802 | 5,236,862 |
| Source + original coarse | 6,844,300 | **2,427,564** | 4,416,736 | 12,023,048 | 21,453,639 | **5,231,337** |
| **Source + coarse + contextual fine** | **4,104,145** | **2,427,564** | **1,676,581** | **11,848,140** | **21,063,069** | 5,242,140 |
| Source + coarse + ordinary-calibration fine (no contextual fine) | 6,859,538 | 2,427,564 | 4,431,974 | 12,020,978 | 21,486,509 | **5,203,733** |
| **Source + coarse + contextual fine + ¼ ordinary fine** | 4,108,273 | 2,427,564 | **1,680,709** | **11,853,993** | **21,064,740** | **5,232,190** |

Important controls: reversing source WQ/WK gradient changes the original native objective but gives **0/32** correct actual greedy next tokens, and all default-matching source/coarse/fine arms beat its **17,609,770** original source8 TRAIN NTP. Crucially, full contextual fine training reduces **original TRAIN fine loss by 2,740,155** compared with source+coarse without fine. It also improves article1 NTP by **174,908** and novel16 NTP by **390,570** relative to source+coarse. This is true full native original NTP under trained weights, not the evaluation-only S52 copy-vote multiplier.

**Partial generalization tradeoff:** contextual fine alone worsens unrelated untouched original ordinary NTP **+6,236** versus matched zero. But the preregistered quarter ordinary-calibration fine mixed arm preserves the same real generated-answer count while improving original unrelated ordinary NTP **−3,714** versus zero, and still improves both article1 and novel NTP versus source+coarse. This is a **valid, bounded 4-sentence ordinary-heldout / contextual NTP partial Pareto** within S54's frozen seven-arm experiment. It does not demonstrate large-sample language preservation or full semantic binding.

The ordinary-calibration fine-only replacement also makes independent unrelated ordinary NTP better **−32,171** versus zero, but fails the novel-domain NTP nondegradation gate (novel NTP **21,486,509**, worse than the source+coarse reference **21,453,639**) and does not improve actual generated answers. Thus reducing unrelated loss alone is not evidence of successful context learning.

## Original native serving outcomes and error taxonomy

For **each** original trained arm, all original 16 exposed S25 contexts and exactly the same 16 fixed S49 novel contexts were evaluated via native `ButterflyV4Model::step` and matched `ButterflyV4Prepared::step_greedy`. Full 64 mixed coarse scores, full 64 selected-coarse fine scores, actual source first-head top8/strict sparsemax support, positive gold-target copy votes, source-key lag, original total/coarse/fine `accumulate_sequence_grad` and native research probe **strictly agree**. Total **224 real native `readout` records and 224 detailed original 64-cell `coarse_margin` records**, with original whole-head factor0/1 parity and source-agnostic factor½/2 diagnostics included but **never activated for serving**.

| Actual original native 32-context output | Zero | Source WQWK | Source+coarse | **Source+coarse+context fine** | Source+coarse+ordinary fine | **Source+coarse+fine+¼ ordinary** |
|---|---:|---:|---:|---:|---:|---:|
| Gold-source positive native sparsemax / actual target copy vote | 1 | 19 | **19** | **19** | **19** | **19** |
| Correct original target **coarse** cell | 0 | 4 | **9** | **9** | **9** | **9** |
| Correct actual original **greedy next BPE** | 0 | 4 | **8** | **9** | **8** | **9** |
| Novel-context original correct greedy /16 | 0 | 2 | **3** | **3** | **3** | **3** |
| Complete article1 reciprocal correct greedy episodes | 0 | 0 | **0** | **0** | **0** | **0** |

The original **one fine-only error** under source+coarse was exposed article0 reversed-order, queried side1 (row5). Native default **contextual fine credit fixes this one** without changing its correct coarse-cell selection or the positive original sparse source transport. Under source+coarse+fine the six mutually exclusive categories remain **13 no gold-positive source transport, 7 wrong pure-copy coarse winner, 3 correct pure-copy coarse cell defeated by mixed raw/coarse, 0 fine-only wrong, and 9 fully correct**. Source+coarse before fine had **13/7/3/1/8** respectively. Thus the remaining end-to-end limitation is primarily source election/copy competition and raw/copy coarse routing, not a general inability of the native fine head to change.

**Strict reciprocal generalization remains absent:** no completed article1 reciprocal actor-side correct greedy episode in any arm, and novel correct greedy remains at **3/16** for all the source+coarse joint arms, below the preregistered **4/16** threshold, even though those three successes span both reverse-order statuses and queried sides. Most improvement remains on historically exposed article0 TRAIN-derived contexts. New-context vocab is the S25 historical TRAIN-fixture pool, not new unseen token types; S21 TEST is still unopened.

## Gate decisions / independent read-only audit limitations

Independent auditor `s54/analyze.py` independently verified original input artifact SHA, exact frozen seven-arm grid including **source_reverse**, 458 receipt stages (`input_seal1,gradient_seal1,trained_model7,readout224,coarse_margin224,integrity_gate1`), original source8 TRAIN coarse+fine parity and article1/novel totals against actual 224 original model `step` rows, all 64 original native readout mixed scores, source copy target votes, fine/greedy outcomes, actual source-key lag, mutually exclusive 64-cell margin categories and all original Q15 mix integer score arrays/fixed copy-vote factor parity, original disjoint ordinary TRAIN vs S44 heldout, and every preregistered qualification gate. It **does not independently rederive the full native butterfly BPTT** or provide a promoted checkpoint; gradients and optimizer are original production code.

- **Integrity and native original head/greedy/score audit PASS** (one pinned native experiment, exact 7×128 native steps, original 224 readouts plus 224 margin records, S21 sealed).
- **Native fine-gradient reachability PASS:** original contextual fine gradient nonzero and changed fine parameters **86,167** versus **55** decay/rounding baseline; true original fine TRAIN loss decreased **4,416,736 → 1,676,581**.
- **Real source+coarse+fine original greedy-output improvement PASS:** actual correctness **8/32 → 9/32**, with native source gold support and target-copy vote unchanged at 19 and original correct coarse cell unchanged at 9.
- **Reverse control PASS:** original source TRAIN loss of source+coarse+fine and quarter ordinary fine each decreases versus zero and reversal, and genuine native reversed source gradient predicts no correct greedy answers.
- **Independent ordinary-text heldout nondegradation PASS for the quarter ordinary mixed fine arm**, with article1+novel NTP both improving versus source+coarse. **This is the first genuine partial source+coarse+fine versus ordinary-text Pareto success in the preregistered S46–S54 branch.**
- **Strict reciprocal article1 binding FAIL** across all seven arms (zero complete reciprocal greedy episodes), **novel greedy gate FAIL** (3/16 less than 4/16). Consequently **FULL SEMANTIC LANGUAGE LEARNING QUALIFICATION FAIL**, no serving/optimizer/checkpoint promoted.

## Next recommended S55 (not performed)

The most promising S54 joint branch maintains authentic improved coarse/fine original greedy correctness and the four-sentence ordinary heldout. Stop optimizing only the original 8 article0 TRAIN BPE losses. Preregister the next **identity-independent reciprocal-episode coverage** training panel from **different actor/value pairs**, with genuine original next-token supervision, strict withheld reciprocal identity+source-order+lexical-surface contexts and a genuinely larger unrelated ordinary test set. Test original *per-example* gradient directions and parameter-group interference between WQ/WK, coarse, fine and ordinary calibration, with native original optimizer updates; no selected gold memory entry, actor address/grammar, transformer/softmax, manual 2× copy strengthening, or S21 TEST. The key scientific hurdle is moving from **9/32 locally correct** to **reciprocally correct contextual binding on independently heldout actor pairs**, not another source-loss-only improvement.
