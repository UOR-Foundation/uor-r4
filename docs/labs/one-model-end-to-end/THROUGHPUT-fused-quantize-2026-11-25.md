# Throughput, first step: fused quantization, 1.31x, no code

25 November 2026. Part of unit 2 (target 2x at width 256), taken from configuration before any kernel
rewrite because it needs no code and the profile named the cost.

## Result

40 steps, `--profile 8`, width 256, batch 24:

| configuration | ms/step | vs baseline | tokens/s |
|---|---|---|---|
| micro 6 (baseline) | 291.0 | 1.00x | 42 k |
| micro 12 | 312.8 | 0.93x | 39 k |
| **micro 6 + `--fused-quantize 1`** | **222.1** | **1.31x** | **55 k** |
| micro 12 + `--fused-quantize 1` | 216.8 | 1.34x | 57 k |

Micro-batching to 12 is *worse* at fixed quantization (memory pressure), so the gain is the fused
quantizer alone; 12 on top adds a further 2 %.

## Correctness

2,048 steps at the baseline recipe with `--fused-quantize 1`: bits **6.9301** against the baseline's
**6.910** (+0.020, inside the 0.05 tolerance), loss 0.02042 against 0.02033, and 457 s against ~596 s
for the run. Training parity is not required; the learning curve is unchanged within noise, which is the
rule the plan set.

## What it does not do

Unit 2 asked for 2x. This delivers 1.31x; the remaining ~1.5x is in the backward pass (145.9 ms of the
291), which still needs the kernel work. But every run from here on -- seeds, width at context 256,
longer runs -- now costs 24 % less, so `--fused-quantize 1` should be the default in all comparisons.

## Recommended default

All future runs: `--micro-batch 6 --fused-quantize 1`. Re-profile after each kernel rewrite against the
222 ms floor, not the 291 ms one.
