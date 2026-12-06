# AR-027f: Native original-next-BPE credit tracing, first observed dead edge

**Result: empirical first-dead-edge localization, no repair or model promotion.** AR027e fixed-degree ring1 and ring7 had different native gradient support: ring1 5/24 correct heldout greedy BPEs and nonzero WQ/WK group derivatives; ring7 0/24 and none. Both retained 0/12 reciprocal physical source selection, so neither qualifies semantically.

This diagnostic reused the actual native R4 research_original_gradient_support_trace and KvOriginalCreditStep in uor-r4-native-vector, with original masked next-BPE loss, pinned checkpoint and ByteBPE hashes, all 24 TRAIN cases (article0/2/3, both actor sides, fact orders and swaps), four research arms, and both original ring topologies. An environment-gated AR027F_TRACE_ONLY=1 causes the existing native AR027d harness to capture per-step evidence before any optimizer update. This does not change default training or native inference; the original checkpoint remains unchanged. No strict/heldout labels used.

Exact original checkpoint SHA256: 672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e. ByteBPE SHA256: a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377.

| Trace stage (summed across native backward steps for true-target upstream arm, 24 cases) | ring1 | ring7 |
| --- | ---: | ---: |
| Picked memory read occurrences | 5,568 | 5,568 |
| Positive sparse weights occurrences | 1,320 | 1,398 |
| Nonzero dx coordinates | 24,570 | 24,572 |
| Nonzero dr coordinates | 24,382 | 24,382 |
| Nonzero read dp entries | 29 | 24 |
| Nonzero combined dp entries | **29** | **24** |
| Nonzero centered dz = dp - floor(sum(dp)/k) entries | **10** | **0** |
| Nonzero query/key product entries after integer score shift | 640 each | **0 each** |
| Nonzero full query/writer-key adjoint coordinates | 320/640 | **0/0** |
| TRAIN cases with any WQ/WK group gradient | **5/24** | **0/24** |

**First observed dead edge:** ring7 retains nonzero combined score-competition dp, but every selected-entry centered score gradient dz is zero; all subsequent Q/K gradients vanish. The original backward code computes mean=kv_floor_div(sum(dp),k) then dz=dp[i]-mean. On these recorded steps, the nonzero dp fails to produce nonzero dz, which can happen for k=1 (a one-entry selected set), for uniform dp, or via integer rounding. We must inspect selected k and individual dp values before assigning a specific numerical mechanism. The saved native trace proves the stage ordering and zero counts, not the precise cause of each zero. Sparse support itself is not absent: ring7 actually records more positive sparse-weight occurrences.

The wq_param_nonzero_after totals in the native per-step trace are cumulative gradient accumulator observations, not unique parameter counts; they must not be interpreted as distinct weights.

**Integrity:** each of the two native runs emitted exactly 100 records (96 original gradient case records across 4 arms, seal, identity check, finite-difference probe, completion seal), exited 0, and passed their own SHA256 verification; copies were byte-compared against mirrored Plexpool. audit.py independently verifies census, pinned source hashes, frozen TRAIN split, all 24 true-target cases, native stage monotonicity, final no-promotion seals and observed first dead edge. The compact saved-only JSON is in evidence/fulltrain-gradient-audit.json; raw native JSONL and checksums are on fast NVMe and mirrored Plexpool. The audit does not recompute native BPTT or optimizer mathematical derivatives.

**Next native falsifier:** add read-only counters for picked k, positive support, dp values, centered deltas and shifts on the original 24 TRAIN cases. Test whether a single selected source, equal read/copy gradients or hard-integer floor projection leads to zero dz. Do not change score-gradient mathematics until verified with original exact-kernel parity and negative controls. Do not promote model or claim learned relationship binding.

## AR027f.1 exact native centering counterfactual (same frozen cases)

A subsequent read-only native trace counted the selected read groups, singleton groups, uniformity of all selected dp values, and cases with nonzero dp but zero centered dz. It retained the exact model, tokenizer, original 24 TRAIN cases and unchanged native backward computation. Both runs exited 0, produced 100 JSONL receipts and passed SHA256 and mirrored-copy verification.

| Actual native per-step selected-score group counts | ring1 | ring7 |
| --- | ---: | ---: |
| Groups evaluated | 780 | 780 |
| Singleton selected groups | 403 | 338 |
| Groups with any nonzero dp | 24 | 24 |
| Groups with uniform dp | 775 | **780** |
| Groups with nonzero dp and zero dz | 19 | **24** |
| Groups with nonuniform dp yet zero dz | 0 | 0 |
| Nonzero centered dz entries | **10** | **0** |

**Resolved root mechanism within the observed gradient calculation:** All 780 ring7 selected-entry dp groups have uniform values, so their mean-subtracted dz is identically zero. Ring1 has five nonuniform groups producing ten nonzero dz entries. The earlier possibility that singleton top-k was uniquely responsible is refuted by this particular 24-case sample: ring7 has fewer singleton groups than ring1 (338 vs 403), yet every group has uniform dp. This is the exact observed mechanism, not an explanation of why the upstream readout produces uniform dp under ring7. The latter remains a separate causal research question. Do not change the sparsemax derivative or introduce fake gradients to force this branch to learn.

Saved-only counter audit: evidence/centering-mechanism.json. Raw native receipts live on fast NVMe and mirrored Plexpool under ar027f1-centering-ring1 / ring7. No inference change, source oracle or promoted model.
