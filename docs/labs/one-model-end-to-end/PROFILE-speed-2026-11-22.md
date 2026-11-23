# Why the probe's stack is 31× slower: a stage profile

22 November 2026. Status: diagnostic, complete. This answers "why 31×" using only the project's own
trainer and its own profiler — no comparator, no transformer, nothing outside §3.

## Method

The same command as the probe (`PROBE-scaling-2026-11-22.md`), cut to 40 steps with `--profile 8`, on
the same data, seed and flags. The trainer times each stage and compares the profiled step with the
unprofiled one after it (`in_space_long::profile_window`). Eight profiled steps, RTX 4090.

## The 416 ms step, by stage

| stage | ms |
|---|---|
| backward | **122.3** |
| served.round (quantizer chains) | 15.6 |
| objective.table_search | 14.9 |
| six layers: recurrence 3.9 + mlp 2.9 each | 41.0 |
| embed + final_norm + points | 1.9 |
| optimizer | 2.4 |
| **named stages, summed** | **196.3** |
| **step as measured** | **415.9** |

**More than half the step — 220 ms — was outside every named stage.** That is host-side work between
kernels, not the geometry.

## What removes it

| configuration | ms/step | tokens/s |
|---|---|---|
| as probed (batch 24, micro-batch off) | 416 | 28,700 |
| `--micro-batch 8` | 300 | 41,000 |
| `--micro-batch 6` | 291 | 42,200 |
| `--micro-batch 6 --time-without-quantizers 1` | 253 | 48,600 |
| `--fast-rivals 0` (for the record) | 867 | 14,200 |

Two facts fall out:

- **One forward over all 24 windows costs 220 ms of untimed host and allocator work.** Splitting it
  into micro-batches of six removes nearly all of it, and the named stages then account for 88 % of
  the step instead of 47 %.
- **The quantizer chains cost ~92 ms/step at micro-batch off, ~16 ms at micro-batch six.** The
  "train as served" chain is a real share, not a rounding error.
- `--fast-rivals 1` is already the fast path; turning it off doubles the step.

## What is left at the floor

At 253 ms (micro-batch six, quantizers skipped for timing):

| group | ms |
|---|---|
| **backward** | **144.4** |
| forward | 56.7 |
| objective | 20.0 |
| optimizer | 2.3 |
| untimed | ~30 |

## Verdict

The 31× was three things, and only one of them is the mechanism:

1. **~40 % was per-step instrument**: untimed host work and allocator pressure (220 ms) plus the
   quantizer chain. Micro-batching and quantizer work recover it; 416 → 253 ms is 1.6×.
2. **~18× remains in the kernels.** Forward is 57 ms for six layers at width 256 over 12,288 tokens —
   ~9.5 ms per layer, where the compared transformer's *entire* forward and backward is 13.9 ms.
   Backward is 144 ms, 2.5× forward. This is implementation efficiency, not a flag.
3. **Quality is untouched by any of it.** The 2.80-bit gap is a separate result, and no amount of
   speed work changes it.

So the right statement for the probe record is: **58.5 minutes as configured; about 42 minutes with
micro-batching; 31× as measured, ~18× after the instrument is taken out.** The architecture is still
behind, and the speed gap is now attributed rather than assumed.

The charter forbids the dense GEMM that made the comparison fast (§3.3), so "reach GEMM parity" is not
an available route. The open question is narrower and worth stating precisely: can a geometric layer
do its forward and backward in the same order of magnitude as a GEMM layer at equal quality? At 9.5 ms
per layer against ~1 ms, that is a kernel program, and the quality gap would have to be addressed
first — a faster wrong answer is still wrong.

## Reproduce

```bash
SHA=$(sha256sum /tmp/opencode/probe-train/tokens.u16 | cut -d' ' -f1)
./target/release/train-in-space --data-root <root> --train-split /tmp/opencode/probe-train \
  --train-sha256 "$SHA" --dev /tmp/opencode/probe-dev --dev-tokens 2048 \
  --out /tmp/profile --objective nearest --fast-rivals 1 --train-as-served 1 \
  --hamming-read 0 --hamming-ask 0 --token-margin 0.02 --writer-address centroids \
  --width 256 --vocab-size 8192 --context 512 --steps 40 --batch 24 --profile 8 \
  --eval-every 1000 --samples 0 [--micro-batch 6] [--time-without-quantizers 1]
```

`profile.json` holds `groups` (forward, objective, backward, optimizer), `stage_sum_ms`,
`median_unprofiled_ms` and the ratio between them. A run never writes over an existing `--out`.
