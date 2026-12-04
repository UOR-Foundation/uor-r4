# AR-002 REPORT | Native distinction transport across frozen recurrent and reader boundaries

**Disposition: DIAGNOSTIC COMPLETE, semantic binding FAIL, attribution INCONCLUSIVE.** This experiment measures a source-order counterfactual on a real frozen Butterfly V4 checkpoint. It is not new blind transfer evidence and not a trained transport improvement. No serving, optimizer, tokenizer, model weights, or final S.21 TEST was changed or opened.

## Negative results first

1. **Actual native reader election still fails:** physical first source wins **24/24** actor queries; the pair of actor questions selects the two correct corresponding sources in **0/12** episodes. Genuine greedy next BPE is **0/12** for first-presented facts and **0/12** for second-presented facts. The zero-update frozen model has no demonstrated correct heldout answer in this panel.
2. **Question-dependent discrimination is much smaller than shared physical preference:** the independently reconstructed median `|D/B|` is **0.032882406253825824** across twelve fixed-passage reciprocal actor-query pairs; see formal definitions below. The identity contrast is in the correct source-key direction **9/12**, and wrong or nonpositive **3/12**.
3. **A geometric distinction is not preserved at constant *relative* salience through six recurrent layers:** on actor query-end carry, between-actor/within-actor-order-variation mean RMS ratio falls **22.4692 (layer 0) → 2.2378 (layer 5)**. On final query-token carry the ratio falls **12.3208 → 1.3224**. This result does **not** demonstrate disappearance of identity information, only reduced separation relative to this context intervention.
4. **The experiment does not isolate the quaternion gate, rotation or PKM.** The exposed session carries are measured only after each complete recurrent layer. Per-layer ratios may also be confounded by actor BPE length, source actor position and different preceding passage states; causal attribution to any single operator is **NOT ESTABLISHED**.

## Exact original inputs and scope

- Branch base is NCQ-001S.59 committed head `26ca7d118`, dependent draft PR #4459, using the unchanged original native `UORBFY04` model and its trained-as-served integer operators.
- Frozen checkpoint SHA-256: `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. Byte-for-byte artifact round-trip asserted.
- Original BPE tokenizer SHA-256: `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.
- Developmental historical strict-gradient-heldout actors from S.59 articles **1, 4, 5**, each with two associations (swap), both physical fact orders (reverse), and both actor questions: **24 native prompts, 12 same-passage reciprocal actor-query pairs**. These actor identities have been exposed to earlier research and are **not** pristine blind validation.
- Source-order reversal preserves both actual actor/value associations but changes historical context and physical writer steps. The actor label itself is varied only in the question for the two queries under each identical preceding passage.
- **No gradients, new weights, learned parameters, gold source addresses or actor-specific serving rules** were introduced. Diagnostics use floating-point RMS and cosine *offline only*; original integer KV scores, top-eight, sparsemax and greedy decisions are unmodified.

## Native measurement boundaries

A single unmodified `ButterflyV4Prepared::step_greedy` replay captures all six layers' actual integer `session.carry` immediately after the requested actor's source mention, immediately before its value token, immediately after the query actor's final BPE, and at the final prediction position. It also captures the actual preceding-token `W_K` vector responsible for the physical value key, actor-final `W_Q`, final normalized reader input, final `W_Q`, actual physical keys/scores/support and coarse/fine hidden states.

Each token in one entire frozen prompt was independently replayed with `ButterflyV4Model::step` at identical model/session start and checked for bit-identical greedy token, coarse/fine hidden vectors, all layer carries and KV memory. Every writer-key provenance equality and same-passage fixed key equality is asserted.

## Measurement definitions

Let `z_l(a, c)` denote an observed native vector for queried actor a and physical source order c, keeping value assignment fixed. For each stage and each layer, record 12 **between-actor** RMS distances `d(z_l(a,c), z_l(b,c))` and 12 **within-actor** order-counterfactual RMS distances `d(z_l(a,c), z_l(a,c'))`. The reported ratio is **mean(between) / mean(within)**, not the mean of twelve individual ratios. At writer-boundary comparisons, the actors occupy different physical positions; this is a historical-state contrast, not a pure identity-isolation intervention.

For matched final queries `q0, q1` and their two actual actor-associated physical keys `k0, k1` (held fixed within the paired passage):

