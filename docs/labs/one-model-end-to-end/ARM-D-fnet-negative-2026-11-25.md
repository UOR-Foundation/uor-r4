# Arm D, first form: a clear negative, and why it is probably the injection

25 November 2026.

## Result

Width 384, 8,192 steps, micro-batch six, fused quantize, `--harmonic-mix 1`, FNet mixing after every
layer's recurrence:

| arm | seed 1 | seed 2 | tokens/s |
|---|---|---|---|
| A: no mixing | 5.985 | 6.037 | 31 k |
| D: `fnet_mix` as a raw residual | **9.233** | **8.213** | 24 k |

2-3 bits worse, and the two seeds disagree by a whole bit. That is not a null (within 0.05); it is
damage, and the seed spread says the training became unstable.

## The likely cause: magnitude, not the transform

`fnet_mix` returns the real part of the transform divided by sqrt(n). For a constant input the DC bin
is `n * mean / sqrt(n) = sqrt(n) * mean`, so the injected vector is O(sqrt(n)) times the stream's own
mean, and its other bins are of the same order. It was added straight into a residual stream that then
passes through `q16` (the served 2^-16 grid) and a quaternion recurrence whose whole purpose is a
bounded, decaying state. A global O(sqrt(n)) injection per layer would swamp exactly that.

FNet does not inject it that way: its spectral sublayer sits behind layer normalisation and is followed
by the feed-forward block, so the transform's output is normalised before it reaches the residual.

So the transform has not been tested; the injection has, and the injection is wrong.

## The one retry, bounded

Same arm, two changes:

1. normalise the input to the mix (RMS) and normalise the mixed output before adding it;
2. a learned-free scale `alpha = 0.1` on the residual, so the mix starts as a perturbation rather than
   a replacement.

Pass: >= 0.15 better than 6.011 on two seeds (<= 5.86). Fail: anything else, and then the FNet / Hyena /
S4 review is the next unit -- what those architectures do that this injection does not.

Cost of the retry: ~80 min for two seeds on one pod, about $2.
