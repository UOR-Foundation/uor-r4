# AR-005 REPORT | Original writer–reader compatibility and a single native prediction-credit update

**Disposition: completed original frozen/native CPU developmental experiment. Same-passage source key provenance and independent score audit PASS; genuine one-step WQ/WK credit moves 18,826 native coordinates but strict second-fact and reciprocal retrieval FAIL, and ordinary4 loss worsens. No model checkpoint promoted.**

## Negative findings first

1. **No strict reciprocal source binding after prediction-derived credit.** Both frozen original and one native `CopyOnly` next-BPE WQ/WK AdamW step prefer the first physical source in **24/24** strict gradient-heldout questions; **0/12** correct reciprocal pairs, **0/12** genuinely correct second-fact greedy BPE and **0/12** first-fact greedy BPE. The one step does **not** improve the primary binding metric.
2. **One source order is not an invariant geometric writer frame.** Reversing only the order of the same two actor/value facts while preserving the correct target changes **both actual writer keys** in every matched order-change comparison: frozen **56/56**, one-step **56/56**, all original panels combined **112/112**. This does not isolate physical absolute position from preceding sentence context, nor demonstrate a failed causal semantic observer by itself. It proves that actual writer-key vectors are causally history-sensitive in this intervention.
3. **Question identity contrast is usually too weak in the actual reader frame.** In the original heldout set, actor question contrast is correctly aligned with key difference in **9/12**, but the read-only median `|D/B|` is just **0.0328824**. After one native WQ/WK step it remains aligned **9/12** with median **0.0327230**, and no reciprocal vote emerges. All **12/12** pairs have a shared source-preference term too large to overcome for correct reciprocal source selection. These numbers are from actual Q64/K64 native states, with offline signed-128-bit decomposition only; no angular comparator is used in serving or training.
4. **Ordinary-language control fails preservation:** Four independent original S59 ordinary heldout next-token observations worsen summed native loss from **5,223,954** to **5,223,965** (+11) after the step. This is a small observed difference, not a statistical claim; the pre-set nondegradation bar is nevertheless FAIL.
5. **No newly blind identities or GPU qualification.** The historical S25 actors have appeared elsewhere in the research programme. Only one original seed, one update, known original panel, Mac CPU development. This experiment cannot close geometric relation learning as a mechanism or support model promotion.

## Actual native frozen model and matching panel

- Branch `ncq/ar005-reader-writer-compat-20261204` based on completed AR-004 `bb860e46d`, stacked behind #4463, #4462, #4460 and S59 #4459.
- Original `UORBFY04` model SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; original tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. SHA verified on Mac and Wick; original model lossless codec round-trip confirmed. No checkpoint written.
- TRAIN original 24 questions: articles0,2,3, crossed values, physical source order and both queried actors; strict excluded-from-this-gradient heldout24 articles1,4,5; extra heldout8 article6. Every output is original next-BPE generation under the actual vocabulary permutation and original `ButterflyV4Prepared::step_greedy`, compared **on every input token** against the original reference `ButterflyV4Model::step` including greedy, coarse/fine hidden, all layer carries and original KV memory.
- Source entries found by true native `entry_step` provenance, and keys checked against original preceding-state `c_out`. The paired actor questions have exactly the same physical keys and writer steps; source order reversals are matched by same actor and same assigned value, never by artificial source labels in model computation. Gold is used only in offline grading and genuine correct-next-token training mask.

## Finite results

| Original native model | Panel | First physical source wins | Correct actor source wins | Reciprocal pairs | Correct second-fact greedy | Aligned actor/key pairs | Median read-only \|D/B\| |
|---|---|---:|---:|---:|---:|---:|---:|
| Frozen | TRAIN24 | 23/24 | 11/24 | 0/12 | 0/12 | 9/12 | 0.1250682 |
| Frozen | STRICT24 | **24/24** | 12/24 | **0/12** | **0/12** | 9/12 | **0.0328824** |
| Frozen | Extra8 | 8/8 | 4/8 | 0/4 | 0/4 | 2/4 | 0.0967734 |
| One native WQ/WK step | TRAIN24 | 23/24 | 11/24 | 0/12 | 0/12 | 9/12 | 0.1245835 |
| One native WQ/WK step | STRICT24 | **24/24** | 12/24 | **0/12** | **0/12** | 9/12 | **0.0327230** |
| One native WQ/WK step | Extra8 | 8/8 | 4/8 | 0/4 | 0/4 | 2/4 | 0.0962908 |

