# AR-027e: bounded cross-plane native Q/K geometric transport

**Scientific disposition: FAIL semantic promotion.** Actual native original next-BPE training on Wick compared two frozen fixed-degree integer topologies, stride=1 ring and stride=7 ring. Both used the same pinned checkpoint and tokenizer, original 24 TRAIN and 24 gradient-heldout actor queries, two native integer epochs and actual greedy BPE/physical source evaluation. No gold source-address teacher. Model not promoted.

## Operator and contract

Research-only pre-rotation Laplacian: each 2D plane is coupled to exactly two neighbors, with signed integer shift by 2 and ACT_CLAMP, before the existing causal Cayley Q/K rotation. Strides 1 and 7 are fixed experimental alternatives. Its adjoint is a clipping-aware straight-through surrogate, not a mathematical derivative through quantization or hard top-k. The uncoupled model retains original native behavior. Frozen protocol: ORDER-COUPLING.md.

Frozen UORBFY04 model SHA256: 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e. Frozen ByteBPE SHA256: a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Offline release native binary and original next-BPE objective executed. Native focused qualification PASS, standalone differential primitive 3/3 PASS. Full workspace unit suite not executed due unrelated uncached root Git dependency in offline mode.

## Matched original native outcomes

| Arm | Heldout native next-BPE loss | Correct greedy BPE | Reciprocal physical keys | Generated reciprocal episodes | Ordinary4 native loss |
| --- | ---: | ---: | ---: | ---: | ---: |
| AR027d analytic upstream, no coupling | 37,366,020 | 0/24 | 0/12 | 0 | 5,224,754 |
| Ring1 transport only | 50,587,933 | 0/24 | 0/12 | 0 | 5,223,841 |
| Ring1 upstream correct target | 37,807,579 | **5/24** | **0/12** | 0 | 5,224,437 |
| Ring1 upstream wrong target | 38,030,313 | 4/24 | 0/12 | 0 | 5,224,163 |
| Ring7 transport only | 50,598,299 | 0/24 | 0/12 | 0 | 5,226,209 |
| Ring7 upstream correct target | 50,598,299 | 0/24 | 0/12 | 0 | 5,226,209 |
| Ring7 upstream wrong target | 50,598,299 | 0/24 | 0/12 | 0 | 5,226,209 |

Frozen baseline ordinary4 loss is 5,223,954. Thus both upstream ring1 and ring7 degrade ordinary language. Ring1 5/24 actual BPE does not demonstrate actor binding: wrong-target also attains 4/24; no arm elects reciprocal physical keys. Ring7 records ZERO upstream WQ/WK gradients and no angular or local parameter change for either epoch. This is gradient-support collapse, not yet proof that stride-7's trained relational representation is inferior.

## Audit and preservation

Each variant exited zero with 496 native JSONL records and SHA256-verified mirrored raw receipts. Both per-run saved-only independent audits PASS for stage census, frozen input IDs, ordinary next-BPE loss, original greedy BPE correctness, physical 64D integer source scores, writer-key equality across the two queries, and outcome totals. The original adjoint-only pairwise audit demanded frozen identity arm equality between variants, which is not a valid comparison when the forward operator changes. The topology-aware paired receipt intentionally independently audits each variant without that requirement. See evidence/paired-topology-audit.json. This audit does not reimplement native backpropagation or the optimizer.

## Decision

NO model promotion. Next falsifier: instrument real native top-k/sparsemax and clipping path to localize ring7's missing gradient. Then compare gradient-supported fixed-degree alternative topology, not arbitrary larger training or more parameters. S21 TEST unopened. Raw receipts remain on fast NVMe /mnt/nvme2tb/r4-research/run-logs with mirrored Plexpool copies. No rented GPU.
