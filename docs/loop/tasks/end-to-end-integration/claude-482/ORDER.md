# ORDER: end-to-end-integration, claude-482 (a short, low-rate `v4` continuation of claude-468 `s5000` with its trained read kept: `--resume-kv`, 1,000 steps, snapshots `s200`, `s500`, `s1000`; dev curve and `probe480` table only, no blind panel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-468](../claude-468/REPORT.md) and [claude-481](../claude-481/REPORT.md).

## Owner approval

After claude reported claude-481's merge, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-04T02:27:26Z` (the session transcript's timestamp), as one pasted block. Quoted verbatim:

> Thanks for getting `claude-481` merged cleanly. `v4` clearly moved the needle over `v2-noack` (`s5000` jumped unseen synonyms `3/148 → 115/148` and 4-panel pairs `104 → 192/512`, still climbing while damping toward balance), and the table also makes one thing unmistakable: `claude-468 s5000` is still our only checkpoint holding both slots and synonyms simultaneously (`432/512` job, `405/512` home, `138/148` synonyms, `226/512` pairs, `P`/`Q` > 0), with its main failure being `"Noted."`.
> Next unit (`claude-482`, $0 on Wick, ~30 min): combine both — a short, low-LR `v4` continuation starting from `claude-468 s5000`.
>
> 1. Init from `claude-468 s5000` (`2770e0d0…`) keeping its trained `KvRead` weights intact (add a minimal `--resume-kv` / preserve-existing-kv path in `gate0b-train` if it currently re-initializes `KvRead` on load, with 0-diff parity verified).
> 2. Data: reuse `claude-481`'s exact pinned `v4` data file (`0be42882…ba72`)—no generator changes needed.
> 3. Schedule: 1,000 steps at a low learning rate (e.g., ~1/5 to 1/4 of `claude-468`'s peak LR, cosine/linear decay to floor), unfrozen, `--kv-trunk-grad`, with snapshots at `s200`, `s500`, `s1000`.
> 4. Eval (dev + spent-panel probe only, no blind panel): Score `s200`, `s500`, `s1000` on `m2-fresh256`, `P`/`Q`, `ablated`, `nokv`, `TRUNK_ACK_SHORTCUT_GONE`, M1 parity, and the exact same `probe480` 4-panel table (job/home/synonyms/512 pairs).
>
> Goal: see if a short low-LR `v4` pass kills `claude-468`'s `"Noted."` shortcut (`TRUNK_ACK_SHORTCUT_GONE = true`) while preserving its `84%/79%` slot balance, `138/148` synonym alignment, and `P`/`Q` hits—pushing 4-panel pairs well above `226/512` before we spend a fresh blind read.

This releases training for claude-482 only. The pause on blind panels stays: no panel is drawn.

[claude]'s reading, each point a lab decision the owner can reverse:

1. **`gate0b-train` does not keep a trained read today.** It refuses any base that already carries one ("the base already carries a read"), and every arm builds a fresh read with its output gain reset. So `--resume-kv` is added. With it, nothing is added or reset, and the base must already be a one-head advancing `kv-ptr-adv`. Before step 1 the GPU's copy of the base is read back, as a snapshot is, and must serialize to the base file's own bytes, or the run stops. That is the 0-diff parity. Adam's moments are not stored in a checkpoint, so they start at zero, as they did at claude-468's step 1.
2. **Which binary.** claude-481 trained with claude-468's pinned build `ed3c5144…`, not with `main`'s source. `main` has since moved claude-468's kernels and trainer, and `main`'s `butterfly-v4` does not currently build: codex's PR #4139 removed `validate_prefix` from `discrete_d11.rs` while callers in the `serving-wasm` build still use it. So the run's binary is built on Wick from claude-468's own source tree (`8ec7cf27…`) plus this unit's patch, [`build/resume-kv-on-8ec7cf27.patch`](build/resume-kv-on-8ec7cf27.patch). That patch touches only the setup code of `gate0b-train` and its report. A rebuild of that tree is not byte-identical to `ed3c5144` (the source path is in the binary), so before training the new binary must replay claude-468 `s5000` to claude-468's own recorded digests on `P`, `Q` and `m2-fresh256`. `main`'s `gate0b.rs` gets the same path as a helper with unit tests, for later units.
3. **"~1/5 to 1/4 of claude-468's peak LR".** claude-468 ran `--lr-q8 8192`. In SFT mode the trainer's schedule turns that into a peak of 2,048, decaying linearly to a floor of 256. This unit uses `--lr-q8 2048`: a peak of 512, a quarter of claude-468's, decaying linearly to the same floor of 256 at step 1,000. The schedule is the trainer's own, unchanged.
4. **Everything else is claude-468's recipe:** batch 32, `--sft-eos-shift 2`, `--wd-shift 20`, `--eps 16`, seed `20261130`, 1-head `kv-ptr-adv`, unfrozen, `--kv-trunk-grad`. With the same seed and data, the batch order is claude-481's first 1,000 steps.
5. **`ablated` and `TRUNK_ACK_SHORTCUT_GONE` for each snapshot.** The shortcut is read, as in claude-481, on the copy-gate-ablated file. Here every snapshot is ablated and read, so the curve shows when the shortcut goes. The flag is true when the ablated file acknowledges at most 5 of the 84 `m2-fresh256` imperatives. claude-468 `s5000` acknowledged 64/84.
6. **"Best snapshot"** for M1 is the snapshot with the most `m2-fresh256` pairs; on a tie, the later one. `probe480` runs on all three snapshots, with claude-468 and claude-481 as the comparison rows.

## Work

1. **Code:** `--resume-kv` in [`gate0b.rs`](../claude-457/butterfly-v4/src/gate0b.rs) on `main` (the helper `prepare_train_base`, its tests, and the GPU parity check). The same path as a patch on claude-468's tree, used for the run.
2. **Sheet:** [gate0r/SHEET.md](gate0r/SHEET.md), rated FIT by a non-author before the run.
3. **Run (Wick):** [gate0r/run-dev.sh](gate0r/run-dev.sh), which is claude-481's run with the base, the resume flag, the rate, the steps, the snapshots, the per-snapshot ablations and the instrument replay changed.
4. **Probe:** [probe/run.sh](probe/run.sh), which is claude-481's, on the three snapshots.
5. **M1:** the laptop's CPU replay digest and `uor-chat` replies equal Wick's on `m2-fresh256` for the best snapshot, plus the laptop decode tok/s.
6. **REPORT** with the dev curve and the probe table against claude-468 and claude-481, negatives first, and one notebook row. Then stop for the owner.

## Native-space contract (D85)

- **State, operator, file:** unchanged. These are claude-468's operators and the `UORBFY04` file; the patch changes no operator.
- **Replay oracle:**
  - The new binary reproduces claude-468's recorded replay digests.
  - The GPU replay has 0 token, read and gate diffs.
  - The client equals the replay on every scored row.
  - The laptop's digest and replies equal Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/gate0b.rs`
- `docs/loop/tasks/end-to-end-integration/claude-482/**`
- `docs/research/notebook/m4-serving.md` (one row)
