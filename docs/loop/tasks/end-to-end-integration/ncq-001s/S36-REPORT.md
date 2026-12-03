# NCQ-001S.36 | Prediction-driven counterfactual source competition: answer-sensitive geometric gradients, not yet retrieval

**Disposition: COMPLETED native research experiment with a positive gradient-delivery gate and a negative one-step native language/retrieval gate.** The experiment ran on the authorized Mac from a separately pinned S36 implementation commit `216feefd8`, using the exact original frozen checkpoint and tokenizer from S35. The research-only surrogate changes **training backward**, never the original sparse top-eight/sparsemax forward, the default original backward API, serving inference, production weights, or tokenization. It uses **no source addresses**, actor boundaries, question parsing, linguistic source labels, or source oracle during training. The original S21 reserved TEST was not accessed.

## Why this is a meaningful, bounded advance

S35 proved that the original last-answer-token next-token prediction (NTP) objective generates nonzero output-head/copy/value gradients but **zero WQ/WK source-election gradients** on both actor questions. When all preceding tokens receive NTP supervision, WQ/WK gradients are nonzero but *identical between correct and exchanged final answers*. The missing part is **answer-contingent geometric source credit**, not the sheer existence of any recurrent gradient.

S36 introduces a **training-only, integer-compatible straight-through surrogate**. It first calls the actual original per-step KV reverse path. At the answer-query step, it also visits *every visible causal KV entry*, including occurrences outside the original top-eight, computes (1) candidate read-value Q15 adjoints using the actual downstream residual gradient and output gain, and (2) candidate copy-vote adjoints using the actual original hierarchical coarse/fine next-token-loss derivatives and the current copy gate (when the advancing cursor is inactive). Each candidate's combined credit is centered over all visible entries. The fixed registered Q12 upscale is 4096 before original 18-bit score and butterfly WQ/WK key/query projection adjoints. Key credit routes to **entry_step minus one**, respecting the original previous-token KV address lag. It never substitutes gold source occurrence IDs. The surrogate does not claim to be the exact derivative of a hard top-k or integer sparsemax boundary.

