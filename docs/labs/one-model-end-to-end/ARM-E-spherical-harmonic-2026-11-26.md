## The operator, in the causal form only

A spherical-harmonic transform over the whole window is a *global* linear operator: position `t` reads
`t+k`. That is the label leakage that invalidated the banded screen (D3: 5.889 in-window, and an 8.72
after the transform leaked the answer), so the SH operator is built from past lags only.

The filter is the zonal kernel — the addition theorem, which is what an SH filter reduces to when every
coefficient of a degree shares one gain:

    K(gamma) = sum_l g_l * (2l+1)/(4 pi) * P_l(cos gamma)   ==   sum_m Y_lm(s) Y_lm(t)

with `gamma` the angular distance between the two positions. A test asserts that identity against the
`basis()` rows themselves (max error 2e-3 at 512 points), so the filter is the spherical-harmonic one
and not a lookalike.

Causality is then structural: the sequence reads lags `1, 2, 4, ... < n`, each weighted by `K` at the
angular offset that lag stands for (`gamma = 2 pi lag / n`), times a recency decay `exp(-lag/n)`.
Weights are normalised to `sum |w| = 1`, so the filter cannot change the stream's scale.

    y_t = x_t + alpha * scale_t * unit( sum_{k: 2^k < n} w_k * unit(x)_{t - 2^k} )

- **Cost** one shifted add per scale: `O(n log n)`, 9 scales at n = 512.
- **No matmul.** Candle's `cumsum` is a dense triangular `matmul` with a `triu` matrix, so the prefix-scan
  form of the same filter is *not* admissible here; the dyadic form is.
- **Per-layer cost** nothing learned; the degree gains are the fixed `1/(l+1)` bank. This is a test of
  whether a long-range *geometric* signal helps at all, not of a learnable router.

### Tests that make it admissible

| test | what it fixes |
|---|---|
| `the_zonal_kernel_is_the_addition_theorem` | the filter is genuinely SH (checked against `basis()`) |
| `the_legendre_recurrence_matches_the_closed_forms` | P0..P3 exact |
| `the_dyadic_filter_uses_only_past_lags_and_is_normalised` | lags are dyadic, `>= 1`, `< n`, `sum |w| = 1` |
| `the_spherical_harmonic_mix_never_reads_ahead` | a change at a **middle** token moves no earlier position; it does move exactly `t + 1, t + 2, t + 4, t + 8, t + 16` |
| `the_causal_sh_mix_is_the_weighted_sum_of_past_positions` | tensor path == the filter written out on the host |

The first attempt was the whole-window version, and it would have produced the same class of false
positive as D3. It was not run.

## The panel had to be fixed first (five more sites)

The DEV panel was pinned at 192 in five places beyond the four already fixed: three transform paths in
`hamilton_sheet`, `admission_dev_panel`, and `scored_panel_loss`/`batch_loss` in `spiralcore_fbs_sheet`.
The forward's diagnostic named each one by refusing `batch 16 x time 192` with `1536 ids`.

`--context 96` is the regression test: it could only pass once every panel path followed the chunk's own
width. The startup line now prints both lengths, and the pod run reads:

    TRAIN n 512, DEV windows 136 at n 512

## The run

Width 384, 12,288 steps, seed 1, **3,072 tokens a step** in every arm: **37.7 M tokens each**, which is
the historical budget exactly (8,192 steps x 24 windows x 192 positions). The first launch used 8,192
steps, which at batch 6 x 512 is only 25.2 M and would have compared mid-training points; it was
stopped after five minutes and restarted at the matched budget. Same corpus slice, same DEV panel (136
windows at n = 512). The three arms separate "no mixing" from "short-range
mixing" from "long-range geometric mixing":

| arm | flag | what it isolates |
|---|---|---|
| A `ctl` | `--harmonic-mix 0` | the recurrence and MLP alone |
| B `short8` | `--harmonic-taps 8` | 8-tap causal box filter (the earlier draw, now at n = 512) |
| C `sh4` | `--harmonic-sh 4` | dyadic 1..256 lags, zonal SH weights |

