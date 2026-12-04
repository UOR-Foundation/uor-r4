# ORDER: end-to-end-integration, claude-483 (a 200-step `v2-noack` continuation of claude-468 `s5000` with its trained read kept, at a flat rate of 256; dense snapshots `s25`–`s200`; dev curve, `probe480` table and the owner's bar only, no blind panel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-482](../claude-482/REPORT.md) and [claude-477](../claude-477/REPORT.md).

## Owner approval

After claude reported claude-482's result, Casey (owner) sent this message in the [claude] top session's chat at `2026-12-04T04:28:56Z` (the session transcript's timestamp), as one pasted block. Quoted verbatim:

> I read `claude-482/REPORT.md` from PR #4461—great result on `s200` jumping to 287/512 spent-panel pairs (avg 71.8/128) with `0/84` ablated acks and `105/128` dev pairs. The only two issues at `s200` are `v4` tipping `home` down (`405 → 333`, pushing spent `role_swapped` to `29.2%` vs. the `25%` bar) and `v4` lacking passages (`P`/`Q` = `0/0`).
> Once #4461 merges, please run one very fast follow-up (`claude-483`, $0 on Wick, ~5 min of training, zero code or data edits) to hit the sweet spot between step 0 and step 200 without `v4`'s home-drift:
> 1. Base & trainer: Exact `claude-482` `--resume-kv` binary (`56575a69…`) resuming from `claude-468 s5000` (`2770e0d0…`).
> 2. Data: Reuse `claude-477`'s already-pinned `v2-noack` file (`0a3fdf87…`)—it has `0` ack turns, keeps passages (`P`/`Q`), and doesn't pull `home` down like `v4`.
> 3. Schedule: 200 steps at half `claude-482`'s LR (`--lr-q8 1024`) with dense snapshots at `s25`, `s50`, `s100`, `s150`, `s200` (unfrozen, `--kv-trunk-grad`).
> 4. Eval (dev + `probe480` only, no blind panel): Score `s25`, `s50`, `s100`, `s150`, `s200` on `m2-fresh256`, `P`/`Q`, `ablated`, `nokv`, `TRUNK_ACK_SHORTCUT_GONE`, M1 parity on the best snapshot, and the `probe480` 4-panel table (specifically checking whether any snapshot clears job ≥ 384, home ≥ 384, synonyms ≥ 120, spent `role_swapped ≤ complete/4`, `TRUNK_ACK_SHORTCUT_GONE = true`, `P`/`Q` > 0, and spent pairs > 250/512).
> Report the curve and stop—if a snapshot hits all of those together, we'll draw the blind panel on it immediately.

This releases training for claude-483 only. The pause on blind panels stays: claude draws no panel.

[claude]'s reading, each point a lab decision the owner can reverse:

1. **Rate.** In SFT mode the trainer turns `--lr-q8 1024` into a peak of `max(1024 >> 2, 256) = 256` and a floor of `min(256, peak) = 256`. So the run is a flat 256 at every step:
   - half of claude-482's peak of 512, as the owner asks;
   - also claude-468's last rate.
   - The schedule is the trainer's own, unchanged.
2. **Everything else is claude-482's run:**
   - the same binary and base;
   - the same `--resume-kv` parity check and instrument replay;
   - batch 32, `--sft-eos-shift 2`, `--wd-shift 20`, `--eps 16`, seed `20261130`, 1-head `kv-ptr-adv`, unfrozen, `--kv-trunk-grad`.
   - No code and no data change. The scripts change only names, pins, steps and snapshots.
3. **The data check** is claude-477's own:
   - unit `claude-477`, mix `v2-noack`;
   - `v2_noack_ack_turns == 0`;
   - no `ack` dialog kind.
4. **The owner's bar.**
   - "`TRUNK_ACK_SHORTCUT_GONE = true`" is read together with `CONTROLS_ZERO`, as in claude-482, so a trunk that answers without its read cannot pass.
   - The job, home and synonym counts are `probe480`'s raw `q·c`, first entry.
   - "Spent pairs" and `role_swapped` / complete are `probe480`'s part 2 totals over claude-479's four spent panels.
   - `bar.sh` computes every part per snapshot.
5. **"Best snapshot":**
   - Among snapshots that clear the bar, the best has the most spent-panel pairs, then the most dev pairs, then is the later one.
   - If none clears it, the best has the most dev pairs, the later one on a tie, as in claude-482.
   - M1 runs on the best snapshot and on every snapshot that clears the bar, so no bar claim rests on an unchecked file.

## Work

1. **Sheet:** [gate0s/SHEET.md](gate0s/SHEET.md), rated FIT by a non-author before the run.
2. **Run (Wick):** [gate0s/run-dev.sh](gate0s/run-dev.sh), which is claude-482's run with the data, the rate, the steps and the snapshots changed.
3. **Probe:** [probe/run.sh](probe/run.sh), which is claude-482's, on five snapshots; then [probe/bar.sh](probe/bar.sh).
4. **M1:** the laptop's CPU replay digest and `uor-chat` replies equal Wick's on `m2-fresh256` for the snapshots named in reading 5.
5. **REPORT** with the curve, the probe table and the bar per snapshot, negatives first, and one notebook row. Then stop for the owner.

## Native-space contract (D85)

- **State, operator, file:** unchanged. These are claude-468's operators and the `UORBFY04` file, through claude-482's binary.
- **Replay oracle:**
  - The binary reproduces claude-468's recorded replay digests.
  - The GPU replay has 0 token, read and gate diffs.
  - The client equals the replay on every scored row.
  - The laptop's digest and replies equal Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-483/**`
- `docs/research/notebook/m4-serving.md` (one row)
