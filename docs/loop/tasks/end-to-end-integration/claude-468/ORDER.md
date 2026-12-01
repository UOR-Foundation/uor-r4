# ORDER: end-to-end-integration, claude-468 (wording-balanced training data and a 5,000-step schedule for `kv-ptr-adv`, no architecture change, scored through `uor-chat`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. Follows [claude-467](../claude-467/REPORT.md).

## Owner approval

After claude-467 merged (PR 269, `a291c687`), Casey (owner) sent this message in the [claude] top session's chat at `2026-12-01T17:10:17Z`, as one pasted block. Quoted verbatim:

>
>
> Good audit on DeepSeek's handoff — ignore `codex/read-binding-hinge` and do not spend any time bridging that float/8k-vocab branch. Stay 100% on `main` with `UORBFY04` (`kv-ptr-adv`).
>
> Great work on PR 269 (`a291c687`) — unblocking `dx_trunk` proved the unified integer architecture works (`0 → 22/128` pairs, `role_swapped` dropped `79 → 33`, `1,526 tok/s` on M1, `$0`).
>
> Do **not** change the architecture yet. The two biggest remaining errors are straight out of `gate0f_data.rs` and undertraining:
> 1. Almost every training question in `gate0f_data.rs` ends in `?`, while `"ack"` turns end in `.` → `"Noted."`, which taught the model `"ends in '.' = say Noted."` (causing 38/44 misses on `"Remind me..."` and 18/40 on `"Tell me..."`).
> 2. Loss was still dropping sharply at step 2,000 (`22,814`), while `"Where do I..."` already hit `40/44`.
>
> Run one focused training-data & schedule unit on Wick ($0 rental, D94 pod freeze stays in force, **zero architecture changes**):
>
> 1. **Check Wick's GPU first (`nvidia-smi`):** Another lab (DeepSeek) may currently have a training job on Wick's 4090. Do NOT kill or touch another lab's process (L-005). If there is not enough free VRAM to run safely alongside it, prepare and test the data generator + sheet locally, then stop and tell me so I can pause DeepSeek's run while you train.
> 2. **Fix the `gate0f_data.rs` wording balance (preserving every disjointness / no-leakage check against `m2-fresh256` and `P`/`Q`):**
>    - Add broad imperative / period-ending recall prompts across all fact slots (`"Remind me..."`, `"Tell me..."`, `"Give me..."`, `"State..."` ending in `.`) so the model separates statements from imperative recall requests instead of keying on punctuation.
>    - Balance generic `"What is my <slot>?"` / `"What is my <slot> now?"` / `"Which <slot>..."` contrast pairs across slots (including multi-fact dialogs where two facts are told in consecutive user turns and either slot can be asked in any wording), and reduce `"ack"` turns that teach `"period → Noted."`.
> 3. **Train `kv-ptr-adv` (exact `claude-467` architecture, from `f0`) for 5,000 steps** on Wick (with checkpoint snapshots at 2,000 / 3,500 / 5,000 steps so we can see the learning curve cleanly, plus `g = 0` ablation on the final checkpoint).
> 4. **Score through the ordinary `uor-chat` client** on `m2-fresh256` (pairs, complete, `role_swapped`, `no_memory`, wording breakdown), `P`, and `Q`, with GPU ↔ CPU ↔ M1 0-diff parity and M1 tok/s.
> 5. **Hard stop:**
>    - **If `m2-fresh256` pairs reach ≥ 52/128** (with `role_swapped` and `g = 0` ablated staying low): stop, report, and propose a single blind read on a **newly drawn sealed fresh panel** (with non-author draw) for M2 qualification.
>    - **If `m2-fresh256` pairs still stay below 52/128:** stop and report the per-wording breakdown so we can see whether remaining errors are still data/budget or finally hit an architectural ceiling (like `KV_KEY_DIM = 64` or single-head lookup).
>

## What [claude] checked before this ORDER

- **The owner's punctuation reading holds in claude-466's data** (sha `473efa7b…ff50`, the file claude-467 trained on). Counting the user turn just before each trained assistant reply:
  - after a turn ending in `.`, 886 replies are an acknowledgement and 96 are an answer (all 96 are "Remind me what my job is.");
  - after a turn ending in `?`, 8,740 replies are answers.
