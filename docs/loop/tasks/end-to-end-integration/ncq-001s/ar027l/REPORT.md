# AR-027l: Original native full-Q64/K64 actor-discrimination experiment

**Disposition: actor-query discrimination is geometrically weak relative to source-key separation; reciprocal physical source binding still fails. No semantic promotion.** This experiment executed real original native UORBFY04 prepared inference with the frozen UORBFY04 checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Both frozen zero-angle ring1/ring7 options were used, original 24 TRAIN actor questions from articles0/2/3 (two actor sides, passage orders, value swaps). No training, no model inference modifications beyond the already opt-in transport, no checkpoint promotion or source-oracle optimization.

## What was actually measured

The native experimental harness now emits the full actual Q64 read head, 64-dimensional physical source-key K64 for BOTH actor-value memories, the identical 64D protocol-prefix key, causal writer/value steps and the original integer native score of each. Both actor questions are matched to the SAME factual passage, not the same token-count assumption. The physical actor-value writer keys and the protocol prefix key were verified *bit-for-bit identical* between the two questions, and all original integer Q/K scores were recomputed independently as clamp_i32((sum(q[d]*k[d]) + 2^17) >> 18). The independent saved-only audit additionally verified the algebraic identity dot(Q0-Q1,K0-K1) = dot(Q0,K0-K1)-dot(Q1,K0-K1) using wide Python integer accumulation, native scores, original source writers and signed reciprocal conditions.

## Measured original TRAIN results

| Exact full-vector diagnostic across 12 actor-question pairs per topology | Ring1 | Ring7 |
| --- | ---: | ---: |
| Median cosine similarity between actor question Q64 vectors | **0.9512** | **0.9573** |
| Median cosine similarity between the two actor-value K64 vectors | **0.7899** | **0.7725** |
| Median cosine alignment of Q0-Q1 with K0-K1 | **0.0474** | **0.0814** |
| Median Euclidean Q64 actor-query displacement | 88,353.5 | 86,421.0 |
| Median Euclidean actor-source K64 separation | 267,948.7 | 280,431.7 |
| Median absolute common actor-source score margin | 63,461.25 | 65,416 |
| Median absolute actor-specific discrimination margin | 6,197 | 6,325.25 |
| Correctly signed actor discrimination | 7/12 | 9/12 |
| Correct reciprocal physical actor-source pair selection | **0/12** | **0/12** |
| Actor-source K64 and protocol K64 writer keys identical across paired actor questions | 12/12 | 12/12 |

**Mechanism-level observation:** The two actor-value physical keys exhibit significant non-identical geometric separation, while different actor questions produce strongly similar Q64 vectors (median cosine around 0.95). Most importantly, the actor-query difference points nearly perpendicular to the physical key-difference direction on average by the median cosine (0.047/0.081). The actual original dot scoring therefore changes with the actor question, but not enough in the source-differential direction to overcome the common source preference, reproducing 0/12 reciprocal physical source selections. This is an observed geometry/credit-allocation mismatch, not proof that all possible R4 geometric query models would fail or that source keys are semantically meaningful. A large Euclidean displacement alone is not equivalent to useful directional discrimination.

**Research distinction:** The earlier AR027i study showed that ring7 original sparsemax gradients vanish because score gaps exceed 32768; AR027j showed scalar score rescaling increases source support but retains the wrong protocol-prefix winner and often excludes true actor-value sources from top8; AR027k showed actor-related scalar score differences are too small. AR027l now provides the missing actual 64D vector evidence. The physical key-vector identity across the two differently tokenized actor questions excludes incidental key rewrite or source-writer instability as the cause of the observed score contrast.

## Frozen controls, audit scope and preservation

ORDER.md was committed to GitHub before the actual AR027l native build and execution. Each of the two optimized release native Wick runs emitted 27 JSONL records (24 original actor vectors, original input seal, native reference-prepared identity parity, and frozen end seal), exited successfully and was SHA256 verified. Copies were byte-compared to mirrored Plexpool. The reference/prepared original UORBFY04 identity check passed. Original checkpoint/tokenizer SHA256 verified both at start and exit and binary/source/input hashes were preserved in evidence/binary-input-sha256.txt. Independent saved-only full-vector audit is audit.py and evidence/full-vector-audit.json, which replays every original native integer source and protocol score from real Q/K vectors and verifies 12 pairings/geometry for each topology. The audit does not re-run the original model forward computation or perform training.

**Limitations:** Measurements are from the original 24 TRAIN cases, NOT the strict heldout split, with known actor-source addresses used solely for grading and source-vector retrieval. The median cosine and other statistics are diagnostic floating point summaries computed from original integer native Q/K coordinates; they are not runtime operators and do not introduce dense inference or softmax. No S21 TEST opened. Native semantic promotion gates remain unchanged and unpassed: >=2/12 physical reciprocal pairs, >=1 second-presented correct original BPE, >=1 complete generated reciprocal episode, no ordinary4 next-BPE degradation.

## Next falsifier

Measure whether a bounded, actor-conditioner-only native geometric update can increase Qdelta alignment with Kdelta using **only the original next-BPE learning objective**, while preserving original source-address oracle prohibition. Before proposing larger model/generation expenses, build a no-training source-contrast attribution by projecting actor-query changes onto stable key-difference directions, matching fact-order and same actor-content counterfactuals. Any subsequent native training variant must include correct versus wrong BPE target, same original TRAIN/strict partitions, physical source election and ordinary-language nondegradation gates. Do not promote by cosine or loss alone.

Raw receipts on fast Wick NVMe /mnt/nvme2tb/r4-research/run-logs/ar027l-original-QK64-ring{1,7}.jsonl and verified mirrored Plexpool copies under /mnt/plexpool/uor-r4-corpus/ncq-ar-scratch; compact evidence and saved-only audit committed in this directory. No rented GPU, no model promotion.
