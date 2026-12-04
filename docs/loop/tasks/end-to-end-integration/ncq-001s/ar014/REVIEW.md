# AR-014 internal adversarial review | Isolated original output-credit pathways

**Review status:** This is an authoring-session research-code and evidence critique, **NOT** the required fresh-context independent exact-head GitHub review. Do not treat it as an approval to merge or promote an architectural replacement.

| Gate | Finding and evidence/limit |
|---|---|
| Original model, split and seal | **PASS**: original frozen UORBFY04/ByteBPE SHAs; TRAIN only article0/2/3 × 8=24 examples; strict gradient-unseen but historically exposed actor1/4/5, extra6, original ordinary16. No S21 TEST opened |
| True next-BPE-derived learning | **PASS**: original `ButterflyV4Model::accumulate_sequence_grad` on final BPE masked correct target with full actual mixed source/copy coarse and fine head. No synthetic gold-memory-address or target-cell auxiliary gradient |
| Original integer optimizer, single dose | **PASS, scoped experiment**: exactly one existing `adamw_update_slice_v4` per registered coarse or copy-gate slice with original cursor and no weight decay, independent fresh moments lr_q8=512/eps16/seed9. No new learned operator or production feature path |
| Parameter isolation | **PASS, native original serialization**: coarse-only changes 11,473 i16 coarse centroids; copy-only changes 701 i16 copy weights/bias; original model cloned, all OTHER parameter bytes verified bit-identical after restoring allowed slice + step counter |
| Parameter credit reachability | **PASS**: native original averaged gradient nonzero coarse53,654, copy-weight1017 and copy-bias1. This alone cannot qualify useful language |
| Original greedy and native source | **PASS for measurement, FAIL for capability**: per-token original reference/fast output and entire KV/carry parity; true writer predecessor `entry_step` source keys. Correct source TRAIN11/24, strict12/24, extra4/8 and no complete reciprocal episode; original trained arms leave them unchanged |
| Correct coarse lexical output | **FAIL**: target coarse cell selected 0/168 original actor evaluation receipts across all three arms; actual correct generated next-BPE 0/168. Small loss improvements cannot replace generated-token evidence |
| Ordinary preservation | **FAIL**: coarse-only ordinary16 +123, copy-gate-only +1,391; copy-gate-only ordinary4 +192. Coarse-only ordinary4 unchanged, but independent original ordinary16 gate fails |
| Independent saved-only audit | **PASS within scope**: 336 independently recomputed original integer `kv_score` source scores, 168 actor receipts, original source reciprocity counts, generated token / target equality, 48 ordinary loss receipts, 3 summaries. Original BPTT and output-embedding projections cannot be independently reconstructed without original model, so this audit is not complete native proof by itself |
| Null/positive controls | **PASS diagnostic**: unchanged frozen arm; two isolated native updates with non-target parameter identity; same original frozen train/strict/extra/ordinary data, copy-vote positive and true generated output separately measured. No gold source-index switch, no new frame-oracle |
| S.21 / blind / GPU / multihead | **NOT TESTED** beyond sealed S21 and source split. Strict identities have appeared in earlier research. Frozen checkpoint has one original read head. No GPU/WASM or newly blind actor generalization |
| Independent exact-head adversarial review | **OPEN**. Request external fresh-context review of original native slice cursor, model byte-isolation proof, gate/copy BPTT gradient, source value lag and frozen/native loss. Internal review is not signoff |

## Most important falsification

The hypothesis “only move coarse centroids or only move copy gates with genuine next-token credit and the original writer-reader relation will start generating correct actor values” is **not supported at the registered one-step dose**. Both projections/gradients are reachable, and coarse training loss decreases, but the correct target coarse cell remains unselected in every actor evaluation. The upstream actor source election cannot improve when the WQ/WK/key state is unchanged, which correctly demonstrates the need for a *joint* source-to-lexical representation.

Do **not** infer that correct next-token language is mathematically impossible from a single update or that the original native backward rule is globally defective. The proof is a narrow deterministic original frozen model/update experiment. Larger learned models, different architectures and longer optimization schedules remain logically possible, but another unbounded sweep without new causal architectural evidence is not justified.

## Reviewer checklist and next gate

Independently verify the exact committed head and original SHA; check `apply_research_coarse_copy_credit_step` cursor alignment against the original all-parameter AdamW slice order; check no weight decay is applied outside the allowed slice and copy-only gates are complete for all heads. Independently inspect original next-BPE target loss/COPY gradients, original writer key/value one-step lag and target-free inference. Compare strict actual generated next-BPE with coarse winner, and inspect ordinary4/16 original last-token loss. Review the saved-only Rust auditor's actual independent scope rather than accepting its PASS as a complete model re-execution.

**Authorization:** publish a **draft dependent research PR only**; no model promotion, no protected main merge, no change to sealed S21 TEST access, no further AR012/014 optimization sweeps as a suggested fix. AR-015 should begin with a falsifiable, source-index-free **joint geometric relation-to-lexical binding** specification, independent mathematical challenge and explicit native actual generated-BPE and ordinary-preservation gates.