The comparison the last three rounds could not make: at n = 192 no panel contained a lag past 128, so a
long-range operator had nothing long-range to use.

## Results, two seeds

| arm | seed 1 | seed 2 | mean | vs control | vs `short8` |
|---|---|---|---|---|---|
| A `ctl` | 6.094 | 6.112 | 6.103 | - | - |
| B `short8` | 5.929 | 5.966 | 5.948 | **-0.156** | - |
| C `sh4` | 5.910 | 5.923 | 5.917 | **-0.186** | **-0.031** |

Both seeds put B and C ahead of the control from step 1,024 onward, and both put C ahead of B
(-0.019, -0.043). The two comparisons are not equally strong:

- **Mixing helps at n = 512: replicated.** -0.156 and -0.186 across two seeds against a 0.02-0.05 noise
  floor. The same 8-tap filter was a *draw* at n = 192 (5.997 vs 5.957), so the benefit appears exactly
  where the window is long enough for a mixer to carry something the recurrence cannot.
- **The SH long-range filter is ahead of the short one, but not yet outside the noise.**
  -0.031 mean, negative in both seeds, and it wins top-1 and top-8 by 12-72 % while the bits nearly tie.
  A sign that is consistent across seeds plus a large ranking-metric gap is worth a third seed or a
  learnable degree bank; it is not a win to claim on bits alone.

### What this says, and what it does not

- **Openings (4/49 -> 17-20/49) are not evidence for long-range lags.** The jump appears in *both*
  mixing arms, and the 8-tap box cannot see past lag 7. Mixing raises general quality; openings follow.
- **Not comparable across runs.** The n = 512 control (6.10) is worse than the n = 192 control (~6.01):
  a longer window is a harder fitting problem at a fixed token budget. Only the three arms above are
  comparable to each other.
- **tokens/s is not controlled.** `ctl` and `short8` shared the two GPUs; `sh4` ran alone.

## Why n = 1,024 failed on a 32 GB card, and what it was not

The first n = 1,024 launch died with `out of memory` right after the startup line. The harmonic operator
was not the cause and neither was the model: training at `6 x 1,024` runs in ~3 GB.

The cause was the panel **loss** pass:

- `scored_panel_loss` chunked 16 **windows** rather than 16 *positions*: 8,192 positions a forward at
  n = 512, 16,384 at n = 1,024;
- that pass runs **with autograd** (unlike the eval passes), so the whole 6-layer graph was retained;
- measured peak: **32,012 MiB**, the card to the megabyte.

An opt-in trace (`UOR_EVAL_TRACE=1`) named it: `panel-d11 done` printed, then nothing until the allocator
failed inside `panel_loss_d11`. The fix bounds every panel forward by positions
(`SHEET_EVAL_BATCH * SHEET_CONTEXT` = 3,072), as the other panel paths already did, and chunks the
readout at 4,096 rows because its cost is `rows x vocab`. The full 89-window panel at n = 1,024 then ran
to completion; training sits at ~6 GB and the eval spike at ~21.5 GB.

**The general lesson.** Spherical mixing removed the `n^2` *mixing* term — that is real and tested. It
does not remove the *readout*, which still compares every scored row against all 8,192 vocabulary
vectors: a dense angular nearest-neighbour whose memory is `rows x vocab`. At a wide panel that readout,
not the harmonic operator, is the bottleneck. A geometric readout (hierarchical/codebook addressing) is
a separate piece of work, not something the SH mixer inherits.


## The readout in the same mathematics

The time mixer's kernel is the degree-`l` zonal kernel on `S^2`, i.e. the Legendre polynomial
`P_l(cos gamma)`. The vocabulary side lives on `S^(d-1)`, and the same object there is the Gegenbauer
polynomial `C_l^{(d-2)/2}(u . v)`. Since `C_l^{(1/2)} = P_l`, the mixer is the `d = 3` case of one
function. That is now one implementation with one gains vector (`sh_mix::zonal_normalised`), and a test
pins `zonal_from_dot(dot, 3, gains) == zonal(acos(dot), gains)` to 1e-10.

