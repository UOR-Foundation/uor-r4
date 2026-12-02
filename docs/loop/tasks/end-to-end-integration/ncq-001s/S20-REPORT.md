# NCQ-001S.20 | Native original-address gradient route beyond sparse support

**Disposition: NATIVE CREDIT MECHANISM VERIFIED; MODEL LEARNING NOT YET QUALIFIED.** Executed on the authorized Mac with the original frozen V4 CPU model and tokenizer. This is a training-only gradient primitive and native reverse-sequence check, not an optimizer update or improved model. The S18b synthetic population was already exposed to previous research.

## Registered hypothesis and implementation

The S20 order was committed first at f9cfc03ca; the fixed Q12 gradient-scale amendment and first native primitive were committed at 0fe054aca before S18b was replayed for S20. Earlier experiments showed gold original occurrences frequently absent from sparse active support, and neither changing key projection nor cosine normalization recovered reciprocal selection.

Source entries are causal: the entry at token step t stores the key projection from step t-1 and the value/identity of token t. A supervised gold label identifies an **absolute original visible entry index**, never a token-string match.

The research-only Rust module crates/uor-r4-native-vector/src/source_credit.rs, under the existing butterfly-research feature, calculates an integer score hinge:

L = max(0, 1024 + score(query,rival key) - score(query,gold key)).

The rival is the strongest other visible original passage-source candidate with stable earliest-index tie breaking. If the hinge is positive, the training-only integer surrogate gives query direction proportional to rival-key minus gold-key; gold-key direction proportional to negative query; rival-key direction proportional to query. The calculation uses the same native Q18 score shift, preceded by a **fixed Q12 upstream loss-adjoint scale 4096**. This is not the exact derivative of the round-shift integer operator. The label, candidate indices and gradients are available only to training instrumentation.

Key adjoints are added to the source entry's preceding-key step (entry_step - 1). The new optional training-only wrapper calls the existing, unchanged native kv_backward_step, then accumulates the query credit through the real butterfly WQ backward, while the earlier key steps consume source WK adjoints through the unchanged butterfly WK backward. A separate reference calls both projection-backward operators independently and must agree exactly.

The ordinary forward reader, standard backward, token-only training callers, optimizer, serving, model checkpoint and tokenizer were not modified. This code uses the existing integer butterfly projections, not softmax or runtime dense matrix multiplication.

Fail-closed checks cover hidden, absent, future/current, wrong-candidate, repeated/out-of-order entry indices and incompatible shapes. Four native unit tests also cover off-support gold, preceding-step routing, no-hinge gradients and a zero-query control.

## Native replay and complete results

The new standalone executable s20/src/main.rs replays all ten previously exposed S18b articles, both source orders, two questions each: **40 complete native prompts**. It checks original all-history native score, top-eight and sparsemax parity, and verifies all **400 source entry keys** against the exact previous-step native key-projection cache. Gold labels are resolved from original BPE source positions only after replay.

The correctly labelled and exchanged-label training-only objectives are compared; then the entire sequence of true native caches is traversed in reverse twice. One traversal injects source credit at the final query step; the other has no source label. The injected traversal must match an independent WQ/WK parameter gradient reference and original key-lag adjoint state exactly. The no-label traversal must leave both projection gradients zero given zero lexical loss.

| Measurement | TRAIN 24 | DEV 8 | Previously exposed TEST 8 | All 40 |
|---|---:|---:|---:|---:|
| Gold outside active native sparse support | 22 | 8 | 8 | **38** |
| Gold outside native full-memory top eight | 10 | 3 | 5 | **18** |
| Positive original-source hinge loss | 24 | 8 | 8 | **40** |
| Nonzero real butterfly WQ gradient | 24 | 8 | 8 | **40** |
| Nonzero real butterfly WK gradient | 24 | 8 | 8 | **40** |
| Native reverse-gradient parity with independent reference | 24 | 8 | 8 | **40** |
| No-label reverse pass gives zero projection gradient | 24 | 8 | 8 | **40** |
| Exchanged original label changes query credit direction | 24 | 8 | 8 | **40** |
| Native score/top-eight/sparsemax parity | 24 | 8 | 8 | **40** |

The hinge was active on all 40 examples, with overall median **59,476.5 native score units**. Every nonzero projection gradient came from actual frozen native original query/key caches. Importantly, the hinge is evaluated only over **original source-passage entries**; native top-eight/sparse support is measured over the **entire visible history** including question and assistant framing. Those candidate populations must not be conflated with earlier S18b passage-only top-eight reports.

## Conclusions and qualification boundaries

**Established:** training-only supervision of an exact original source occurrence can produce nonzero native butterfly query and prior-source-key parameter adjoints even when that occurrence is excluded from sparsemax selection. Reverse-mode traversal matches independent reference parameter gradients 40/40, with the exact key-lag source association. Source-label exchange demonstrably changes the credit direction.

**Not established:** actual optimizer updates or convergence, learned actor-to-value binding, independent prospective generalization, GPU/CPU parity of this new optional gradient, improved natural-language continuation, retained facts, release permission or EOS correctness. A gradient route is a prerequisite for actual training, not its success verdict.

**Recommended S21:** connect this explicit address-loss adjoint to a genuinely bounded native optimizer-training path with a fully fresh sealed natural-language actor/value-disjoint TRAIN/DEV/one-open TEST corpus, multiple seeds, matched token-only and exchanged/disabled source-label controls, strict native CPU/CUDA parity and self-fed fact/partner/EOS gates. Keep the S20 primitive disabled in production until those requirements qualify it.

## Evidence and reproduction

- New module: crates/uor-r4-native-vector/src/source_credit.rs.
- Native research executable: docs/loop/tasks/end-to-end-integration/ncq-001s/s20/src/main.rs.
- Full 40-row original evidence: s20/evidence/source-credit.jsonl.
- Independent deterministic validator: s20/analyze.py.
- Four-cohort summary: s20/evidence/SUMMARY.jsonl.
- Raw-evidence SHA-256: 1682efc5c99493cd3fbe1e59615d67055d522d55442b0ffe66ab97424bc59223.
- Frozen checkpoint SHA-256: 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e.
- Original tokenizer SHA-256: a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377.

Reproduction commands, from the isolated worktree:

    cargo test -q -p uor-r4-native-vector source_credit
    cargo test -q -p uor-r4-native-vector source_reader --lib
    cargo test -q --manifest-path docs/loop/tasks/end-to-end-integration/ncq-001s/s20/Cargo.toml
    python3 docs/loop/tasks/end-to-end-integration/ncq-001s/s20/analyze.py

Replaying the historical S18b panel is retrospective only. No source model or production checkpoint was trained or modified.
