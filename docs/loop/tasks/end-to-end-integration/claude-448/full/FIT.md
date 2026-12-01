# Test fitness review: six arms at full `TRAIN` (`claude-448`, second run)

- **Reviewers:** fresh-context `[claude]` review subagents, one new agent per review. Each saw the files, the charter text quoted to it and the exact commit; none saw the plan. A fresh-context subagent counts as non-author (CHARTER §4.5).
- **Date:** 2026-11-29 (UTC).

## Reviews

| Review | Commit reviewed | Verdict | What it found |
|---|---|---|---|
| Code: trainer change and launch script | trainer at `db2d7c5fe541d4395a96c0d6186e80e5ffa5b431`, launch script draft | `VERDICT: PASS` | Four low findings. Three applied in `b657ced479af8f813493c36f6369de95a99f1970` and in the script: a failed stage save is reported and the run goes on; a failed band-off prefix seals what exists and ends on the failure line; the seal refuses an empty file list. One answered: the default table has no host test, and the band-off prefix pins it on the real model and data. |
| Sheet, and sheet against script | `769ba08aa7ca983bbd4cf9077554f9a3838bac46` | `SCRIPT VERDICT: PASS`, **`TEST FITNESS: FIT`** | No major finding. Five minor wording points, listed below and applied in the next commit. |

## The five minor points and what was done

1. **Help and hurt were not symmetric.** A fall in replies read as "no measurable difference", and one pair could be both. Applied with the reviewer's wording: replies decide first in both directions, and the loss numbers are read only when replies are equal.
2. **The file-size bar named no field.** Applied: a table row names `config.artifact_bytes`, and rule (b) reads "below `50,000,000` bytes".
3. **An arm could be carried forward under (e), which unlocks nothing.** Applied with the reviewer's sentence: such an arm is the reference for X-ray work only and is not a base model.
4. **Ties inside one letter were broken on raw replies.** Applied: the tie is broken on replies minus the larger of the arm's two controls.
5. **"Depth `8`" named a pair that changes two settings.** Applied: the row is now "Memory moved into depth (`L=8`, `sk=8`; two settings change together)".

No decision rule, threshold, arm or budget changed after the verdict. `SHEET.md` at the reviewed commit: `9b58820c10f255158e5cc0d0ae6ec3e666fa025e9b558e3d5dd6cf22278cf84f`. With the five edits and the fitness line set: `150744ec8822da6d746d4b4da0d5fe21a160de678310296021e1ea74b9f3a9b5`.

## One script line changed after the verdict

- **What failed.** The first launch (29 Nov 04:17 UTC) ended in one second on every pod, before any build: the script looked for the trainer crate beside itself, and the crate is one folder up. No arm started and no reading exists from it.
- **The fix.** `CRATE_DIR` now points one folder up and the script stops with a `FATAL` line if `Cargo.toml` is not there. The shared block otherwise still equals the pilot's script line for line. `full/dispatch.sh` with the fix: `4dd3c2f6df951e4606a9277583dd4e50211df117af0e4e72aa02df3dfde83e4c`.
- **Why neither check saw it.** The sheet review was told to skip the shared block as already reviewed, and the stubbed cases did not run the build step. The fix's test is the relaunch itself: the build, the host tests and both gates run on every pod before any arm.

## Test the launch script carries

Seven stubbed cases, run on Wick (CPU only, bash 5.3) with a stand-in trainer:

| Case | Exit | What happened |
|---|---:|---|
| Prefix prints the wrong line | `1` | GPU 0 arm stopped, GPU 1 arm never started, `3` files sealed, no process left |
| Prefix prints the control's lines | `0` | both arms ran, `14` files sealed |
| One arm fails | `1` | the other arm finished |
| Unknown arm name | `1` | refused before training |
| Prefix exits early | `1` | ended on the failure line |
| The same arm on both GPUs | `1` | refused before training |
| One GPU only | `0` | the one arm ran |

## Audited files (SHA-256 at the reviewed commit)

- `9b58820c10f255158e5cc0d0ae6ec3e666fa025e9b558e3d5dd6cf22278cf84f`  `docs/loop/tasks/end-to-end-integration/claude-448/full/SHEET.md`
- `1db57f464ae80b7dde22d21a205f4b8a5fc5f10c4a20f8a39220cb4bb8fcf4dd`  `docs/loop/tasks/end-to-end-integration/claude-448/full/dispatch.sh`
- `e8298ddee35d5099db1584865b0fcd00059aae423d2ead9287ed8433b8dc2892`  `docs/loop/tasks/end-to-end-integration/claude-448/ORDER.md`
- `c3955e1139478640fb0c26b6d9157c64b64e12ba2b2ab62f533b390037d5f411`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/main.rs`
- `d70083a123196660229b8652b2399ef82832e163cfb4dcf670c25298a34ee201`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/cuda_backend.rs`
- `d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/butterfly_kernels_v4.cu`
- `d7e63a3598929f008eceb3fbf61a0aa470f83aa0f918ac801d00c95cd33ad3f8`  `docs/loop/tasks/end-to-end-integration/claude-448/evidence/initbench_d1024_l10_h8sk8.json`

## What the sheet reviewer checked

- **Numbers.** Every control number against the committed `antigravity-7` report (`best_stage` `3`; `2,037,447`; `2,213,205`; `0` replies; half-width `20,297`; the stage 1 to stage 2 gain `102,331`), the `1,900,000` and `2,150,000` thresholds and the five Gate 1 bars against the `antigravity-7` sheet, `452` against `4,529` for "a tenth", `+0.306`, `1,205` tokens/s and `20,819,012` B, `1,388` tokens/s, and the band-off prefix's two expected strings.
- **Fields.** All fifteen report and bench keys the sheet names are written by the trainer; the table switch defaults to the control's table.
- **Rules.** (a) to (e) are ordered and exhaustive; an arm with no report is (a); replies that do not beat `no_memory` fall to (d) or (e); four of five bars falls to (c), (d) or (e); a best stage in pretraining is handled; the carry-forward rule always picks one arm, and the all-(a) case is stated.
- **Framing.** The expected outcome is stated before the run; (d) is labelled a proxy; the sealed split is never opened or copied.
- **Script against sheet.** The six-arm table, the shared flags, batch `170`, the band-off prefix (batch `192`, `200M + 50M`, band code `0`, fail-closed), one stage-save folder per arm, the receipts and the `20`-run parity statement all agree.
