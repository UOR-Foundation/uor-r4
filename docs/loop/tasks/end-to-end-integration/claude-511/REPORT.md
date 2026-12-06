# REPORT: end-to-end-integration, claude-511 (workstream E: the 5 Dec CPU serve profile, put into the repo): **landed. On the Stage 2 snapshot at ctx 512, lifting butterflies take 73.9% of serve cycles and the kv_score line 4.58%. Main's serve speed went 652 → 1,044 → 1,498 → 1,632 tok/s, digest `b29b03cf…6286` throughout.**

This lands evidence that already existed. It runs no new measurement.

## What did not work, first

- **The exact perf command lines were not saved.** The `*.run.log` files keep the tool output and the `perf record` summary, but not the argv.
  - The ORDER of claude-496 describes the setup: `bench-cpu --context 512 --gen 128` on `stage4.uorbfy04`, Wick core 12, `perf record` with call graphs.
  - The build flags are in [build.sh](evidence/build.sh): line tables and frame pointers.
  - claude-500's [perf-main-self.txt](../claude-500/evidence/perf-main-self.txt) on main is a later profile whose command is recorded.
- **The GPU was busy during the profile.** [machine-state-end.txt](evidence/notes/machine-state-end.txt) shows Wick's 4090 at 100% under another job. The ORDER of claude-496 pins the CPU profile to one core; that pinning is not recorded here. Load average was 2.37.
- **The "74%" is a sum, not one symbol.** It adds three symbols: `PreparedButterflyV4::forward_inplace_with_norm` at 49.60%, `LiftingButterfly::forward_inplace` at 23.80% and `PreparedButterflyV4::forward_inplace` at 0.49%.
- **The "4.6%" is one source line, not one function.** It is `butterfly_kvread.rs:39`, the kv_score dot product inlined into `attn_step_serve`, at 4.58% in [perf-serve-ctx512.srcline.txt](evidence/notes/perf-serve-ctx512.srcline.txt). All of `attn_step_serve` is 6.47%.

## What changed

- Added `evidence/`: the text notes of the Wick `e-profile` session from 5 Dec, about 10:33–10:44 local time. The build was origin/main `a3d56802e` ([src.commit](evidence/src.commit)). No `perf.data` or binaries are included.
- Added this ORDER and REPORT. No code changes.

## Measurements

The snapshot is `stage4.uorbfy04` (sha `1e4b0e81…`, D=512, L=10, ReGLU 4, PKM 8×32, 10,298,625 params). Wick: Ryzen 9950X, one core.

**Serve bench at the profiled build** (generic x86-64; [bench-stage4-ctx*.json](evidence/notes/)):

| ctx | prefill | decode tok/s |
|---|---|---|
| 64 | 91 ms | 686 |
| 512 | 752 ms | 648 (median of 5) |
| 1,024 | 1,571 ms | 633 |

**Self time, serve ctx 512** ([generic](evidence/notes/perf-serve-ctx512.self.txt), [native](evidence/notes/perf-serve-native-ctx512.self.txt), [eval](evidence/notes/perf-eval.self.txt); flat tables above 0.1%. The generic profile has 23,673 samples):

| Symbol | Generic build | Native build (1,056 tok/s) | Eval (64 prompts) |
|---|---|---|---|
| `PreparedButterflyV4::forward_inplace_with_norm` | 49.60% | 35.58% | 49.27% |
| `LiftingButterfly::forward_inplace` | 23.80% | 43.91% | 24.44% |
| `ButterflyV4Prepared::step_greedy` | 14.85% | 10.46% | 15.48% |
| `butterfly_attn::attn_step_serve` (kv_score inlined) | 6.47% | 2.86% | 5.30% |
| `int_sqrt::u64` | 1.17% | 2.29% | 1.16% |
| `rmsnorm_forward_fast_q15` | 0.80% | 1.30% | 0.72% |
| `butterfly_kvread::kv_forward` | 0.54% | 0.40% | 0.56% |
| `PreparedButterflyV4::forward_inplace` | 0.49% | below 0.1% | 0.53% |
| **lifting butterflies, total (the first two rows plus `forward_inplace`; native leaves out its share below 0.1%)** | **73.9%** | **79.5%** | **74.2%** |

**Top source lines, generic serve** ([srcline](evidence/notes/perf-serve-ctx512.srcline.txt)):

| Line | Share |
|---|---|
| `num.rs:82` (inside `forward_inplace_with_norm`) | 11.46% |
| `butterfly_rotor_v4.rs:4136` | 6.89% |
| `butterfly_rotor_v4.rs:4138` | 6.72% |
| `butterfly_rotor_v4.rs:4134` | 6.51% |
| `butterfly_kvread.rs:39` (kv_score) | 4.58% |
| `butterfly_rotor.rs:223` and `:221` | 4.31% and 3.71% |

**Digest:** the eval `replay-digest --engine cpu` over 64 prompts and 35,968 positions gives `b29b03cfc285ad2faf2ad61b09e3fadde3498c77ceb92849ca152e76188de286` in every run: r1, r2, r3, under perf, and native ([eval-digest-*.json](evidence/notes/)).

**Serve speed since then** (Wick, one core, ctx 512, median of 5 interleaved A/B pairs; each REPORT is on main):

| Unit | Change | tok/s |
|---|---|---|
| claude-496 (E2) | runtime SIMD dispatch | 652 → 1,044 |
| claude-497 (E3) | prepared attention projections | 935 → 1,498, same-session baseline |
| claude-500 (E5) | 32-bit-lane shear | speed negative, not merged (profiled main at 1,596) |
| claude-501 (E6) | vectorizable attention-projection loop | 1,593 → 1,533, speed negative, not merged |
| claude-502 (E8) | norm guard | 1,596 → 1,632 |

The digest is `b29b03cf…6286` at every step, on Wick and on the M1.

## Checks run at the head

- I compared every figure in this REPORT with the file it cites: the symbol shares, the source-line shares, the bench JSON and logs, and the digest JSON.
- `ls evidence/notes/*.data` finds no files: no perf.data was committed. Call-graph symbol tables are cut to 400 lines; the flat `*.self.txt` tables carry every symbol share in the table above, and the source-line and caller tables are whole.

## Compute

None. This copies text from Wick (`~/work/claude/e-profile/notes`, 47.5 MB with the perf.data files; 364 KB without).

## Skills used

None.

## Still open

- The serve profile has not been redone on current main, after E2, E3 and E8. claude-500's profile at 1,596 tok/s is the newest one on main. On the native build, butterflies are 79.5% of cycles, so they remain the lever.

## Plain summary

The trunk plan quoted a speed profile of the model's CPU serving that was never saved in the repo. These are those notes, without the large binary files. Three-quarters of serving time goes to the butterfly rotations, and about 5% to the attention score. The serving speed has gone from 652 to 1,632 tokens per second since then, with identical answers throughout.
