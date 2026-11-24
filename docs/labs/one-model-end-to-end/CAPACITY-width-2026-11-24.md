# Width: the first lever that moves the rank

24 November 2026. Status: positive, below the registered bar but beyond noise at every checkpoint.

## Result

Width 256 → 384, everything else fixed (8 rivals, `SHEET_KEPT_CELLS` 16, batch 24, micro-batch six,
context 512, 8,192 steps, seed 1, same data and dev panel).

| step | width 256 | width 384 | delta |
|---|---|---|---|
| 2,048 | 6.910 | **6.544** | -0.366 |
| 4,096 | 6.563 | **6.339** | -0.224 |
| 6,144 | 6.406 | **6.200** | -0.206 |
| 8,192 | 6.219 | **5.985** | -0.234 |

`nearest` hits 59,031 → 65,107 (+10%), writer top-1 36,651 → 49,635 (+35%), admitted 50,478 → 64,027.
Cost: 42 k → 31 k tokens/s (-26 %).

The registered bar was 0.3 bits; the result is 0.234. So it is **short of the bar but above the 0.155
noise floor at every checkpoint**, and it is the only lever of the five tried that moves `rank_bits` in
the same direction at every evaluation.

## What it means

The gap is partly **capacity of the vector table**, not schedule, signal or admission. Five levers have
now been separated:

| lever | effect on rank bits |
|---|---|
| training steps (8k → 16k) | -0.12, plateau |
| negative width (8 → 32 rivals) | -0.085, draw |
| negative weighting (listwise) | -0.036, draw |
| admission capacity (8 → 16 cells) | 0.000 |
| **table width (256 → 384)** | **-0.234, every checkpoint** |

## Next

1. Width 512 at the same steps, through the same harness, against this 384 reading. If the trend holds
   (~0.2 per step of width) the curve reaches ~5.75.
2. Speed is now the constraint on scale: 31 k tokens/s at 384, less at 512. Exploring width past 512
   needs the kernels — the parallel reductions and the scan — which were deferred precisely until the
   learning question pointed somewhere. It points there now.
3. The addressing unit (`/18` quantization, address band) stays queued behind width: it changes the
   same table, so one at a time.

## Caveat

One seed, one size, one corpus. The effect is consistent across four checkpoints, which is stronger than
a single endpoint, but it is not yet a scaling law. The 512 run and a second seed are what turn it into
one.
