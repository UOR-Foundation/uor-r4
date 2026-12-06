# AR-027n: Original next-BPE causal physical writer-key credit attribution

**Disposition: native causal writer-credit audit PASS; semantic model promotion remains FAIL.** This experiment executes the actual original UORBFY04 masked next-BPE native backward pass on Wick with frozen original model SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and original ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Two fixed ring1/ring7 native geometric topologies, 24 original TRAIN questions (articles 0/2/3, both fact orders, swaps, actor sides); no new training, inference intervention, source-based gradient, or sealed S21 TEST.

## Exact native derivative routing

The actual native read calculates selected dp, original sparsemax centered dz, then adds query-gradient coordinates from round_shift(dz * stored physical key64, 18) and writer-key-gradient coordinates from round_shift(dz * original query64, 18). The physical writer step is entry_step-1, and it must be earlier than the current query read. Research-only instrumentation records every nonzero dz event with original source entry, its physical key-writer step, Q64/K64, original sparsemax p_i, raw gradient L1 and shifted-gradient L1. The native forward, top-k, sparsemax, gradient formula and model parameters remain unchanged. Every recorded original integer gradient product, shift, writer-key lag and causal inequality was independently recomputed from raw native receipts in audit.py, without replaying native model BPTT.

| Original native TRAIN score-credit events | Ring1 | Ring7 |
| --- | ---: | ---: |
| Native TRAIN cases | 24 | 24 |
| Nonzero dz score-credit events | **10** | **0** |
| Events routed to fixed protocol-prefix writer step 3 | **5** | 0 |
| Events routed to writer step 8 | **3** | 0 |
| Events routed to writer step 30 | **2** | 0 |
| Events addressed to *queried* actor source writer | **2** | **0** |
| Events addressed to *other* actor's source writer | **1** | **0** |
| Exact shifted query score-adjoint summed L1 (selected events) | 45,930,430 | 0 |
| Exact shifted writer score-adjoint summed L1 (selected events) | 30,621,028 | 0 |

**Critical correction to preliminary inspection:** A first quick count treated two known actor writer positions without checking which actor the question was asking about, and incorrectly described zero correct-actor events and three other-actor events. The final independently validated relative-to-query grading is **2 correct, 1 wrong** among 10 total events. All ten detailed events and actual writer-key addresses remain in evidence/causal-writer-credit-audit.json. A correct-address event does not imply successful actor-source selection: it can receive small positive weight while the unrelated protocol-prefix key remains dominant. The actual native semantic reciprocal source gates remain failed.

Ring1's ten events occur in five original TRAIN question cases, each with two competing positive-support sources. In all five events one of the two source keys has writer step 3, the shared fixed protocol prefix, while the competing writer can be step8 or step30; correct queried actor writer-step receives credit twice, other actor step once, and the remaining unrelated writer instances twice. Ring7's original native positive-support singleton at all gradient-active steps yields zero centered dz and no writer score-gradient credit. This strongly suggests original next-BPE learning credit is weak and misallocated relative to relational source selection. It does NOT prove a modified objective or more layers would fix semantic binding.

## Evidence, limits, next research falsifier

Both optimized original native read-only traces exited 0 with 100 JSONL records each, frozen model/tokenizer SHA verified before execution, original source writer one-step lag held throughout, per-log SHA256 verified and raw JSONL/stderr/checksum copies byte-compared to mirrored Plexpool. Independent saved-only audit PASS and rerun bit-for-bit reproduction. The audit independently reconstructs original exact integer Q/K score-gradient products but not full native BPTT or optimizer; no S21 TEST, no new promoted checkpoint, no GPU rental. Committed compact receipts and exact binary/source/input hashes are in this directory; raw original native logs are on Wick fast NVMe at /mnt/nvme2tb/r4-research/run-logs/ar027n-native-writer-credit-ring1/ring7, mirrored to /mnt/plexpool/uor-r4-corpus/ncq-ar-scratch.

**Next falsifier:** Identify why the original next-BPE objective supplies useful differentiable readout credit only in a few TRAIN cases and why the protocol-prefix key dominates native source competition. Compare existing readout/copy-grad timings and candidate source steps at the exact supervised BPE position, and measure whether original Q/K gradient orientation is relevant to actor-source distinction without introducing a gold source-address teacher. Any new training intervention must be preregistered and evaluated under original correct-vs-wrong BPE controls, actual native generated BPE and reciprocal physical source election plus ordinary4 nondegradation.
