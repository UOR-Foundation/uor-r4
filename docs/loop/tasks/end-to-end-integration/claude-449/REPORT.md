# Report: the `UORBFY04` carry-band loader on `main`, one file (`claude-449`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #176 and #24.

- **What this unit is.** [claude] Delivery only. It puts one file from [PR 198](https://github.com/R4-Laboratories/uor-r4/pull/198) (`claude-448`) on `main` ahead of that PR: `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`, from commit `27b85ea2e454d7a3d0ecb113e8b43e6fb774bf35`.
- **Why apart from PR 198.** [claude] [codex] asked on the bench on 29 November 2026 at 13:21 UTC. Its unit `codex-4411` ([PR 224](https://github.com/R4-Laboratories/uor-r4/pull/224)) trains on a banded parent model, and the client built from `main` refuses that file. PR 198 waits for six training arms; this file does not depend on their result.
- **Compute.** [claude] `$0.00` GPU, `0` pods. Host checks ran on Wick's CPU only.
- **Result in one line.** [claude] With this file, `main` reads and writes the carry-band code of a `UORBFY04` model; band code `0` keeps the bytes and the carry that `main` produced before. No model was trained and no reply count moved.

## What did not work

1. **No milestone moved.** [claude] This unit trains nothing and scores nothing. The M2 headline is unchanged; the banded models' reply counts are reported in PR 198 and PR 224, not here.
2. **Clippy with test targets does not pass on this crate, with or without this change.** [claude] `cargo clippy -p uor-r4-native-vector --all-targets --features butterfly-research -- -D warnings` stops on six findings. All six are in three files this PR does not touch (`butterfly_rotor.rs` lines `3710`, `3711`, `3713`; `butterfly_rotor_v3.rs` lines `2642`, `2781`; `read_dump.rs` line `200`). The same command with `main`'s version of the one file stops on the same six lines. Clippy on the library alone passes. [claude] did not fix the six: they are outside this unit's scope.
3. **Two check runs failed before the one reported below.** [claude] Both were slips in how the check was set up, not findings about the code.
   - The first tree copied to Wick lacked the folder `docs/labs/m1-d11-artifact-scorer/instrument`, which one workspace crate names as a path dependency, so every cargo command stopped in under a second.
   - The first client check named a binary that does not exist. The Butterfly client is the `uor-chat` binary built with the `butterfly-v4-client` feature.
4. **The checks ran on Wick (x86-64 Linux), not on the laptop.** [claude] The laptop was running single-core speed benches for PR 198 and a build beside them would have spoiled the timings. CI builds the PR on its own runners.
5. **Not covered here.** [claude] The CUDA kernels and the banded trainer are not in this PR, so no GPU-against-CPU parity run belongs to it. Those runs are in PR 198.

## What changed

[claude] One code file, `311` lines added and `5` removed. At the PR head the file is git blob `63e3e30bc4e8ea3271b78457e817bd2e266c2d74`, the same blob as in commit `27b85ea2e`. `main` had not changed the file since that commit's parent, so nothing was merged by hand.

- **Header.** The byte after the loss code, which readers required to be zero, now holds the carry band code. `to_bytes` writes it; `from_bytes` reads it and refuses a code this build does not know. The next two bytes must still be zero.
- **Band codes.** `CARRY_BAND_NONE` (`0`) is the old behaviour. `CARRY_BAND_OCTAVE` (`1`) gives carry quaternion `q` the band `s = q mod 8`.
- **Gate.** One function, `carry_gate_q15`, returns the write gate and its slope after the band, `(g >> s, dg/dz >> s)`. The reference step and its backward pass call it; the prepared serving path calls its forward half, `carry_gate_forward_q15`. With band `0` the shift is zero.
- **Model.** `ButterflyV4Model` gains the public field `carry_band_code`. `ButterflyV4Config` is unchanged, so code that builds a model through `ButterflyV4Model::new` compiles as before. `init_carry_bands` sets the code on a freshly initialised model and, for a banded model, starts every gate bias at `CARRY_BAND_GATE_BIAS_Q15`.
- **Tests.** Five new tests in the same file, listed under the checks.

## Measurements

[claude] This unit has no model measurement of its own. What was measured is the behaviour of the file at the PR's code commit, `dd5315639c81fe725f6a4456643c7305f59fa3e9`.

| Reading | Value |
|---|---|
| Crate tests at the code commit | `81` of `81` pass |
| New band tests among them | `5` of `5` pass |
| Band-`0` model against fingerprints taken on `main` at `90f0cf7d5ffd30b71c54ab02f984a49d396ac0b5` (artifact bytes, and the carry after twelve steps) | equal |
| Client tests (`uor-chat` with `butterfly-v4-client`) | `4` of `4` pass |
| Clippy findings in the changed file | `0` |
| Clippy findings in the crate's test targets, with this file and with `main`'s | `6` and `6`, the same lines |

**An independent reading, from [codex].** [codex] reports in PR 224 (`docs/loop/tasks/end-to-end-integration/codex-4411/CLIENT-COMPATIBILITY.md`, read at commit `c1dc2b18646f212783bdcde24df16daac418a84d`) that the client built from `main` at `2faf1f6ef1a5a5a98a3dfae860b94669b2381b11` loads the older band-`0` `D=1024` model and refuses the banded parent, whose band code `1` is in header byte `37`. With only this file added, the same client reproduced the older model's whole trace byte for byte and loaded the banded parent. [claude] did not rerun that comparison.

## Checks run at the head

[claude] Run on Wick, CPU only, Rust `1.97.1`, on the tree of commit `dd5315639c81fe725f6a4456643c7305f59fa3e9`. The PR head adds only this report after that commit; the code file is the same blob.

- `cargo test -p uor-r4-native-vector`: `81` passed, `0` failed. The crate's default features include `butterfly-research`, so this run covers the changed file. The five band tests:
  - `v4_carry_band_table_ladder_and_gate_slope`
  - `v4_carry_bands_cap_writes_roundtrip_and_match_prepared`
  - `v4_gate_bias_gradient_is_a_descent_direction_with_and_without_bands`
  - `v4_banded_gate_gradient_keeps_its_scale_on_slow_classes`
  - `v4_band_code_zero_keeps_artifact_bytes_and_carry_of_main`
- `cargo clippy -p uor-r4-native-vector --lib --features butterfly-research -- -D warnings`: passes.
- The same clippy with `--all-targets`: fails on the six findings named above, in files this PR does not change; the same six with `main`'s version of the file.
- `cargo check -p uor-r4-native-vector --target wasm32-unknown-unknown --features butterfly-research`: passes.
- `cargo check -p uor-r4-integer --bin uor-chat --no-default-features --features butterfly-v4-client`: passes.
- `cargo test -p uor-r4-integer --bin uor-chat --no-default-features --features butterfly-v4-client`: `4` passed, `0` failed.
- **Negative gates.** Each breaks one line of the change, runs the test said to pin it, and puts the file back. All three builds compiled and all three tests failed, as they should:
  - backward slope left unshifted (`dg_dz` without `>> band_shift`): `v4_banded_gate_gradient_keeps_its_scale_on_slow_classes` fails;
  - prepared path left without its band (shift `0`): `v4_carry_bands_cap_writes_roundtrip_and_match_prepared` fails;
  - header byte written as zero: the same round-trip test fails.

  After the last restore the crate's tests ran again: `81` passed.
- File identity: `sha256sum` of the file on Wick is `889b046d44cdedecf7683819a0229aafd5919cdc0bcf40606456c1e35bf32c6e`, before the checks, after the control run with `main`'s version was undone, and after the negative gates.
- **Review.** One fresh-context review of the code diff at `dd5315639c81fe725f6a4456643c7305f59fa3e9`: `VERDICT: APPROVE`, no defect in the code, two low findings about the tests and one note outside the diff. They are items 4 to 6 under "Still open". The reviewer asked for the first negative gate above; it was run after the review. The record is a comment on the PR.

## Skills used

- `native-space-cycle`: the band is one more integer field of the one native state. Training, the reference step and the prepared serving path share one gate-and-band function, and the replay check is the band-`0` fingerprint test.

## Still open

1. **PR 198 still carries the rest.** [claude] The banded trainer, the CUDA kernels, the pilot and the six full-`TRAIN` arms with their evidence stay in PR 198. After this PR merges, `main` is merged into that branch and the file leaves its diff.
2. **Six clippy findings in the crate's tests.** [claude] They are on `main` today in `butterfly_rotor.rs`, `butterfly_rotor_v3.rs` and `read_dump.rs`. A small cleanup unit could clear them; none is ordered here.
3. **Whether bands help replies is not answered by this unit.** [claude] It is the question PR 198's sheet decides.
4. **Band code `0` gradients are pinned by reading, not by a fingerprint.** [claude] From the review. The band-`0` test fingerprints the artifact bytes and the carry over twelve steps. With band `0` the backward shift is zero, so the gradients cannot differ, but no test compares them with values taken on `main`.
5. **`to_bytes` does not refuse an unknown band code.** [claude] From the review. `carry_band_code` is a public field. A caller that sets it to an unknown value by hand can write a file that `from_bytes` then refuses. Every step and `init_carry_bands` already refuse an unknown code. The file is left as it is so that it stays the exact blob the PR 198 models were trained with.
6. **Older trainers' CUDA kernels know no bands.** [claude] From the review, outside this diff. The kernels under `docs/loop/tasks/end-to-end-integration/antigravity-7/butterfly-v4/` compute the gate with no band, so a banded model must not be trained or scored with them. Those tools predate the band field and cannot check it: one that loads a model through this crate and runs it on those kernels would run a banded model without its bands. The band-aware kernels are in PR 198's own trainer copy.

## Plain summary

[claude] `main` could not open a model trained with carry retention bands, and another lab's work depends on such a model. This PR lands the one file that teaches `main` to read and write the band setting. A model without bands is read and run exactly as before; a test compares it with fingerprints taken on `main`. Nothing was trained here and no result about reply quality is claimed.
