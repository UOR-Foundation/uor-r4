# Exact repeated forward prefixes in 4411 TRAIN

Both TRAIN tapes execute **28,748 causal lane transitions per epoch** across 24 four-history updates. Counting a nonempty input prefix once within its update leaves **12,861 distinct transitions**, with **15,887 repeated executions (55.26%)**. At 32 epochs that is 508,384 repeated executions out of 919,936 per fitted arm. Each article has 348–1,156 repeats. These are counts of native forward transitions represented by equal original-ID histories at the same parameter state. No runtime speedup was measured.

| Per epoch | Aligned | Exchanged |
| --- | ---: | ---: |
| Executed forward lane transitions | 28,748 | 28,748 |
| Distinct within-update prefixes | 12,861 | 12,861 |
| Duplicate lane transitions | 15,887 | 15,887 |
| Sum of the longest actual lane in each update | 7,284 | 7,287 |
| Padded transition slots skipped by the kernel | 388 | 400 |
| Supervised readout events | 654 | 654 |
| Supervised readout events at shared prefixes | 0 | 0 |

The [fitter](../../fitter/src/main.rs) packs four arrays using the article's maximum lane length as the stride. It passes actual lane lengths and reserves activation workspace over the maximum across batches. The pinned CUDA backend launches one block per lane. In `bfy_v4_batch_fwd_bwd_kernel`, the forward and backward loops use the lane's own `batch_lens[b_idx]-1` and the terminal EOS remains a target. Prefix reuse leaves the longest dependent token chain unchanged in every update. The current four blocks can overlap, and a shared-prefix fork could add synchronization or workspace traffic. Neither the sum of lane work nor the longest-lane count measures GPU elapsed time. See the pinned backend `cuda_backend.rs` lines 367–443 and kernel `butterfly_kernels_v4.cu` lines 1131–1174, 1191–1206, 1250–1321 and 1490–1517. [Build source identities](../../../codex-4409/fitter/build.rs)

The [fitter](../../fitter/src/device.rs) zeros the flat gradient and all per-lane carry and shift-history states before every update. BOS zeroes carry and prevents shift-mix from reaching earlier activations. The kernel zeros per-lane carry and shift adjoints before reverse traversal and cuts both at BOS. Each block reads one shared set of weights and updates its own causal state. Batch lane order does not change those states. `mask[t+1]` controls the target readout, loss and derivative work after the causal transition. All 15,887 repeats are at masked prefill transitions on each tape. The 654 supervised readouts all have distinct within-update prefixes. Branches can still propagate different adjoints into the same earlier state, and the integer backward path rounds and clamps each lane's contributions. The optimizer changes weights after each article update, so repeats across articles or epochs are outside this count. See kernel lines 1397–1506, 1856–1863 and 1895–1907.

The checker authenticates the two released TRAIN tapes and joins the exchanged labels to the same prompts. An exact trie and an independent sum of adjacent longest common prefixes after lexicographic sort agree on every article. The controls cover duplicates, an exact strict-prefix lane, diverging continuations, lane permutation, and changes in supervision on identical inputs. Two host reruns reproduced the [aggregate](aggregate.json) byte for byte. No held inputs, GPU work, timings or training-path changes were involved.

```sh
stage=/mnt/plexpool/uor-r4-corpus/runs/codex-4411-recurrent.zh5StPOb
cargo test --locked --offline --manifest-path Cargo.toml
cargo run --release --locked --offline --manifest-path Cargo.toml -- \
  "$stage/train-v1/aligned.jsonl" "$stage/train-v1/exchanged.jsonl"
```

## [codex] Time and board power on the owned Wick RTX 4090

[codex] On an observed 2,522-second training interval per fit, write processed 902,946 causal lane transitions (358/s) and query processed 900,552 (357/s). That is 8.12 and 8.09 supervised answer IDs/s, including EOS. The samples cover completed steps 6 through 759 and 8 through 759 respectively. Rates count updates after the first sample through the last sample; both fits subsequently completed all 768 updates. Neither interval includes ordinary generation or parity checking. [Observed rates](observed-rates.json)

[codex] Each interval has 85 NVIDIA board-power samples about 30 seconds apart. Trapezoidal integration gives approximately 58.2 Wh for write and 60.3 Wh for query during the measured intervals, with average board draws of 83.1 and 86.1 W. Maximum sampled device memory use was 812 MiB on each fit. These are sampled GPU measurements. Host power, peak allocation between samples, cooling load and electricity charges were unmeasured. The jobs incurred zero rental charges. A second integration from the original clock fields reproduced the two energy estimates. The private telemetry snapshot and step-ledger bindings are preserved in Wick stage `observed-train-rate.UBP7j9V8`, member-manifest SHA-256 `b2269926d58cbb3779728fcf9aa8875cb7042fb55f2b73f93b7da58eba3340f1`.
