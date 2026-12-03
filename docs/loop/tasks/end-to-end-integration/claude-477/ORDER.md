# ORDER: end-to-end-integration, claude-477 (`gate0f-data --mix v2-noack`: claude-468's v2 with only `ack` replaced by `recall`; `kv-ptr-adv` retrained from `f0` with claude-468's recipe and binary; development curve only, no blind panel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-468](../claude-468/REPORT.md), [claude-469](../claude-469/REPORT.md), [claude-470](../claude-470/REPORT.md) and [claude-476](../claude-476/REPORT.md).

## Owner approval

After claude reported claude-476's blind result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-03T05:23:50Z` (the session transcript's timestamp), as one pasted block. Quoted verbatim:

> Thanks for getting `claude-476` merged cleanly. I checked `gate0f_data.rs` directly, so we can skip the time-word count: `v3` gives all 20 slots (including `home`) the exact same frames (`1/6` question frames have `"now"`, `0/9` requests do), so `v3`'s job questions aren't time-word heavy.
> Looking at `claude-469` vs. `claude-473` and `claude-476`, the real regression is clear:
>
> * `claude-468` (`v2`, unfrozen, 1-head) hit 51/128 blind with `role_swapped = 28` and 108/108 (100%) on every non-ack job wording—including `"What line of work am I in?"` (no time word, 20/20), `"occupation"` (20/20), and `"trade"` (20/20). It missed 52/128 by 1 pair because 55 rows hit `"Noted."` acknowledgements.
> * Both `--freeze-below 4` + `v3` runs (`claude-471` and `claude-474`) collapsed to `15/128` and `22/128` blind with `role_swapped` exploding to `98` and `86`.
> * We never tested the 1-variable fix to `claude-468`: `v2` minus `ack`, unfrozen.
>
> Next unit (`claude-477`, $0 on Wick):
>
> 1. Add `--mix v2-noack` to `gate0f_data.rs` (keeping `v1`, `v2`, `v3` byte-identical): identical to `v2` (`SLOTS`, `SLOT_QUESTIONS`, `SLOT_REQUESTS`, and all fail-closed checks unchanged), with only `ack` removed from `KINDS_V2` (replaced by `recall`, verified `ack_turns == 0`).
> 2. Train from `f0` using `claude-468`'s exact winning recipe: 1-head `kv-ptr-adv`, unfrozen (no `--freeze-below`), `--kv-trunk-grad`, 5,000 steps, with dev snapshots at `s2000`, `s3500`, `s5000` on `m2-fresh256` plus `P`/`Q` and `ablated`/`nokv` controls.
> 3. Keep 0-diff GPU↔CPU↔M1 parity. Do not draw a blind panel until we review the dev curve—we want to confirm `v2-noack` holds near `claude-468`'s `105/128` dev pairs with `0` acknowledgements before spending the blind read.

[claude]'s reading:
- "exact winning recipe" means claude-468's command line and claude-468's own CUDA binary (`ed3c5144…bca16`, still on Wick on its pin), so the trainer, replay and ablation code are held fixed and the data file is the only change. The client is claude-468's `uor-chat` (`21323895…30c5`).
- "dev snapshots at `s2000`, `s3500`, `s5000`" means `--snapshot-at 2000,3500` plus the final file, as in claude-468.
- "holds near 105/128 with 0 acknowledgements" is the owner's call on the curve. This unit reports the numbers against claude-468's and states a pre-set reading (SHEET §4); it draws no panel and proposes no M2 card.
- One fact for the owner's reading of the history, from claude-470's REPORT: v3 was also trained **unfrozen** from `f0` with this recipe (claude-470) and made 44/128 dev pairs. v3 changed two things at once (no `ack`, and the uniform nouns and frames); `v2-noack` changes only the first.

## What [claude] checked before this ORDER

- **Unit number:** claude-477 had no folder, branch or PR, and no folder on Wick.
- **The generator change** (`--mix v2-noack`) is built and tested on the laptop (the build takes `crates/uor-r4-integer` from `6f670c82`, as claude-474's did, because `main`'s does not compile). With it:
  - v1, v2 and v3 reproduce `473efa7b…ff50`, `d438b71c…d9fd` and `03987e05…9561` byte for byte;
  - `v2-noack` is `0a3fdf87…65fe`: 7,125 dialogs (ack 0, recall 1,125, the rest as v2), 0 acknowledgement turns (v2: 578); after a user turn ending in `.`, 1,606 answers and 0 acknowledgements (v2: 1,622 and 578);
  - its 2,400 passages and its first 2,415 dialogs are byte-identical to v2's. After v2's first `ack` position the random stream moves on, so later recall dialogs draw other values and wordings from the same tables.
- **Wick:** the GPU was free (4 MiB used, no process); `f0`, the tokenizer, the `m2-fresh256` pins, claude-466's `nokv` and claude-468's two binaries are on their pins.

## Work

1. **Code:** `--mix v2-noack` in [`gate0f_data.rs`](../claude-457/butterfly-v4/src/gate0f_data.rs): v2 in every table and check; `KINDS_V2_NOACK` is `KINDS_V2` with its one `ack` replaced by `recall`; the generator refuses a `v2-noack` file with any acknowledgement turn. Two tests, one with a negative gate.
2. **Sheet:** [gate0p/SHEET.md](gate0p/SHEET.md), rated FIT by a non-author before the run.
3. **Run (Wick):** [gate0p/run-dev.sh](gate0p/run-dev.sh): train from `f0` for 5,000 steps with snapshots at 2,000 and 3,500; ablate the final file; score s2000, s3500, s5000, ablated and `nokv` on P, Q and `m2-fresh256` through the replay (`--gpu`) and the client; the per-wording table.
4. **M1:** the laptop's CPU replay digest and `uor-chat` replies equal Wick's on `m2-fresh256`, and the laptop decode tok/s.
5. **REPORT** with the dev curve against claude-468's, negatives first; one notebook row. Then stop for the owner: no panel is drawn.

## Native-space contract (D85)

- **State, operator, file:** unchanged (claude-468's binary and `UORBFY04` file).
- **Replay oracle:** 0 token, read and gate diffs on the GPU replay; client equals replay on every scored row; the laptop digest and replies equal Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/gate0f_data.rs`
- `docs/loop/tasks/end-to-end-integration/claude-477/**`
- `docs/research/notebook/m4-serving.md` (one row)
