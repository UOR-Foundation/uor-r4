# AR-006 REPORT | Writer-predecessor carry causally changes original keys, not reciprocal binding

**Disposition: completed bounded original frozen native CPU diagnostic; original native scores and sham/AR-005 controls independently verified PASS; relational source election and heldout second-fact greedy FAIL. No model, optimizer, serving runtime or tokenizer promoted.**

## Negative evidence first

1. **No reciprocal source election or correct second-fact BPE.** Both source-index interventions across zero-carry, same-step reordered-source carry, and unchanged sham produce **0/12 correct reciprocal actor-query pairs** and **0/12 correct second-physical-fact greedy predictions** on the historical exposed 24 strict-gradient-heldout questions. All six arms retain **12/24 correct actor-associated source preferences**, so an altered key does not itself make the native read relational.
2. **The physical first-source bias mostly persists.** Frozen/sham original prefers physical first in **24/24** questions. Replacing carry immediately before the actor0 value writer with zero changes that preference to **22/24**; actor0 reordered-context donor remains **24/24**, and both actor1 carry interventions remain **24/24**. No intervention yields a reciprocal source pair.
3. **Large source-vector movement does not imply useful alignment.** Each of **96/96** non-sham copied-session interventions changes the chosen native writer key and the final native reader query. These are genuine native integer coordinate changes, but source correctness remains fixed at **12/24** in each arm. Read-only key-vector cosine relative to frozen is markedly lower under zero carry than source-order donor carry; neither rescues decision relevance.
4. **The causal cut is a component replacement, not a grammatical context paraphrase.** The copied `carry` is zeroed or replaced by an *unmodified same-article, reverse-fact-order state at the same physical token index*. Frozen original `KV` memory, shift history, lookback history, all source tokens and physical writer steps are held fixed at the cut; subsequent original native computation runs forward. The alternate donor's previous language is different and its state may correspond to a different fact at that time. This test isolates sensitivity to the carry pathway, **not** the unique contribution of lexical predecessor identity, semantic invariance, or absolute position as the cause of normal source-order failures.
5. **No trained improvement or blind qualification.** This is a predeclared 24-row historical development diagnostic with no new training, seed replication, GPU qualification, ordinary-language transfer, or S.21 TEST access. The negative closes these two specific writer-carry interventions, not the general geometric or prediction-learning mechanism.

## Original native inputs and controls