For fixed physical keys `K0, K1`, the two actual reader queries `q0, q1` yield
`2B = (q0 + q1)·(K0 − K1)`, `2D = (q0 − q1)·(K0 − K1)`.
Pure raw-key reciprocal discrimination requires `D > |B|`; the actual integer `kv_score` / top-eight / sparsemax and greedy are assessed separately. Neither equal-norm nor gold-address counterfactuals are original native outputs.

### Prediction-only learning reachability

- TRAIN24 original masked next-BPE `CopyOnly` and `Combined` gradient calculations: both initial total original next-token losses **49,505,138** and both carry nonzero geometric WQ and WK credit on **10,176 of 11,264** coordinates *each*. `CopyOnly` WQ absolute gradient sum **240,360,761,488** and WK **5,342,053,350,397**. `Combined` WQ **240,335,232,395**, WK **5,342,115,767,541**. All gradients originate from original next-token prediction only.
- Exactly one original native `apply_research_source_wq_wk_step` with lr_q8=512, wd_shift=20, eps16, seed5 updates **18,826 WQ/WK parameter coordinates** (native integer); the model's entire other serialized parameter state remains byte-identical apart from the optimizer step counter. Frozen source model SHA remains unchanged; no modified checkpoint is saved.
- The update therefore demonstrates *learning reachability* at the parameters, but no corresponding task-level success. It is not evidence that the model cannot learn with more steps, varied training, a different permitted credit path, or an altered relation-preserving representation.

### Independent native audit and seals

- First native Apple silicon CPU execution exit0, **240 JSONL records** and **294,121 bytes**; SHA256 `44c64d4463b6583c18c19044330ece95cc94e32056b5d2a73234e9bdebf1f49d`. This run includes **112** original reference/fast native readouts (56 frozen +56 one-step), **56** actor-query pair receipts, **56** matched source-order receipts, 6 panel summaries, 6 order summaries, one seal, original credit, native update, ordinary control (receipts exactly as recorded).
- Independent Rust-only auditor (no model, no tokenizer, no optimizer execution) independently rechecks **224 actual original integer source scores**, **56** same-passage physical writer-key equalities, **112** order-change writer-key changes, all paired B/D signed integer products and medians, all six panel counters, nonzero gradient, WQWK-only update isolation, and ordinary4 preservation failure. `evidence/independent-audit.json` **PASS**.
- Standalone harness two pure-math/uniqueness tests PASS. Original source library, ordinary serving and optimizer remain unchanged in AR-005. The S21 TEST seal is untouched. No data-dependent actor rule, target source-address gradient, dense matmul or softmax introduced.

## What this changes

The existing geometric model has substantial native prediction-derived WQ/WK gradient and observable actor-vs-actor signal. However, actual source keys drift under task-preserving source order reversal, the common positional/history term overwhelms the decision-relevant query contrast, and a bounded update cannot produce reciprocal retrieval. This is consistent with **writer–reader frame incompatibility or context-dependent nuisance directions**, but cannot isolate either as the unique cause. Current evidence argues against another single-step attention-projection adjustment as a high-leverage next action.

**Recommended AR-006 (not performed):** isolate actual *writer-key frame transport* via source-neutral predecessor-context substitutions that preserve actor/value associations and the writer token itself. Compare WQ/WK key displacement and source margin with known-source position controlled, and then test a prediction-derived, actor-agnostic relation-preserving objective only if native parity and unpaired ordinary controls can be maintained. Do not apply an oracle actor/key alignment rule at serving, or promote a learned change until fresh transfer, reciprocal native answer generation and ordinary-language preservation are demonstrated.
