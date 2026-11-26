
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
