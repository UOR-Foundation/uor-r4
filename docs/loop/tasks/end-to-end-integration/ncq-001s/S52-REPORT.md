# NCQ-001S.52 | Exact coarse routing margin: pure-copy winner can lose to raw hierarchical readout

**Scientific disposition: completed genuine original native Mac study; independent audit PASS. Measured raw-vs-copy routing competition gate PASS, all fixed-factor score parity PASS; semantic-learning qualification FAIL.** The evaluated balanced copy-credit model has **20/32** historically correct source-gold tokens with positive original sparsemax mass and actual target-slot copy votes. Of those, **9/32** are cases where the target coarse output cell is the pure-copy winner but loses the original raw+copy mixed coarse-cell competition. Another **6/32** carry the correct source but pure-copy voting itself favors a different cell. **5/32** choose the correct output coarse cell and generate the correct greedy next token, and **12/32** have no positive correct source transport. All categories are observational using true correct next-token labels at evaluation only.

## Preregistration and frozen provenance

- Protocol `S52-ORDER.md` committed first, **before implementation**, as `cac6ee8ad`. Original research-only native harness committed **before exactly one original model run** as `f50be0697`. Isolated worktree `ncq/001s52-coarse-margin-20261203` based on S51 research head `ee51edb6a`; ancestors S46–S51 remain in protected PR chain. Full model and tokenizer input integrity established with original frozen UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. **Reserved original S21 TEST remains sealed.**
- No production butterfly, copy gate/sparsemax, tokenizer, native optimizer, model-serving coarse/fine layer or original next-token loss modified. No gold memory-entry address training, source oracle, actor grammar, semantic rule, transformer/softmax or inference-time target-selected correction. No model weights written or promoted.
- Native core library **139/139 tests PASS**, S52 harness **2/2 tests PASS**, prior to one frozen-checkpoint native release execution on authorized Mac, **exit0**, 114.15 seconds, **198 immutable JSONL** original evidence records; SHA256 `6a5f08649904ae13b9caaf3c60dd88120a282826af3eb6b6c3c666bbc642c502`. Independent read-only auditor passed, audited summary SHA256 `30ff060e8a47944f5415f39d5a1ffd11b286dd66ea6f2f99f752aa1efe6c498b`. No after-result original model rerun, gradient-tuning or candidate selection.

## Actual native three-arm original model controls

Exactly **128 full native integer AdamW steps** from the identical frozen original checkpoint and fresh optimizer states per arm, native settings `lr_q8=512,wd_shift20,eps16,seed52,sparse_skip=true,learn_pkm_keys=true`: `zero` (zero gradient), `balanced_copy` (frozen generic S36 `copy_only` WQ/WK gradient /4 from eight counterbalanced article0 ordinary correct next-token target BPEs), and `balanced_reverse` (exact frozen WQ/WK sign reversal). Every update uses the original optimizer; all non-WQ/WK gradient slots remain zero. Original source entry addresses appear only in read-only score evaluation.

| Original model step128 native NTP | Zero | Balanced copy credit | Balanced gradient reversal |
|---|---:|---:|---:|
| 8 counterbalanced article0 TRAIN examples | 17,649,892 | **8,467,867** | 17,621,317 |
| Original 8 article1 heldout examples | 16,072,370 | **11,854,142** | 16,059,039 |
| Fixed 16 novel-context heldout examples | 33,316,949 | **21,371,760** | 33,547,488 |
| Four unrelated original ordinary-text heldout sentences | **5,224,327** | 5,225,947 | 5,220,740 |

TRAIN, article1, and novel-domain true original NTP improve markedly under source-copy credit. Ordinary unrelated-text NTP **worsens by +1,620 versus zero**, while reversed gradient improves it. This is a preregistered **generalization gate FAIL**, independent of diagnostic routing margins.

## Exact original model 64-cell margin and source transport

The same **16 original S25 exposed** contexts and the same **16 S49 novel-context** counterbalanced contexts were evaluated for each arm. For each **96 original native model/prompt evaluations**, record and rederive: original causal KV writer previous-key provenance; genuine source full-rank/top8/positive sparsemax; original actual native `copy_votes` per-head gates, candidate token slots/weights and pure-copy coarse votes; all **64 original raw hierarchical coarse scores**, all 64 exact mixed coarse scores, all 64 chosen-cell fine scores; original `ButterflyV4Model::step` versus fast prepared greedy; original total/coarse/fine NTP parity against `accumulate_sequence_grad` and native research target-loss probe. Original factor `1/1` reproduces every native coarse score, admissibility-aware coarse argmax, and full coarse original loss exactly. The independent read-only auditor rederives all 64 original mixed values with the exact Q15 integer mixture formula and verifies target-minus-best-*admissible*-rival margins for raw, pure-copy and mixed scores. Evaluation target coarse cell comes from the correct original next-token BPE **only for scoring the diagnostic**, not chosen as an intervention or learned address.

| Real original 32-prompt observations | Zero | Balanced copy credit | Reversal |
|---|---:|---:|---:|
| Gold source first-head strictly positive sparsemax and target copy-slot vote | 1 | **20** | 0 |
| Historical gold source full first-head rank1 | 0 | **14** | 0 |
| Correct coarse cell selected by original mixed scores | 0 | **5** | 0 |
| Correct original greedy next-token BPE | 0 | **5** | 0 |

