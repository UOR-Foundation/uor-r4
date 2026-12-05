# NCQ-001S.51 | Ordinary copy-gradient calibration improves contextual NTP but fails the coarse-cell and heldout Pareto gates

**Disposition: COMPLETE, original native Mac execution exit0; independent read-only audit PASS; six native original AdamW arms tested. Both source/ordinary mixed-gradient regimes FAIL coarse-cell competition Pareto; all fail full semantic learning.** Research-only mechanism and report, no trained checkpoint promoted.

## Protocol, source integrity and reproducibility

- Preregistered `S51-ORDER.md` committed **before executable implementation** at `a164c63bf`; Rust research harness pinned **before exactly one original frozen checkpoint native execution** at `13c1587c7`, isolated worktree `ncq/001s51-coarse-pareto-20261203`, based on complete S50 research head `9a6e9a75f`. S46–S50 protected GitHub PR chain is pending; do not merge any draft into an ancestor research branch.
- Original frozen `UORBFY04` checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`, original tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`; both verified natively and by independent auditor. Original S21 TEST **sealed**. No production sparse forward, native BPTT, copy-gate/rotor, hierarchical coarse/fine score, AdamW, original tokenizer or checkpoint changes; no source address or actor-specific rule used in training. No transformer or softmax fallback.
- Full original native library **139/139** tests and research harness **2/2** tests passed *before* the native run. Single original release execution exit **0**, **201 immutable JSONL records**, SHA256 `488d5825eaba015c2699dc3049c1289ced26871e45c9cf380c427b9d073ae4c5`. Independent read-only `s51/analyze.py` PASS, audited summary SHA256 `28ef6eaef55f54cadd1cab41feee71b90663a91bf6508dd2d670e4d677ce35b1`. No post-result tuning, rerun, parameter/actor rule promotion or prospective S21 evaluation.

## Actual original next-token-only gradient comparisons

Original counterbalanced source TRAIN 8 historical exposed S25 article0 prefixes (both queried sides × source fact orders × value swaps), with ordinary correct-next-token BPE target, gives frozen S36 `copy_only` geometric WQ/WK gradient `G_src` normalized by4 toward zero. Four *new*, independent ordinary-text **calibration TRAIN** sentences, disjoint from S44’s four ordinary-text heldout sentences, give frozen S36 `copy_only` WQ/WK gradient `G_ordinary` normalized by4 toward zero. Both source and ordinary gradients have **20,352 genuinely nonzero WQ/WK coordinates**. Gradient directions are frozen from the identical original checkpoint for all arms, and may contain only original next-token supervision, never a gold memory-entry address.

**Six** genuine original native AdamW arms run **128 steps** from identical original checkpoint and fresh native moments: `zero`, `source_only`, `source_plus_ordinary_quarter` (`G_src+trunc(G_ordinary/4)`), `source_plus_ordinary_equal` (`G_src+G_ordinary`), `ordinary_only`, and `source_reverse`. Original full model optimizer hyperparameters `lr_q8=512,wd_shift20,eps16,seed51,sparse_skip=true,learn_pkm_keys=true`; frozen gradient throughout each arm, no inference from heldout selection, no new checkpoint saved.

Original 8 article0 TRAIN native NTP, four ordinary calibration TRAIN native NTP, article1 8 historical exposed correct-token heldout native NTP, novel fixed 16 article2–5 contextual original NTP, and four completely unrelated original ordinary-text **independent heldout** native NTP:

| Fixed native 128-step condition | Source8 TRAIN NTP | Ordinary4 calibration TRAIN | Article1 original NTP heldout | Novel 16 NTP heldout | Independent ordinary4 NTP heldout |
|---|---:|---:|---:|---:|---:|
| Native zero-gradient | **17,614,839** | 6,830,795 | 16,022,400 | 33,172,849 | **5,222,846** |
| **Source-only copy credit** | **8,491,799** | 6,830,637 | 11,988,414 | 21,481,346 | 5,223,641 |
| Source + **¼ ordinary** credit | 8,506,246 | **6,828,249** | **11,897,914** | **21,373,954** | 5,223,981 |
| Source + **full ordinary** credit | 8,871,806 | **6,822,686** | 11,939,120 | 21,396,114 | 5,224,260 |
| **Ordinary-only** copy credit | 17,614,839 | **6,821,899** | 16,019,620 | 33,252,539 | **5,221,146** |
| Source-credit gradient **reversal** | 17,586,906 | 6,830,853 | 16,006,041 | 33,505,212 | **5,219,344** |

**Controlled observation:** ordinary-only copy gradient helps the original independent heldout ordinary text by **−1,700 versus zero**. Source-only copy gradient worsens it by **+795**. Mixing a quarter ordinary gradient into source-derived copy gradient worsens independent heldout by **+1,135** versus zero, and adding the whole ordinary gradient worsens it by **+1,414**. The calibration TRAIN losses improve under both mixed arms, but this does **not** transfer to the independent ordinary heldout. This is a measured **multi-objective / gradient interaction problem**, not evidence that blending cannot ever work at another prespecified scale.

