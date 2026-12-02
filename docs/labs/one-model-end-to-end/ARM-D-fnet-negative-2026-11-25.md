
## Retry, normalised: still negative

`fnet_delta(x, 0.1)` — input normalised by RMS, spectrum normalised, added as 10 % of the stream's own
scale — width 384, 8,192 steps, two seeds:

| arm | seed 1 | seed 2 | mean | tokens/s |
|---|---|---|---|---|
| A: no mixing | 5.985 | 6.037 | 6.011 | 31 k |
| D1: raw spectrum as residual | 9.233 | 8.213 | 8.72 | 24 k |
| D2: normalised, alpha 0.1 | 6.633 | 6.614 | **6.624** | 27 k |

0.61 bits worse than no mixing, with a 0.019 seed spread: a consistent, real cost, not instability. The
normalisation fixed the damage (8.72 -> 6.62) but not the sign.

## What FNet / Hyena / S4 do that this does not

The review the owner asked for, in one paragraph each:

- **FNet** puts its Fourier sublayer *in place of* attention, behind layer norm, followed by the
  feed-forward block, inside a model whose context otherwise has no carrier. It also transforms 2-D
  (sequence x hidden), not the time axis alone.
- **Hyena** uses *learned, input-dependent* long convolutions with gating: the filter is produced from
  the input, and FFT convolution makes it O(n log n). The cost is in the filter, not the transform.
- **S4 / S4D** are structured state-space models; their recurrence is diagonal plus low-rank and is
  trained with a HiPPO initialisation. Our quaternion decay is already a diagonal state-space model,
  which is the closest of the three to what the stack does.

The common thread: none of them adds a *fixed* global mix into a stream that already carries state.
Either the transform replaces a missing carrier (FNet), or the filter is learned and content-dependent
(Hyena), or the state is structured and trained (S4). D2 is the one variant none of them use: a fixed
transform added to an existing carrier.

## Next arm

D3, Hyena's shape rather than FNet's: the per-frequency gains of `harmonic_mix` become parameters
(2 x 192 x 384 complex, ~147 k, initialised to 1) and the residual is `alpha * mix(x, gains)` with the
gains learned. That is the smallest step from FNet to Hyena and reuses the module already tested.

Pass: >= 0.15 better than 6.011 on two seeds. Fail: the mixing line closes and the capacity line (width,
then experts) is the only one left standing.

## D3 screen: a 1.02-bit gain that is leakage, not mixing

Band screens at 2,048 steps, width 256, control 6.910:

| K (frequencies passed at 1.0) | bits |
|---|---|
| 16 | 6.449 |
| 64 | **5.889** |

A 1.02-bit gain at K=64 — far larger than width's 0.197 — is the size that deserves suspicion before
celebration. `the_banded_mix_is_not_causal` confirms it: changing the last token of a window moves the
output at position 0, because the transform is global over the window. For a next-token objective that
is label leakage: position t reads tokens after t.

So D3's screen is invalid as a quality result. It does show that the *filtered* form trains, unlike the
raw-spectrum form, but it cannot be read as a gain.

## The correct form: causal convolution with a carry

Hyena and S4 are causal because their filter is a convolution with past context only. To test mixing
fairly, replace the global transform with the same filter applied causally: per chunk of `B` positions,
transform `[tail of length L, chunk]`, multiply by the filter, take the valid part, and carry the tail to
the next chunk. That is O(n log n) with a fixed `L`, causal by construction, and it has the same
learnable-filter shape D3 was for.

Acceptance for the causal form: the same `the_banded_mix_is_not_causal` test inverted (changing a later
token must not move an earlier output), then the K screen again, then the 8,192-step, two-seed comparison.

## The causal screen: a real gain, and it costs 1.14x

Causal convolution (box taps, normalised on both sides, alpha 0.1), 2,048 steps, width 256, control
6.910, with causality proved by `the_causal_convolution_never_reads_ahead`:

| taps | bits at 2,048 | tokens/s | vs control |
|---|---|---|---|
| 8 | **6.455** | 48.6 k | **-0.455** |
| 16 | 6.571 | 38.0 k | -0.339 |
| none | 6.910 | 42 k | — |

So local causal mixing helps, and 8 taps is better than 16 at this step budget: the shorter filter pays
for itself. Unlike the transform forms — raw (8.72), normalised (6.62), and the leaking band (5.889) —
this is causal, costs 1.14x rather than 1.44-1.95x, and still gains.

Next: 8 taps at width 384, 8,192 steps, two seeds, against 6.011. If it holds, mixing is the second real
lever after width, and the two should be combined (384 + taps, then 512 + taps) before any further scale
work.

## Causal mixing at 8,192: the early gain decays to nothing

Same panel for both arms (a regenerated 2% BOS-aligned tail, 2,588 dev windows), width 384, 8,192
steps, seed 1:

| arm | bits at 4,096 | bits at 8,192 | tokens/s |
|---|---|---|---|
| control, no mixing | — | **5.957** | 42.5 k |
| causal, 8 box taps | — | 5.997 | 37.3 k |

The 2,048-step screen showed -0.455 bits. At 8,192 the same arm is +0.04 — inside noise, at 1.14x the
cost. The lead did not survive training.

## The pattern this completes

Three auxiliary operators have now been measured to the endpoint:

| operator | early | endpoint | verdict |
|---|---|---|---|
| admission `collapse` | -0.314 at 2,048 | +0.025 | draw |
| causal taps | -0.455 at 2,048 | +0.04 | draw |
| **width 384 -> 512** | -0.14 at 4,096 | **-0.242 at 8,192** | **real** |

Auxiliary operators accelerate early training and converge to the same plateau. Width changes the
plateau itself. That is the most useful distinction of the whole sequence: the stack's endpoint is set by
capacity, not by how the context is mixed or admitted.

So the mixing line closes. What remains is capacity — width (real, capped at 512 on 32 GB) and the
untested routed-experts form, which is the only route to more capacity without a bigger card.