### The failure that had to be fixed first

Applying the kernel directly to the 384-dimensional table is wrong, and the test caught it: after the
addition theorem's own normalisation the kernel is `C_l(x)/C_l(1) -> x^l`, and the table's cosines sit
near zero, so every degree past the first contributes about `x^2 ~ 0.0025`. The "spherical" readout
would have been cosine similarity wearing a costume. The fix is to evaluate the kernel where its degree
structure still has range: **`d = 8`, on the same two 8D port blocks the writer's addressing already
uses**.

So the split is:

| stage | function | why |
|---|---|---|
| cell membership | e-means partition of the table | a cell should hold its angular neighbours |
| cell address | zonal kernel, `d = 8`, ports | shares the mixer's recurrence and degree bank |
| ranking of the 512 candidates | mean-L1 (unchanged) | the metric the model was trained under; parity holds |

`--writer-cells identity|geometric|all` and `--writer-address ports|centroids|kernel` select the
stages; `all` scores the whole vocabulary and is the exact reference the index approximates.

### e-means instead of Lloyd

e-means (Meta FAIR, 2026) is the same objective with mini-batch EMA updates. Measured on this shape
(8,192 x 384 -> 256 cells), 8 passes:

| optimiser | inertia | wall time |
|---|---|---|
| Lloyd | 2.44244 | 2.210 s |
| e-means | **1.97964** | 2.216 s |

19 % lower inertia for the same time, so it is adopted for the partition. The paper's 10-45x is a
GPU/10^6-10^10-point result and does not appear at 8k points; the gain here is partition quality, not
speed. Batch and step come from the paper's scaling laws (B = 1,024, alpha = 0.456 at this shape).

## The readout: what the numbers actually measure

Three findings, each checked against the code rather than inferred.

**1. The headline metric never touches the reader.** `PointObjective::Nearest` "decodes as the whole
table's nearest token, not the writer's pick", and `nearest_scores` scans all 8,192 rows. Three readout
arms with different partitions returned *identical* dense numbers (bits 6.9904, dense top-1 5,503) — the
same model, three readers. Training is dense for this objective too.

**2. The reader is a serving-only stage, and it discards most answers.** On that one model, over the same
52,074 rows:

| reader | served top-1 | dense top-1 | served/dense | writer loss |
|---|---|---|---|---|
| identity cells + ports (historical) | 907 | 5,503 | 16.5 % | 2.615 |
| e-means cells + centroids | 762 | 5,503 | 13.8 % | 2.000 |
| e-means cells + SH kernel (d = 8) | 381 | 5,503 | **6.9 %** | 2.009 |

So a better partition lowers the loss but not the top-1, and the shared kernel is **twice as bad** as
plain centroid addressing for this job. "One mathematics on both sides" is elegant and, as an
*addressing* function at d = 8, wrong.

**3. The exact-reference endpoint is still blocked.** Keeping all 256 cells (and the `all` mode) fails
in the reader with a single allocation the size of the card, and it fails at **one window**, so it scales
with the 8,192-candidate inventory rather than with rows. Three contributing causes were found and fixed
on the way (row bound, graph retention, selection loop), plus a genuine bug at one window
(`gather only supports contiguous tensors` in the all-cells path). The remaining allocation is not in the
candidate construction (bounded at ~134 MB) and is the next thing to instrument, per tensor, in
`candidates_unchunked` / `margin_rows`.

Until that lands, the split between "the 512-candidate budget" and "the reader's own path" is **not**
known, and should not be guessed.

### Where this leaves the readout

The measured fact is that the served path loses about five of every six top-1 answers the model has. The
cheapest correct fix is therefore not a better index but **serving densely** — 8,192 x 384 = 3.1 M
multiply-adds per token — with the cell index kept only as an accelerator whose recall is measured. That
is a serving decision for the owner, not a training one.
