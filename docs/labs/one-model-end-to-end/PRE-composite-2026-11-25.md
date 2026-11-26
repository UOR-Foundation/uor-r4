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