Both mixed gradients nevertheless improve article1 and novel NTP relative to source-only: quarter mix by **−90,500 article1** and **−107,392 novel**, full mix by **−49,294 article1** and **−85,232 novel**. Neither produces a new correct output decision.

## Original sparse-copy source election, target-slot transport and hierarchical coarse readout

At step128 all six original native model states were evaluated on the same **16 original historical exposed** S25 contexts plus the same fixed **16 novel** S49 contexts, **32 per arm = 192 original native observations**. For every original prompt, strict parity was checked for all **64 native mixed coarse scores**, all **64 selected-coarse fine scores**, original `ButterflyV4Model::step` greedy vs original `ButterflyV4Prepared::step_greedy`, original total/coarse/fine loss against `accumulate_sequence_grad` and research native target-loss probe. Actual `copy_votes`, source key lag, positive sparsemax and gold-target copy vote were measured read-only.

| 32 original+novel native prompts at step128 | Zero | Source-only | Source + ¼ ordinary | Source + full ordinary | Ordinary-only | Source reversal |
|---|---:|---:|---:|---:|---:|---:|
| Gold strictly positive source sparsemax | 1 | **19** | **19** | **19** | 2 | 0 |
| Gold positive actual copy-target-slot vote | 1 | **19** | **19** | **19** | 2 | 0 |
| Correct hierarchical **coarse** output cell | 0 | **5** | **5** | **5** | 0 | 0 |
| Correct original greedy next-token | 0 | **5** | **5** | **5** | 0 | 0 |

Every one of the source+ordinary mixtures leaves the number of positive gold-source votes and correct coarse-cell decisions **unchanged from source-only**, despite changes to original next-token losses. No complete reciprocal greedy-answer episode in the independent article1 panel, and each joint arm gives **3/16** correct greedy next-tokens on novel contexts, below the preregistered 4/16 threshold. Source-copy transport is not absent, but mixed original next-token-gradient updates have not made the correct coarse output cell win more often.

**Fixed whole-candidate copy-score controls:** for all 192 observations, identical original hidden states and native `loss_and_grad_64` under `gate_zero`, `slot_weights_zero`, `all_candidate_slots_removed`, and original exact target Q48 mass. All arms passed per-example original native score and loss parity; the latter two source removal controls were **numerically identical**, as in S50, because all slot weights become zero in both interventions. The source gold index is only a read-only evaluation annotation and was never selected for a training update or an ablation.

## Gate decisions and limitations

- Frozen input hashes, prereg, native full original AdamW test grid, disjoint ordinary training/heldout, all **192 original native readout and all-candidate ablations**, exact score/greedy/total original NTP parity: **INTEGRITY PASS**.
- Both mixed arms preserve gold positive sparsemax and target-slot votes **19/32**, but improve correct coarse-cell selections by **0** over source-only, so fixed **coarse-cell Pareto FAIL**.
- Both mixed arms improve article1+novel context NTP relative source-only, so **contextual NTP nondegradation PASS**.
- Both mixed arms worsen original independent ordinary-text NTP versus zero, so **ordinary heldout preservation FAIL**.
- Source8 NTP descent versus zero and gradient reversal **PASS**.
- Both have zero strict reciprocal article1 greedy episodes, only 3/16 novel greedy successes, and no new correct coarse decisions: **FULL SEMANTIC LEARNING FAIL**, no checkpoint, rule or optimizer promoted.

**Independent audit** validates the original 201-receipt stage counts `input_seal1,gradient_seal1,trained_model6,readout192,integrity_gate1`, all frozen source SHA256, source vs ordinary calibration disjointness, fixed six-arm original model training, every native readout score/greedy/loss-parity receipt and registered all-slot ablation, exactly rederiving all signed Pareto gates. It does not independently rederive the native butterfly BPTT or establish general statistical significance. The original new contexts use existing S25 TRAIN-fixture actor/value tokens; they are **not S21 TEST or previously unseen vocabulary**.

## Recommended S52 (not performed)

Investigate **coarse-cell competition as a geometric routing margin problem** rather than simply adding unrelated gradients. Under the original model native copy head, score every admissible coarse output cell and measure how correct-target copy-coarse votes compete with unmodified raw coarse head scores across the same fixed panels and 128-step source-trained states, with original next-token-only gradients and target-agnostic whole-head ablations. Determine whether direct generalizable **coarse readout credit** can be made nonzero in a principled original loss-derived way, and prevent in-context source election bias from producing near-correct output at the wrong cell, while preserving ordinary-text heldout behavior. No gold-source injection, output-time oracle reranking, hardcoded actor semantics or transformer/softmax shortcuts. Keep S21 sealed.
