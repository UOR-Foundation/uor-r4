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

## Results

_Filled when the three arms finish; the arms run sequentially on one RTX 5090 (32 GB)._