### Balanced-copy failure taxonomy, exhaustive and mutually exclusive

| Original evaluation category | Count | Interpretation |
|---|---:|---|
| No gold-positive source transport | **12/32** | Copy source has no positive native gold target-slot vote; source selection/advance remains deficient |
| Gold target vote present; pure-copy target coarse not top1 | **6/32** | Other source-copy votes outweigh the correct target in the source-copy pathway |
| **Pure-copy target coarse top1, but original mixed coarse loses** | **9/32** | Raw coarse-head contribution, gate weighting and competing mixed cells defeat correct copy routing |
| Correct coarse, wrong fine | **0/32** | No such case appeared in this fixed experiment |
| Correct original full greedy token | **5/32** | Observed correct final answers |

Thus the original experiment documents **three distinct present bottlenecks**, not one: source support (12), competition inside copy voting (6) and raw-versus-copy coarse routing (9). On the 20 gold-positive cases, 15 remain wrong, and **9 are specifically identifiable raw/mixed competition cases**. This is a stronger diagnosis than the general claim that 'the output head is broken'; it does **not** establish a unique globally causal defect or demonstrate learned position-independent semantic binding.

## All-candidate whole-copy factors, evaluation-only

Each of 3 native model arms ×32 fixed prompts was evaluated with the **same original hidden states** and four *predeclared* uniform copy-vote slot-weight factors `0, 1/2, 1, 2`. The factors scale **every** selected copy candidate in **every head**, with original gates/raw coarse-head scores preserved. For each factor, exact `kv_copy_coarse`, native `kv_mix`/multihead mixture, 64 coarse scores, original `loss_and_grad_64` true next-token **coarse-only** loss, target-vs-best-admissible-rival margin and selected coarse cell were computed. They do not retarget a gold source or modify the native model or its serving predictions. In particular, **these counterfactuals are coarse-score diagnostics, not full next-token loss or an end-to-end answer evaluation**: fine-cell decoding and state evolution were not recomputed at scaled copy-vote settings.

| Balanced-copy uniform factor | Correct target coarse cell wins /32 | Aggregate original native **coarse loss delta** from factor1 | Per-prompt delta better/worse |
|---|---:|---:|---|
| `0` | **0** | +12,844,020 | 12 better, 20 worse |
| `1/2` | **0** | +5,457,176 | 12 better, 20 worse |
| `1` (real native original) | **5** | 0 | baseline |
| `2` | **14** | **−5,125,108** | 20 better, 12 worse |

Positive loss delta means the counterfactual worsens the original coarse NTP objective. Factor2 appears to improve this finite, evaluated **coarse routing** metric, but it also worsens coarse NTP on 12/32 cases, strengthens distractor copy votes, and has **never passed independent ordinary-text, reciprocal-answer or serving-model tests**. It is **not a recommended production gate, a trained geometric operator, or an independently validated generalization improvement**.

Negative controls: zero-gradient original model target coarse wins **0/32 at all factors**, as does reversed-gradient original model. Independent auditor validated every 64-cell original array, all four factor array lengths, exact original 1× and 0× integer mixing, index-tie and admissible rival rules, all reported margins, fixed input SHA256 and all aggregate qualification counts. The independent auditor does not independently rebuild all per-slot integer scaling for 1/2× and 2× from source-token identities, but validates their 64-cell shapes, margins, selected outcomes and original 1× parity; this is an explicit limitation, not a falsely claimed complete reimplementation.

## Preregistered gates and scientific next step

- Original input integrity, original native core/harness preflight, single frozen model run, **96 full source/readout records +96 detailed coarse-margin records**, original 64-cell parity, unchanged frozen production model, S21 sealed: **PASS**.
- Complete wrong-coarse source-positive classification and at least one demonstrated case of **copy target top1 but original mixed target losing**: **PASS** (**9 cases**).
- Whole-copy factors `0,1/2,1,2` fixed before the run, original factor1 exact parity and factor0 read-only validation: **PASS** as **counterfactual coarse-score analysis only**.
- Original correct next-token TRAIN loss descent and article1+novel original NTP improvement versus zero and reversal: **PASS**.
- Independent unrelated ordinary-text NTP preservation versus zero: **FAIL**.
- Two complete article1 reciprocal correct greedy-answer episodes and at least 4/16 correct novel greedy answers: **FAIL**.
- **FULL GEOMETRIC LANGUAGE LEARNING QUALIFICATION FAIL.** Nothing promoted.

**Recommended S53, not performed:** study a **trainable, general coarse-cell copy-vote versus raw-head competition mechanism**, not an oracle source address or arbitrary fixed 2× serving multiplier. Use original integer constrained Q15 gates and original BPE target only to derive scalar/coarse credit from frozen source and unrelated ordinary-text calibration, then preregister positive and reversal native updates with **exact full coarse+fine/greedy output** on heldout source-order/novel/ordinary panels. Distinguish generalizable pure-copy competition, raw hierarchy credit, and ordinary-text gradient interference. To count as progress, report improved strict reciprocal article1/novel greedy answers **and** no unrelated ordinary-text degradation, not just amplified training votes.
