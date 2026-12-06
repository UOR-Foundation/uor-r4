# AR-027o: original native read/copy gradient timing and sparsemax annihilation

**Disposition: PASS actual native diagnostic, still FAIL reciprocal semantic binding; no model promotion.** Both real original optimized native UORBFY04 masked next-BPE backwards ran on Wick with original frozen checkpoint SHA256 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e and ByteBPE SHA256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377. Read-only original TRAIN cases articles 0/2/3, two fact orders, value swaps and actor questions. Separate frozen fixed-degree ring1/ring7 geometries. No original forward/inference modification, source-label optimizer, new training or S21 TEST.

## Original causal computation audited

At the original supervised token, native backward computes dr from native dx and output gain, then read_dp(i) from round_shift(sum_d dr[d]*u_i[d],15), copy_dp(i) from the original copy head when copy cursor absent, combined dp as their exact integer sum, and centered dz_i = dp_i - floor(sum(dp)/k) for the original selected sparsemax support k. Each actual selected source is physically bound to an immutable earlier key writer step entry_step-1, with native positive Q15 weights. We recorded all original per-step read/copy dp, selected writer steps, support, original copy gate, cursor and the centered dz without changing these computations. Both native runs emit 100 JSONL records each, including 96 per-arm original BPTT case observations, original input seal, identity parity, finite-difference probe and final frozen no-promotion seal.

| Real original native TRAIN count (original correct-target upstream arm) | Ring1 | Ring7 |
| --- | ---: | ---: |
| Read-head backward groups processed across 24 cases | 780 | 780 |
| Groups with nonzero readout dr | 24 | 24 |
| Groups with nonzero rounded read_dp | 24 | 24 |
| Groups with nonzero copy_dp | 24 | 24 |
| Groups with nonzero combined dp | 24 | 24 |
| Groups with original copy derivative present | 24 | 24 |
| Nonzero combined dp groups with singleton positive sparsemax support | 19 | 24 |
| Groups with active competing sources and nonzero dz | **5** | **0** |
| Individual nonzero original dz entries | **10** | **0** |
| Groups with copy cursor suppressing copy credit | 0 | 0 |

Every native supervised original TRAIN case has real read and copy gradient contributions; the copy channel itself is not absent. These gradients occur at the original supervised next-BPE read position. In ring7 all 24 useful readout positions have only one positive sparsemax source, so the original centered score gradient vanishes algebraically. Ring1 has five positions with two competing positive-support sources and nonuniform credit; the remaining 19 are singleton and yield zero. This confirms differentiated causal credit is lost at selection/centering, rather than at the first presence of original loss, readout dr, or copy dp. The original fixed protocol-prefix source remains a dominant competitor in those rare ring1 positive credit events, as separately established by AR027n writer-key audit.

**Limits:** this is a structural gradient/timing audit of the existing original language objective, NOT a training experiment and not evidence that increasing support automatically learns relationships. Raw source-address labels were NOT used by the native computation. The independently recomputed selected group dp and dz from saved native receipts are sufficient to diagnose this numerical dead edge; the auditor does not reexecute native BPTT or model forward. Independent saved-only auditor PASS includes exact integer read + copy addition, floor-centering, source writer causality, native sparsemax positive-support counts, original TRAIN question census and frozen model/tokenizer seals.

## Reproducibility and next falsifier

Frozen ORDER.md was committed before native instrumentation. Original release Cargo check/build passed with fast secondary NVMe. Both native runs exited 0 and their complete 100-row JSONL/stderr/checksums passed SHA256; archived byte-identically in mirrored Plexpool under ar027o-native-read-copy-ring1/ring7. Independent audit.py and compact evidence/read-copy-timing-audit.json re-ran identically; binary/source/checkpoint/tokenizer SHA256 preserved in evidence/binary-source-inputs.sha256. The model checkpoint was not saved or promoted, no S21 TEST and no rented GPU.

**Next meaningful experiment:** compare two actor questions at the same causal physical source writer positions and record the original readout dp decomposition for the queried actor versus the protocol-prefix source, with the original native next-BPE target and wrong-target control. Measure which original loss terms create different dp gradients before sparsemax selection, not just larger score support. Any later architectural change must remain integer-geometric, original next-BPE trained and evaluated under reciprocal source election, actual generated BPE and ordinary4 nondegradation; no teacher source identities.