Protocol was committed independently first at `d7b53aee8`; implementation/harness was committed **before the original S36 model experiment** at `216feefd8`. Executed original code is hash-pinned, with frozen model SHA-256 `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` and tokenizer `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.

## Fixed design

- **TRAIN:** two original historically exposed S25 actor-pair-0 literal-roles-v2 conversation prefixes, both reciprocal questions (Adela/Annika with arrow/balloon); only final correct or deliberately exchanged next *answer token* supervised. Both labels are ordinary token IDs, **not source addresses**.
- **Control arms:** original native NTP with correct target and exchanged target; surrogate correct target, exchanged target and disabled/zero mask. The original V4 loss, teacher forcing, copy gate, value read and recurrent trunk are retained.
- **Optimizer:** after the gradient gate only, one native full integer AdamW step for surrogate correct, surrogate exchanged and all-zero gradient control, all from the same original checkpoint, lr_q8=512, wd_shift=20, eps=16, sparse_skip=true, learn_pkm_keys=true, seed36. No checkpoint saved or promoted.
- **Exposed evaluation:** same original 16-prompt S25 grid, including the two TRAIN prompts, six other order/assignment/question combinations with the same actors and eight prompts of historically exposed article1 actors. This is **not prospective independent TEST**. Check full original first-head source rank1 (over all visible entries), positive top-eight sparsemax mass, next greedy answer token, original actor/value source margins and strict reciprocal pairing.

## Native loss and gradient findings

| Measured native quantity | Original correct | Original exchanged | Surrogate correct | Surrogate exchanged | Surrogate disabled |
|---|---:|---:|---:|---:|---:|
| NTP loss sum, integer units | 4,443,709 | 4,344,194 | 4,443,709 | 4,344,194 | 0 |
| Supervised next-token targets | 2 | 2 | 2 | 2 | 0 |
| Nonzero WQ/WK gradient coordinates | **0** | **0** | **20,352** | **20,352** | 0 |

The matched original correct-vs-exchanged WQ/WK gradient vectors are **identical** (0 differing coordinates). The matched surrogate WQ/WK gradient vectors differ at **18,008 coordinates**, passing the pre-registered answer-sensitive gradient gate. Their native NTP losses match the original forward *exactly*, meaning the prediction-serving calculation was not replaced by a dense smoothing kernel.

Across the two surrogate final-query calls, there were 63 evaluated visible causal candidates, **47 outside the current top-eight selections**. Correct-target candidate records: 63 nonzero read credits, 63 nonzero copy credits, 63 nonzero centered credits; exchanged-target: 60 nonzero read credits, 63 nonzero copy credits, 63 nonzero centered credits. Disabled mask: no surrogate candidate traversal or gradient. These are *per-candidate/arm totals across both examples*, not 63 independent contexts or a retrieval success rate. The candidate surrogate uses *raw prediction-loss derivatives*, but its off-support extension and Q12 upscale are **constructed**, not an exact gradient through a discontinuous forward election.

## One optimizer step: genuine geometry changes, no rank-one retrieval

The zero-gradient native AdamW control is essential. Its WQ/WK hash changed from the frozen geometry because of optimizer decay/rounding, but its result differed from both supervised branches. Exact post-step geometry SHA-256:

- Surrogate correct: `387254ecaa6ebee08a540333769e6f71500ada2e2cc2bbf8018337f856b83298`
- Surrogate exchanged: `5781dc1a18813243fed5ba2bfdc8ab7093afa4c42884ee689a4e6997c6e96ba8`
- Zero-gradient AdamW: `aa23864cc3a1c2439032c02db40dd9494fc95d10bb440187f6eab76e4bc4193a`

| Original-native replay measure (16 exposed prompts) | Frozen baseline | Surrogate correct step | Surrogate exchanged step | Zero-gradient optimizer |
|---|---:|---:|---:|---:|
| Full first-head true source rank1 | **0/16** | **0/16** | **0/16** | **0/16** |
| Positive first-head true-source sparse mass | 0/16 | 0/16 | 0/16 | 0/16 |
| True source inside original head0 top-eight | 8/16 | 8/16 | 8/16 | 8/16 |
| Greedy correct next answer token | **0/16** | **0/16** | **0/16** | **0/16** |
| Strict reciprocal source rank1 contexts | 0/8 | 0/8 | 0/8 | 0/8 |
| Correct-vs-rival source score margins, sum | 43,002 | **49,713** | **38,388** | 43,198 |
| Change in summed pair margin vs frozen | 0 | **+6,711** | **-4,614** | +196 |

The training pair itself moved in the expected signed direction for the correct branch: its two pairwise source margins changed from `[28056,-21709]` frozen to `[29059,-20550]` correct, compared with `[26761,-22970]` exchanged and `[28057,-21709]` zero-gradient. **This is only a partial, aggregate directional signal.** Pairwise positive margin against one rival is not first-head rank1 against all distractors, nor evidence of learned reciprocal bindings. Many exposed replay margins moved in the wrong direction. No self-fed response quality or EOS stop test was run.

**Scientific conclusion:** the first missing link, **answer-label-dependent credit reaching WQ/WK through the genuine native NTP error**, is demonstrably repairable with a training-only surrogate. But a single integer AdamW step fails to get an originally off-support source elected, so this is not yet a functioning geometric language model. The result does not establish that prolonged surrogate training converges, that the surrogate is a stable optimization direction, or that the internal source competition generalizes to unseen actors, composition or prose.

## Independent audit, control and reproducibility

The actual single pinned native original experiment exited successfully with 74 JSONL receipts at `s36/evidence/native-once.jsonl`, SHA-256 `234a69971be355b1f140bbb8eadfa87437185ed3e7cf312f1cfadf7d56ee7532`. Independent, **read-only** `s36/analyze.py` checked both frozen hashes, full 16-prompt stage grids, supervised target masks and label exchange, off-support candidate metadata, original-gradient equality, 18,008-coordinate surrogate label differential, disabled zero gradient, optimizer controls and all strict 16-item native replay aggregates. It does **not** independently rederive the native backward calculus or integer optimizer.

The S36 executable suite passed **2/2 tests**. A separate full native-vector suite initially failed **one new synthetic unit test**, because the synthetic memory had only five visible entries and could not contain a top-eight excluded candidate. This was a **test-fixture error**, not an experiment or native implementation failure. The fixture was subsequently enlarged to 12 visible entries. The native-vector library suite then passed **136/136**. The executed native surrogate implementation **before the `#[cfg(test)]` boundary is byte-identical** between the original pinned experiment commit and this post-experiment test-fixture correction, with its implementation-only SHA-256 `9f1247f14c83baedb97c0855578a67f9a4761fce0fade34a58bbbf071022aa1e`. The native registered experiment was **not** rerun or tuned after inspecting the evaluation. Its original receipt remains unchanged.

The existing production forward and default native backward were retained, and all training/optimizer updates were in memory. Other agents' worktrees and the canonical main checkout were not edited during the experiment.

## Next bounded research question (S37, not performed here)

Separate the prediction-driven **read-value** and **copy-vote** credit contributions with pre-registered ablations, then test a fixed small sequence of native optimizer steps against source-rank margins, dominant distractor scores, positive sparse support and actor-disjoint reciprocal outcomes. First measure whether source margin improvements survive larger steps or whether the backward surrogate updates the wrong competitors. Distinguish gradient nonzero, true optimizer displacement and actual rank/answer changes at every gate. Do not insert actor-source or grammatical rules, and do not open reserved original S21 TEST.
