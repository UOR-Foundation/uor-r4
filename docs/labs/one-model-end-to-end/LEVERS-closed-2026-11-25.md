# Every recipe lever is now closed

25 November 2026. The last config lever, depth, is measured and negative.

| lever | effect on `rank_bits` | verdict |
|---|---|---|
| steps 8k -> 16k | -0.12, plateau | closed |
| steps 8k -> 24k (2 epochs) | -0.03 | closed: not data-starved |
| negative width (8 -> 32) | -0.085 | draw |
| negative weighting (listwise) | -0.036 | draw |
| admission cells (8 -> 16) | 0.000 on rank | admission only |
| **table width (256 -> 384)** | **-0.197 (2 seeds)** | **live, hard-capped** |
| addressing (token/sign/collapse) | degenerate / neutral / decays | draw, band-gated |
| **depth (6 -> 8 layers)** | **+0.067 (worse)** | **closed** |

Baselines: 256 = 6.208 (2 seeds), 384 = 6.011 (2 seeds), noise 0.02-0.05. Control transformer 3.404.

## What this means

- The gap does not live in the schedule, the signal, the readout plumbing, the addressing, the data
  volume, or the depth.
- The one lever that moved it is the **table's width**, and it is capped at 384 by 24 GB: 512 OOMs at
  context 512 and at 256, batch 24 and 12.
- Fused quantization gives 1.31x throughput for free (291 -> 222 ms), which does not change bits.

## The three honest next steps

1. **Hardware.** Width is the only demonstrated lever; 512-640 needs a 32-48 GB card. This is a
   purchase decision, not an experiment.
2. **Representation.** How the vector table is built and read, not how wide it is. No flag exposes it;
   it is design work with no obvious first step yet.
3. **Kernels.** Throughput only (backward 145.9 ms of 222). Buys experiments, not bits.

Recommendation: hardware decision first, because it is the only path that extends a lever with a
replicated effect; representation second, as the research line that does not need a new card to start
thinking about.
