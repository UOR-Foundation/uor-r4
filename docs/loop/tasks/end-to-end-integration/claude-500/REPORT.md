# REPORT: end-to-end-integration, claude-500 (workstream E, unit E5: trunk butterfly shear in 32-bit lanes): **SPEED NEGATIVE, NOT MERGED.** The 32-bit-lane shear is bit-identical to the 64-bit one on every input I tested, and the digest is unchanged. It is still slower on both machines: Wick serve decode 1,592 → 1,487 tok/s (0.93×, bar ≥ 1.10×), and M1 1,206 → 1,074 tok/s (0.89×). The code change is kept as a patch in [evidence/](evidence/e5-split-shear.patch.txt) and is not in this PR.

## What did not work, first

- **Wick: slower in every pair.** Over 5 interleaved pairs on core 12, main ran 1,585 / 1,596 / 1,598 / 1,591 / 1,592 and E5 ran 1,480 / 1,474 / 1,514 / 1,514 / 1,487. Prefill(512) medians went from 308 to 331 ms. Load was 3.7 and Tctl 66–69 °C throughout, a quiet session ([speed-ab.log](evidence/speed-ab.log)).
- **M1: slower in every pair** (3 interleaved pairs: 1,206 / 1,187 / 1,242 against 1,074 / 1,031 / 1,114; [m1-ab.log](evidence/m1-ab.log)). The pre-implementation red-team had predicted this. On aarch64 the 64-bit form already lowers to `smull` + `rshrn` (round, shift and narrow in one instruction), and the split takes about twice the instructions.
- **Classification: mechanism (this form of the shear), not instrument.**
  - The asm check shows the change did what it meant to. Main's v4 trunk has 36 `vpmuldq` and 33 `vpmovqd` narrows. E5's has 70 `vpmulld` and no `vpmovqd` (counts over the first 12 KB of the function; [asm-check.txt](evidence/asm-check.txt)).
  - So the 32-bit lanes were emitted and they are slower. Two `vpmulld` plus the split's shift, mask and add cost more on Zen 5 than one `vpmuldq` plus a narrow. Each pair's three shears are serially dependent, which also lengthens the latency chain per shear.
  - This closes the split form only. It does not close the idea of narrower shear arithmetic. One untested lead: NEON `sqrdmulh` on `alpha << 16` computes exactly `(alpha*b + 2^14) >> 15` with one corner (`alpha = -32768` with `b = i32::MIN`) to guard. It would need intrinsics, and the butterfly modules forbid `unsafe`.
- **Gate 4 (negative gate) was not run.** Its purpose is to show the identity test can fail before the code merges. The code does not merge, so I skipped it.
- **The M1 parts of gates 2 and 3 were not run** (the full suite and the digest on aarch64). Wick covers both. Once the speed gate failed on both machines, the code was not going to merge, so I stopped there. Only the identity test ran on the M1.
- **Gate 6 (`forbid(unsafe_code)`) does not apply**, since no code merges. The patch adds no `unsafe`. Both arms of the A/B were default release builds with empty `RUSTFLAGS` (`e5gates.sh` sets `RUSTFLAGS=` for each build; the binary hashes are in [shas.txt](evidence/shas.txt)).
- **Gate 1 had 37 edge `b` values, not the 64 the ORDER named.** After deduplication the edge list I wrote has 37 entries. They include every `bl = 0xFFFF` and sign-minimum case the red-team checked.

## What held

| Check | Result |
|---|---|
| Identity test: every `alpha: i16` × 37 edge `b`, plus 4,000,000 random full-range pairs | 6,424,832 pairs equal, on Wick ([wick-tests-digests.txt](evidence/wick-tests-digests.txt)) and the M1 ([m1-identity-test.txt](evidence/m1-identity-test.txt)) |
| Full `uor-r4-native-vector --features butterfly-research` suite with `UOR_R4_STAGE4` (Wick) | 157 passed, 0 failed; levels tested baseline, v3, v4; stage4 40,000 probes and 600 tokens `step == step_greedy` |
| `replay-digest` at forced baseline, v3, v4 and auto (Wick) | `b29b03cfc285ad2faf2ad61b09e3fadde3498c77ceb92849ca152e76188de286` at all four |
| `bench-cpu` replay_diffs | 0 in every run |

## Profile of main after E2 and E3 (input to this unit, and still the map for the next one)

Wick, core 12, `perf record` over `bench-cpu` on `stage4.uorbfy04` at 1,596 tok/s ([perf-main-self.txt](evidence/perf-main-self.txt)):

| Symbol | Self share |
|---|---|
| trunk `forward_inplace_with_norm_v4` | 45.6% |
| `attn_step_serve_v4::<PreparedAttn>` | 24.4% |
| `step_greedy_v4` (norms, ReGLU, PKM and head, inlined) | 13.7% |
| `LiftingButterfly::forward_inplace_v4` | 7.5% |
| `int_sqrt::u64` | 2.9% |

## Red-team of the ORDER (fresh-context reviewer, before implementation)

The verdict was GO with changes. The bit-identity proof survived, including `alpha = -32768`, `b = i32::MIN`. Its highest finding was that the M1 might regress with no bar to catch it. The measurement confirmed it. Its other requests were the asm check (done) and covering the beta shear too (all three shears were changed).

## Skills used

- `native-space-cycle` (read): a serving-only integer operator rewrite whose identity is exact for every input, so training and serving would stay bit-identical. No state, schema or training path changes.

## Still open

- The trunk remains 45.6% of serve time. Other ways to cut it:
  - process two token rows or two blocks per pass, to break the serial three-shear chain;
  - fuse stages 0–2 into one pass over registers;
  - `sqrdmulh` on aarch64, which needs a decision on `unsafe` in these modules.
- The second hotspot is the attention step (24.4%).

## Plain summary

I tried doing the model's most common arithmetic step in narrower numbers, so the processor could handle twice as many at once. The answers stayed exactly the same, but it ran 7% slower on Wick and 11% slower on the laptop, because the narrower form needs more steps than it saves. The change is not merged. The measurement and the profile it started from are kept for the next attempt.