- Isolated branch `ncq/ar006-writer-predecessor-20261204`, based on AR-005 `aafad0cdf` PR #4465, stacked after AR-004 #4463, AR-003 #4462, AR-002 #4460, and S.59 #4459.
- Frozen original UORBFY04 checkpoint SHA256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`; matching original ByteBPE tokenizer SHA256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Both verified before native run and re-verified on Wick. Frozen model losslessly decodes and re-encodes bit-identically.
- Historical previously exposed S.59 strict-gradient-heldout articles 1, 4, 5; each two value assignments × both original physical fact orders × both queried actors. **24 native prompts, 12 reciprocal question pairs.** These identities were studied earlier and are **not fresh blind evidence**. All ground-truth actor/target information is used only by the diagnostic harness for locating source-value provenance and grading, never by original KV scoring, learned weights or active serving.
- For each source value (actor index 0 or 1) the harness locates its real `entry_step` and intervenes immediately *before* original input token at index `source_value_step-1`: exactly the token whose native W_K projection subsequently becomes the source key attached to the value BPE. Modes: sham unchanged carry; all-zero previous carry; donor carry from the opposite physical source order at the **same absolute token index** for the same actor/value associations and original question. The only changed session component is `carry`; `kv_mem`, `shift_hist`, `lookback`, token stream and physical source positions stay unchanged at the cut.
- The original native `ButterflyV4Model::step` processes all later tokens after intervention. At the final token, the **existing research-only** `research_gate_counterfactual(..., layer0, sham)` returns the actual original head0 query64, original integer source scores, positive sparse support and genuine hierarchical coarse/fine greedy token. No gate is changed in AR-006. This method returns results from two separate cloned native reference executions and checks their state/hidden parity. No direct source-key substitution or posthoc reranking occurs.
- All frozen original baseline tokens independently run both reference `model.step` and optimized `prepared.step_greedy`; every greedy, hidden coarse/fine, carry and memory matches exactly. The writer key is checked against the actual previous-step W_K output. Every sham response is byte-identical in original physical source keys, final query, native scores and greedy to its frozen baseline. For same-passage paired actor questions, all physical source keys match under the exact same intervention conditions.

## Actual original native decisions

| Cut at source writer | Native mode | Writer source key changed | Final query changed | First physical source wins /24 | Correct source wins /24 | Reciprocal /12 | Correct second-source greedy /12 |
|---|---|---:|---:|---:|---:|---:|---:|
| Actor 0 | Sham | 0 | 0 | 24 | 12 | 0 | 0 |
| Actor 0 | Zero previous carry | 24 | 24 | **22** | 12 | 0 | 0 |
| Actor 0 | Reordered-context same-step carry | 24 | 24 | 24 | 12 | 0 | 0 |
| Actor 1 | Sham | 0 | 0 | 24 | 12 | 0 | 0 |
| Actor 1 | Zero previous carry | 24 | 24 | 24 | 12 | 0 | 0 |
| Actor 1 | Reordered-context same-step carry | 24 | 24 | 24 | 12 | 0 | 0 |

All six arms produce 0/12 correct first-fact greedy predictions as well. None produces positive sparse support on the correct second physical source in these 12 second-fact queries.

### Source-key geometric effect

Read-only Euclidean and cosine diagnostics from the actual 64D integer key before/after the copied-session intervention. The following are **medians over 24 original questions per arm**, not continuous-vector operators used to generate text:

| Writer source index | Mode | Median key cosine | Median key L2 | Median change of intervened source's native score |
|---|---|---:|---:|---:|
| 0 | Zero carry | 0.492192 | 249,869 | +5,191.5 |
| 0 | Reordered same-index donor | 0.855475 | 137,262 | −2,678 |
| 1 | Zero carry | 0.505068 | 254,387 | −884.5 |
| 1 | Reordered same-index donor | 0.869528 | 132,824 | +2,510.5 |

There are both positive and negative score changes within each intervention; the median is not an assurance of correct actor/source discrimination. Replaced carry is a controlled intervention that changes original W_K through the native recurrent forward path, and its downstream W_Q query can change too. Causal influence on source-key coordinates therefore **exists independently of changing the physical source position or the source tokens**. This does not yet tell us whether the learned query can identify an actor from that source.

## Independent verification and limitations

- One original Mac native CPU run exits 0 with **175 JSONL records**, consisting of one input seal, 24 frozen baseline rows, 144 source-side × mode interventions and six aggregate rows. Original evidence `ar006/evidence/native-once.jsonl` SHA256 `84d67a6e3655b77412113d72e20aff341502ff0a2ec45f3429ad7204b9f7f0ac`.
- Separate independent Rust audit compiled offline against the original saved data, without checkpoint or tokenizer. It verifies **288 exact native integer KV source scores**, **48 original sham equalities**, **24 frozen AR-005 baseline comparisons**, **72 same-passage paired question key equalities**, **48 aggregate counter cells**, and recomputes each native key displacement/cosine. Audit verdict **PASS**.
- Two pure Rust harness unit tests and original native source-only build PASS. Re-using shared S.59 cargo target avoids a new large build cache. The original model and tokenizer are not committed; local copies are transient and original Wick hashes remain authoritative.
- All original native train/serve operators, source selection, copy gate, hierarchical output and optimizer remain unchanged. No trained checkpoint promoted. No S.21 TEST opened. **No assertion of GPU milestone qualification** from CPU results.
- Research source address selection only identifies the **intervention boundary** for measurements; this privileged diagnostic index is never passed to model training or serving. That is an important difference from an actor-specific router.

## Decision and next bounded research unit

The experiment establishes that recurrent carry materially affects the actual source-writing geometry even when token, physical position, earlier memory and preceding state components stay fixed. But neither zeroing carry nor transferring a different native same-step carry establishes relational source selection or correct second-value generation. **The unresolved problem is not simply getting a different key**. It is training and preserving the shared writer–reader relation in a context-stable frame, then ensuring the selected source affects the lexical output.

**AR-007 proposal:** At matched same-actor facts and identical value-writing physical steps, examine the *directional derivative of the real source margin with respect to independently formed query and writer states* using original integer finite differences and prediction-derived native credit. Distinguish whether native next-token error can reinforce a context-invariant relation without gold-address gradients. Any model modification would need separate causal qualification with fresh identities, ordinary4/16 retention and genuine reciprocal generated answers; another angle-only or direct source-index readout is not sufficient.

This concludes **AR-006 diagnostic only**; publication and review remain subject to the protected stacked PR workflow.