- `B = ((q0 + q1) · (k0 − k1))/2` captures common key preference.
- `D = ((q0 − q1) · (k0 − k1))/2` captures question-driven discrimination.
- A correct reciprocally oriented raw-key election needs `D > |B|`; the real integer score/tie path is evaluated separately.
- `median(|D/B|)` is computed only when `B != 0`, with a defined infinity sentinel if it is zero. All 12 yielded a finite result. A small positive `D` cannot overcome `B`.

### Original six-layer recurrent carry, measured mean RMS ratios

| Boundary | L0 | L1 | L2 | L3 | L4 | L5 |
|---|---:|---:|---:|---:|---:|---:|
| Writer actor-last-BPE carry | 3.5772 | 2.1899 | 1.8572 | 1.3625 | 1.2238 | 1.1312 |
| Pre-value writer carry | 3.6597 | 2.2066 | 1.7506 | 1.3129 | 1.1884 | 1.1118 |
| Query actor-last-BPE carry | 22.4692 | 7.0242 | 4.6790 | 3.5379 | 2.5451 | 2.2378 |
| Final prediction-token carry | 12.3208 | 5.4999 | 3.4654 | 2.0012 | 1.5652 | 1.3224 |

### Downstream original state ratios

| Observation | Mean between / mean within |
|---|---:|
| Actor query-final `W_Q` | 5.1964 |
| Final `W_Q` | 1.8343 |
| Final normalized KV input | 1.6966 |
| Coarse hidden readout | 1.6770 |
| Fine hidden readout | 1.6618 |

These are different computational observations, not direct linear projections of a common fixed-size state; the downstream ratio cannot be interpreted as a mathematically continuous contraction of the first layer's particular vector.

## Native execution and independent verification

- Original Mac offline Rust frozen replay exit **0**; **67 JSONL evidence records**, **4,005,609 bytes**, SHA-256 `efa7cf21502a7150571faa78bbb8351bf4e1003871564d4da6437f4df3782268`. Original model and tokenizer hashes verified before replay.
- One full original reference-versus-prepared native parity replay: **PASS** on every token.
- Separate Rust `audit` executable, parsing only the saved JSONL (not the model), independently recomputed **48 exact native source scores**, **24 writer-step source key equalities**, **696 vector distance cells** and every aggregate. `evidence/independent-audit.json`: **PASS**.
- **Two** pure-math regression tests in this experimental package: **2/2 PASS**; no claim that the entire library's tests were rerun. No training or GPU compute.
- After source-only Rust formatting, a second entire Mac native replay was **byte-identical** to the original, SHA-256 unchanged. The duplicate replay is a local verification copy, not additional independent data.
- `cargo fmt --all` unintentionally formatted 100 tracked files only in this new isolated worktree; the effects were immediately restored with `git restore --worktree -- .`, after confirmation that the worktree began clean. Final tracked diff outside AR-002 and its intentional single notebook row is **zero**. Canonical main and all other agents' worktrees remained clean/unmodified by this unit.
- The original model and tokenizer reside on Wick; small temporary copies were used on Mac. Avoid committing checkpoints, generated binaries or unrelated data. S.21 TEST remains sealed.

## Interpretation and decision

The observed decline in actor/context ratio through recurrence, paired with the 3.29% native raw discrimination-to-bias ratio and 0/12 actual reciprocal election, demonstrates **two correlated architectural weaknesses in the frozen checkpoint**: contextual history is not suppressed relative to useful actor differences in the measured carries, and the surviving query distinction barely influences the actual source election.

**A common root cause has not been demonstrated.** The measured order change also changes writer position and preceding context, the same historical actor fixtures were used in prior studies, and the final projection may be poorly trained even if recurrent transport is adequate. No inference that recurrent quaternion rotations themselves destroy information is justified.

### Next bounded research unit (not executed here)

**AR-003: native operator-specific causal transport probe.** At the actor-source and query boundaries, instrument a *read-only* per-layer trace of the normalized/shifted input, rotor quaternion output, key/value binding, gate and mixed carry, unbound observation, and post-FFN/PKM states, with bit-exact unchanged-forward replay. Perform matched controlled context substitutions and preserve actor and value assignments; separate true isometric rotation from gate-dependent mixture, integer clipping and KV projection. Before any learning or semantic architecture change, test which operator changes the **decision-relevant source margin**, not simply Euclidean geometry. No direct semantic register, target-derived address, unqualified blind test or serving modification is permitted.
