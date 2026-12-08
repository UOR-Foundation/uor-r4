# AR-004 REPORT | Native causal gate cut changes source bias but does not establish relational binding

**Disposition: native developmental intervention COMPLETE; sham/reference/fast and independent evidence checks PASS; reciprocal source binding and second-fact greedy FAIL. No checkpoint or production runtime promoted.**

## Negative findings first

1. **No reciprocal relational source selection:** Across all six native recurrent layers, an exact sham, a zero-write gate and a half-write gate at the final input token each yield **0/12** fully correct source-election pairs. The actual next-token greedy decoder yields **0/12** correct answers for second-physical-fact questions in **all 18 original intervention arms**.
2. **Zeroing the layer-0 gate is insufficient:** It reduces first-physical-source preference **24/24 → 15/24**, but correct identity-associated source choices **12/24 → 11/24**. Merely moving source scores away from positional bias is not relational reasoning.
3. **Half-write layer 0 improves some first-fact outputs, not binding:** First-physical-source preference **20/24**, correct source choices **12/24**, **4/12** correct *first*-physical-fact greedy BPE predictions versus baseline **0/12**, and **0/12** correct second-fact greedy. It does not improve reciprocal answer pairs.
4. **Later layer gate cuts are ineffective at the source decision in this panel:** At L1–L5, both half-write and zero-write interventions change the final 64-coordinate query on **24/24** inputs, yet the first physical source still wins **24/24** and no native greedy answer becomes correct on the 24 prompts. Nonzero geometric change does not imply effective source election.
5. The result is a **single-token, single-layer, nonlearned intervention** on 24 historically exposed development prompts; it does **not** test writer-side gate interventions, multi-token carry history, trainable transport, new identities or fresh blinded language generalization. It does not prove gates are irrelevant or conclusively favor a different architecture.

## Original fixed setup

- Branch `ncq/ar004-gate-causal-20261203` stacked on AR-003 commit `bcc720a48`, draft PR #4462, AR-002 #4460, S.59 #4459. Canonical `main` untouched.
- Frozen UORBFY04 model SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`; verified against Wick originals and before Rust execution.
- Original historical S.59 strict gradient-heldout panel: articles 1,4,5, crossed values, both original source orders and both actor questions = 24 native prompts / 12 matched reciprocal actor-query episodes. These fixtures have been previously exposed to the research program. **Sealed S.21 TEST not accessed**.
- Frozen source keys are written during the **unmodified** source prefix and located by real KV memory entry provenance; the only intervention occurs on the **final query prediction token**, at one of six named layers, applying an integer multiplier to every Q15 write gate in that layer: `mode 0: g` (sham), `mode 1: 0` (retain rotated previous carry), `mode 2: g >> 1`. Each arm begins from an identical cloned preceding session; no gold identity, target key, address rule, actor classifier or source ground truth enters the operator.
- The existing **native** Butterfly V4 recurrent forward, exact geometry, KV integer score, top-eight/sparsemax, copy gate and coarse/fine lexical decoder are rerun from the modified gate boundary. This is neither a read-only angular counterfactual nor a human-derived guess at a final answer.
- The optional `gate_cut` is enabled only under `butterfly-research`. Without this feature, the gate remains the original expression, and native crate `cargo check --no-default-features` passes. The public `model.step` invokes the original behavior using `None`, and the optimized prepared model is unchanged.

## Actual original native output

| Target layer | Write gate | First-source wins /24 | Correct source /24 | Full reciprocal /12 | Correct first-fact greedy /12 | Correct second-fact greedy /12 | Correct second-fact sparse support /12 |
|---|---|---:|---:|---:|---:|---:|---:|
| All six | Sham | 24 | 12 | 0 | 0 | 0 | 0 |
| 0 | Zero | **15** | **11** | 0 | 0 | 0 | 2 |
| 0 | Half | **20** | 12 | 0 | **4** | 0 | 4 |
| 1–5 | Zero (each) | 24 | 12 | 0 | 0 | 0 | 0 |
| 1–5 | Half (each) | 24 | 12 | 0 | 0 | 0 | 0 |

All 12 baseline paired questions still have the frozen original physical first-key bias. In all 12 same-passage actor-pairs, source keys are byte-for-byte identical between the two questions, and were verified to originate at the actual previous-token writer state.

All **144 sham intervention queries** (24 prompts × six layers) are bit-identical to original fast/reference queries, 24 actual source scores per direction, their sparse supports, greedy tokens, coarse/fine hidden states and all recurrent carries. This explicitly validates that merely routing execution through the intervention method does not change the native result.

All **288 non-sham interventions** alter the final WQ query, and the original gate change affects the nominated layer carry; however, changes at layers L1–L5 are insufficient to reverse physical first-key preference. The layer-0 source-rank flip is evidence of a causal effect on readout; it does not establish correct identity binding.

## Evidence and checks

- One original native Apple silicon CPU execution, exit 0, **475 JSONL records**: one input seal, 24 baseline rows, 432 per-layer/mode interventions, 18 summary records. Original evidence `ar004/evidence/native-once.jsonl` SHA-256 `7d5bed5cf3764aaf59ce576aac85215c6a8fa3ee2a7232ea3b154b082bcd277e`; 347,530 bytes.
- Entire original frozen prompt, every token: independent `model.step` versus prepared `step_greedy` checked exact integer greedy token, coarse/fine hidden states, recurrent carry and KV memory. This holds across all 24 prompts.
- The research intervention internally executes its native modified forward twice on separate cloned starting sessions and requires exactly equal subsequent carry, shift history, KV memory and both hidden readouts.
- Independent separate Rust `audit` compiled offline and consumes **only** AR-004 evidence and previously committed AR-003 original JSONL (no model file, labels or gradient). It reconstructed **912 exact native integer source scores** (48 baseline + 864 interventions), **144 full sham comparisons**, confirmed all **24** original baseline cases equal AR-003 frozen results, all **12** paired same-passage writer-key identities, and independently recomputed **126** aggregate summary cells. Result **PASS**.
- Two small Rust harness tests PASS; the native crate without default research features compiles successfully. This is CPU developmental inference, **not** GPU milestone qualification or a two-seed fresh transfer result.
- The original model/tokenizer, native serving code (absent the feature-guarded diagnostic hook), optimizer and S.21 TEST stayed unchanged. No checkpoint was saved or promoted. The cloned-session intervention makes no change to the original caller's model or history.

## Architectural interpretation

AR-002/AR-003 established an association between gated-mixture Euclidean contrast reduction and weak final query-key discrimination. AR-004 establishes that the gate boundary **can change native source election and lexical output**. Yet changing the gate on the terminal query token is **not sufficient to learn correct identity-dependent source choice**. Indeed, fully retaining the rotated previous carry at L0 can decrease the number of correct source choices while reducing the first-position bias. The learned writer and reader geometry may be mismatched, or the relevant distinction may need to be carried or reinforced over earlier tokens. Copy and lexical readout remain independently relevant.

**Recommended AR-005:** preregister controlled native **writer–reader compatibility/credit reachability** on the same frozen model: measure how alternative task-preserving source context and writer history affect WQ/WK alignment, and whether native prediction-derived credit can produce a causal reciprocal source-margin change without inserting gold addresses. Require genuine new heldout second-fact greedy and an ordinary-language nondegradation bar before promoting any trainable change. A broader gate ablation across earlier source/writer timesteps is a secondary causal probe, not a replacement for observing actual learned relation selection.
