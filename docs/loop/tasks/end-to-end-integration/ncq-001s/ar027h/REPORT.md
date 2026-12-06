# AR-027h: Native active-source competition is absent in ring7

**Native original-next-BPE result: precise structural bottleneck identified; no model promotion.** Uses the frozen original UORBFY04 checkpoint, pinned ByteBPE, 24 real TRAIN cases with both fact orders, actor questions, swaps, actual original KvOriginalCreditStep support, and ring1/ring7 fixed-degree transport. Zero source-index/oracle labels were used by the native training objective. This observational diagnostic makes no changes to serving inference, sparsemax, backward arithmetic or checkpoint serialization.

| Actual native trace stage across original 24 TRAIN cases | ring1 | ring7 |
| --- | ---: | ---: |
| Read groups with active readout gradient | 24 | 24 |
| Active read groups with exactly one selected entry | 19 | **24** |
| Selected entry pairs in active read groups | **5** | **0** |
| Active pairs with different selected memory values | 5 | 0 |
| Active pairs with coordinate-support overlap between dr and value differences | 5 | 0 |
| Active pairs with nonzero dr dot value difference | 5 | 0 |
| Active pairs with zero nontrivial dot due to geometric cancellation | 0 | 0 |
| Active pairs with differing copy dp credit | 5 | 0 |
| Individual nonzero centered score-gradient dz entries | 10 | **0** |

**Mechanism:** every gradient-active ring7 read group has k=1 selected entry. Consequently original mean centering gives dz=dp-floor(dp/1)=0. The earlier 756/780 groups with distinct selected value vectors arise mostly when no readout learning gradient reaches the group; they do not provide competition at supervised steps. Thus neither orthogonal value-gradient support nor geometric cancellation has been demonstrated as the primary cause of ring7 zero gradients in this dataset. Ring1 supplies 5 groups with active competing sources, supporting 10 nonzero dz entries and active WQ/WK gradients.

**Next architectural falsifier:** Investigate why the fixed ring7 forward topology concentrates the sparsemax score distribution into one positive-support source at the training-active steps. Trace actual top-k score gaps, sparsemax threshold/support and readout credit timing. Compare ring1 and ring7 at the same native tokens before altering objective, selection operators or feedback math. An oracle-free bounded topology alternative is justified only after identifying whether sparsemax saturation is geometrically induced. No artificial gradient repairs.

Both real optimized native traces produced 100 JSONL records, exited 0 and passed SHA256 validation and byte-identical mirrored Plexpool copies. The compact independent audit in evidence/active-competition-audit.json checks frozen inputs, 24-case census, 96 original-native trace records per topology, source competition invariants and zero-gradient evidence; raw logs and hashes remain on Wick NVMe and Plexpool. It does not reimplement original native model forward or BPTT. No S21 TEST opened, no checkpoint promotion, no GPU rental.
