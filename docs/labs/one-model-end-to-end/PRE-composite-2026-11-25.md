# Pre-registration: arm E, dense butterflies plus exact retrieval

25 November 2026. The two channels are complementary by construction, which is the reason to test them
together rather than choose: harmonic mixing is dense and O(n log n); exact retrieval is sparse and O(k)
over the earlier windows. A transformer has both halves inside attention (mixing and lookup). This arm
gives each half its own, cheaper mechanism.

## Per layer

    h  <-  h + Mix(h) + alpha * Read(h)

- **Mix** = `harmonic_mix::HarmonicFilter` along the time axis: forward butterfly, one learned complex
  gain per frequency, inverse butterfly. No host selection, no scores, O(n log n).
- **Read** = one of the exact retrievals, selected by flag:
  - `prime` — `PrimeIndex::rank(at, k)` over earlier windows, shared multiset mass, transport by the
    existing frame roots;
  - `flock` — the existing ternary-tree read, K <= 8, host-side selection (expensive, arm B).
- `alpha` is a learned ternary dial, so the read can be switched off by learning if it does not help.

## Arms, one budget (6.3 M, width 384, ctx 512, 8,192 steps, two seeds)

| arm | mixing | retrieval | cost |
|---|---|---|---|
| A | recurrence only | none | measured 6.011 |
| B | recurrence | flock | running |
| D | butterflies | none | to build |
| **E** | **butterflies** | **prime-gcd** | to build |
| E' | butterflies | flock | only if B and D both pay |

## Thresholds, set in advance

- **D pays** if it is >= 0.15 better than A (6.011) on two seeds. The butterfly is dense mixing with no
  learned attention, so 0.15 is the honest floor for "it does something".
- **E pays** if it beats the better of D and C by >= 0.10. That is the claim that the two channels are
  complementary rather than redundant.
- **Kill E** if it is within 0.05 of D alone: then the exact read adds nothing once the transform is
  there, and the architecture is one channel, not two.
- Cost per arm: 2 seeds x 8,192 steps; at 42 k tokens/s ~40 min per arm on one 5090.

## Why this ordering

D is cheap to evaluate (no host selection) and its core already passes six tests. If the transform alone
beats the recurrence-only baseline, the composite has a floor to build on. If D alone does nothing, E
cannot be interpreted, and the honest next step is the FNet/Hyena/S4 review the owner asked for — what
those architectures did that this butterfly does not.

## Arm B, stopped before its first reading

Flock ran for ~40 minutes of wall time and never reached the 4,096-step evaluation: its selection is
host-side (per `flock-read.md`), so the read turns a 42 k tokens/s trainer into one far below that, and
4096 steps would not have arrived inside the lease.

That is a result about the mechanism, not about quality: **at this scale the Flock read cannot be
evaluated cheaply enough to iterate on.** It also decides the composite's shape: arm E uses the prime
index for retrieval (a sparse map scan, no host round-trip), and E' (butterflies + flock) is out of
reach until the read has a device-side form.

Candle has no FFT (`third_party/candle-core` has no fft op), so arm D needs a butterfly kernel in
`cuda_stack.cu` plus its launch: the next code unit.

## Why arm D needs a device-side butterfly: measured

`cargo run --release -p uor-r4-core --example harmonic_bench` mixes batch 24 x lanes 384 sequences of
512 points — one layer's worth for a width-384, context-512 model:

   9216 mixes of 512 points: 80.5 ms per training step (12.0 us each)
   step budget is 222 ms; a host mix is 36.3% of it

Per layer. Six layers would be ~483 ms on top of a 222 ms step, more than doubling it. So the host
reference is for validation only; arm D needs `harmonic_mix_fwd` / `_bwd` in `cuda_stack.cu`, with the
CPU `HarmonicFilter` as the oracle (same input, same gains, agree to 1e-6).