- **A second gap:** the training job questions are "What do I do for work?", "Remind me what my job is." and "What job did I say I have?". None uses the words "What is my … job", which are the two job wordings that still picked the home fact ("What is my current job?", "What is my job now?").
- **GPU:** Wick's 4090 was idle at 4 MiB with no compute processes when this unit started, so no other lab's job is in the way. The check is repeated in the run script.
- Nothing here touches `codex/read-binding-hinge` (owner: ignore it).

## Work

1. **Data (`gate0f-data --mix v2`, Rust, deterministic).** v1 (the default) stays byte-identical to claude-466. v2 changes only the wording mix:
   - **Per slot, three question groups,** picked with equal odds:
     - the attribute's own questions (claude-466's);
     - slot-noun questions ending in `?`: "What is my {slot}?", "What is my {slot} now?", "Which {slot} did I mention?", "What {slot} did I tell you?";
     - imperative recall requests ending in `.`: "Remind me what my {slot} is.", "Tell me what my {slot} is.", "Tell me my {slot}.", "Give me my {slot}.", "State my {slot}.", "Remind me of my {slot}.", "Say what my {slot} is.", plus a few slot-specific ones ("Tell me what I do for work.", "Remind me where I live.").
   - **Contrast pairs:** two facts told in consecutive user turns, two dialogs, each asking one slot in any of the wordings and answering that slot's value.
   - **Fewer acknowledgements:** the recall kinds cycle through 16 entries with one `ack` (claude-466: 1 in 8). Each contrast entry yields two dialogs.
   - **Every disjointness check stays and covers the new wordings:**
     - the forbidden-word check now includes every new template and slot noun;
     - a filled wording equal to a panel turn, or containing a held-out question, is dropped at build time. The dropped list is written into the data file and reported; such a wording is never trained.
2. **Snapshots (`gate0b-train --snapshot-at 2000,3500`).** The model is copied back from the GPU at those steps (a read; the GPU state is untouched) and written next to the final file. The final file must be byte-identical with and without the flag; this is checked on Wick before the run.
3. **Wick.**
   - Train `kv-ptr-adv` from `f0` for 5,000 steps on the v2 data. Same architecture and flags as claude-467 (`--kv-trunk-grad`, the advancing copy pointer) and the same recipe otherwise. Snapshots at 2,000 and 3,500.
   - Ablate the final file (`g` = 0).
   - Score the 2,000, 3,500 and 5,000 files, the ablated file and claude-466's `nokv` through the replay (`--gpu`) and the ordinary client on `m2-fresh256` (pairs, complete, `role_swapped`, `no_memory`), P and Q.
   - Report the per-wording breakdown of every `m2-fresh256` reply.
4. **M1:** the laptop's non-CUDA replay digest must equal Wick's, and `uor-chat` decode tok/s is measured on the laptop.
5. **REPORT** with exact scores, the learning curve, verbatim pairs and the wording table. One notebook row. Then the owner's hard stop.

## Native-space contract (D85)

- **State, operator, file:** unchanged. No architecture, kernel or file-format change. `--snapshot-at` only reads the state back.
- **Replay oracle:**
  - the CUDA replay has 0 token, read and gate diffs;
  - the client equals the replay on every scored row;
  - the M1 digest equals Wick's.

## Scope

- `docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/gate0f_data.rs`, `.../src/gate0b.rs` (the snapshot flag)
- `docs/loop/tasks/end-to-end-integration/claude-468/**`
- `docs/research/notebook/m4-serving.md` (one row)

## Stop list

- **No architecture change** (owner): no new mechanism, kernel, key width or head count.
- **Hard stop on the result:**
  - pairs ≥ 52/128 with `role_swapped` and the ablated file low: report and propose one blind read on a newly drawn, sealed fresh panel, drawn by a non-author;
  - below 52: report the per-wording breakdown and stop.
- Never rent a pod (D94), and never touch another session's GPU job or files. If Wick's GPU lacks room, prepare everything, stop and tell the owner.
- No GPU training run before the SHEET is rated FIT by a non-author.
- The HF token never goes to Wick. Never open `dev-test.*`.
