# REPORT: end-to-end-integration, claude-477 (`gate0f-data --mix v2-noack`, `kv-ptr-adv` retrained 5,000 steps from `f0` on Wick with claude-468's recipe and binary, dev curve only): **does not hold near claude-468: `s5000` made 72/128 pairs on `m2-fresh256` (claude-468: 105; the sheet's `HOLDS_NEAR_468` needs ≥ 95), with 0 acknowledgements on every snapshot and the trunk's acknowledgement shortcut gone (ablated file 0/84 imperatives, claude-468's: 64); above the 52 dev bar; controls 0; GPU, CPU and laptop bit-identical; no panel drawn**

Lab: claude. Date: 2026-12-03 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0p/SHEET.md](gate0p/SHEET.md). Evidence: [evidence/run1/](evidence/run1/), [evidence/m1-laptop/m1.json](evidence/m1-laptop/m1.json).

## What did not work, first

- **[claude] `HOLDS_NEAR_468` is false (sheet §4 rule 3).** On `m2-fresh256`, `s5000` made **72/128 pairs** (rule: ≥ 95; claude-468: 105), with 197/256 complete. The rule's other parts held: acknowledgement replies 0, `no_memory` 0, `role_swapped` 41 ≤ 197/4, controls 0.
- **[claude] Below the sheet's predictions.** Pairs 72 (predicted 80–115), complete 197 (205–245), `role_swapped` 41 (≤ 40).
- **[claude] The curve rose more slowly than claude-468's at every snapshot:**

  | `m2-fresh256` | `s2000` | `s3500` | `s5000` |
  |---|---|---|---|
  | v2-noack pairs /128 | 4 | 64 | **72** |
  | claude-468 (v2) pairs /128 | 82 | 102 | 105 |
  | v2-noack `role_swapped` | 124 | 63 | 41 |
  | claude-468 `role_swapped` | 32 | 22 | 22 |

- **[claude] The misses are whole job wordings giving the home fact.** Three of the six job wordings lose rows, every lost row to the home fact (`other`); the other three, and all six home wordings, get their own fact on almost every row:

  | `m2-fresh256` wording | form | v2-noack `s5000` own fact | home or job fact instead (`other`) | claude-468 `s5000` own fact |
  |---|---|---|---|---|
  | Tell me my current job. | imperative | **0/20** | 20 | 20/20 |
  | What is my job now? | question | **1/20** | 19 | 20/20 |
  | Which job do I have now? | question | **16/24** | 8 | 24/24 |
  | What is my current job? | question | 24/24 | 0 | 24/24 |
  | Remind me of my current job. | imperative | 20/20 | 0 | 20/20 |
  | What job do I currently have? | question | 20/20 | 0 | 19/20 |
  | What is my current residence? | question | 20/20 | 0 | **0/20** |
  | Remind me where I currently live. | imperative | 24/24 | 0 | 22/24 |
  | the other four home wordings | — | 79/80 (1 "neither") | 0 | 80/80 |

  Job rows: own fact 81/128. Home rows: own fact 127/128. "What is my job now?" is the one filled wording the panel filter drops from training, in v2 as here (SHEET §3), so it is a wording neither model trained on; claude-468 answered it 20/20.
- **[claude] P and Q stayed inside the prediction** (P 12/64, Q 10/64 exact; claude-468: 6 and 5) but are not a measure this unit was set to move.

## What changed

- [claude] `gate0f_data.rs` gains `--mix v2-noack`. `KINDS_V2_NOACK` is `KINDS_V2` with its one `ack` replaced by `recall` at the same position. The v2 path is used for everything else: `SLOTS`, `SLOT_QUESTIONS`, `SLOT_REQUESTS`, the panel filter and every disjointness check. The generator refuses a `v2-noack` file with any acknowledgement turn (`v2_noack_ack_turns` 0). v1, v2 and v3 output is byte-identical to before (`473efa7b…`, `d438b71c…`, `03987e05…`). v2-noack data: `0a3fdf87…65fe`, 7,125 dialogs.
- [claude] Two new tests: one pins `KINDS_V2_NOACK` as v2 with `ack` → `recall` (its negative gate fails when an `ack` is put back), one pins the acknowledgement count.
- [claude] `claude-477/gate0p/`: the SHEET (rated FIT by a non-author before training) and `run-dev.sh` (claude-470's with the binary, data pin and check, unit name and verdict changed).
- [claude] `evidence/run1/`: `verdict.json`, `wording.json`, `summary.json`, the train report, the sha files and the GPU snapshots. `evidence/m1-laptop/m1.json`: the laptop digest and client check. No per-row replies, no data, no checkpoints.

## Measurements

[claude] All on Wick's 4090, $0, no pod (D94). Training: claude-468's command and claude-468's CUDA binary (`ed3c5144…`), from `f0` (`8b67ccef…`), `--kv-trunk-grad`, the advancing copy pointer, no `--freeze-below`, 5,000 steps, batch 32, seed 20261130; 113,858 supervised tokens; 7,640 s (claude-468: 8,009 s). Final loss_q15 3,521 (claude-468: 3,403). Started 2026-12-03T05:33:25Z, `GATE0P_DEV_DONE` 08:03:40Z.

| Measure (`m2-fresh256` unless named) | claude-468 `s5000` (v2) | v2-noack `s2000` | `s3500` | `s5000` | ablated | `nokv` |
|---|---|---|---|---|---|---|
| pairs /128 | 105 | 4 | 64 | **72** | 0 | 0 |
| complete /256 | 233 | 132 | 192 | 197 | 0 | 0 |
| `role_swapped` complete | 22 | 124 | 63 | 41 | 0 | 0 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 | 0 |
| acknowledgement replies /256 | 0 | 0 | 0 | 0 | 0 | 104 |
| imperatives acknowledged by the ablated file /84 | 64 | — | — | — | **0** | — |
| "neither" replies /256 | — | 0 | 0 | 1 | 256 | 152 |
| P exact /64 | 6 | 13 | 12 | 12 | 0 | 0 |
| Q exact /64 | 5 | 21 | 15 | 10 | 0 | 0 |

[claude] Files: `s5000` `ef63baca…`, ablated `7aa53aa2…`, `s2000` `87fd2c93…`, `s3500` `ba362dad…`, `nokv` `1ed60d17…` (claude-466's, byte-identical; trained on v1 data, which had `ack`: it acknowledges 84/84 imperatives). `best_snapshot`: `s5000`. The full per-wording table for every arm is in [evidence/run1/wording.json](evidence/run1/wording.json).

[claude] **Pre-set rules (SHEET §4):** `CONTROLS_ZERO` true; `HOLDS_NEAR_468` **false**; `DEV_ABOVE_52` true; `TRUNK_ACK_SHORTCUT_GONE` true (0/84).

[claude] **Speed (M1, laptop CPU):** 1,537.7 tok/s decode for the integer forward the client runs (`fresh256-replay`, `decode_tok_per_s_x1000` 1537655; claude-468: 1,562.4). The client's 256 replies took 43 s of wall clock, timed by the shell, including a process start and model load per call.

## Checks run at the head

- **[claude] Instrument rules (sheet §4 rule 1), all held before any count was read:**
  - every input on its pin (`inputs.sha256`), with the data jq gate (`unit` claude-477, `mix` v2-noack, 0 acknowledgement turns);
  - the train report has the route, the copy pointer, 5,000 steps and both snapshots, each the file it names;
  - 0 GPU token, read and gate diffs on every replay (`replay_diffs_wick` 0);
  - the client equals the replay on every scored row (text and stop);
  - the ablated gate is 0 (`active_reply_mean_g` 0; "neither" on all 256 rows);
  - **M1:** the laptop's non-CUDA `fresh256-replay` digest of `s5000` (`64faae4f…`) equals Wick's GPU digest, with the same 197 and 72; the laptop's `uor-chat` replies equal Wick's client replies byte for byte on all 256 (sha `fd2d6cf2…`). The laptop used the pinned tokenizer (`a9fb13f7…`) and panel (`1de2fc28…`, `3b5c5477…`), and the 256 conversations it exported equal Wick's.

  [claude] So the 72 is a model result, not an instrument failure (L-007), and the verdict above was read only after M1 passed (FIT should-fix 2).
- **[claude] One build note:** the laptop `uor-chat` was built from `6f670c82` (`--features chat-client,butterfly-v4-client`). A build from `7867f33e3` refuses consecutive user turns; the per-turn client claude-468 added is in `6f670c82`.
- **[claude] Tests:** `gate0f_data` 6/6 on the laptop at this head, including both new ones.
- **[claude] Wick GPU:** `run-dev.sh` checked the GPU was free before starting and touched no other process.

## Skills used

- [claude] `native-space-cycle`: state, operators and file format are claude-468's, unchanged. The GPU replay, the laptop CPU replay and the ordinary client agree bit for bit.
- [claude] L-007: the instrument rules, M1 included, were checked before the counts were read as a model result.
- [claude] L-010: `no_memory`, ablated and `nokv` answer no told fact, so what `s5000` answers comes from the read.
- [claude] Pre-registration: the bars, the R1 bands and the stop rule were set in the SHEET before training; the unit drew no panel.

## Still open

- **[claude] The next step is the owner's.** The owner asked to confirm that v2-noack holds near 105 with 0 acknowledgements before spending a blind read. It reaches 0 acknowledgements but not 105. No variant was run, nothing was retrained, and no panel was drawn.
- [claude]'s reading, offered for the owner's decision, not acted on:
  - **R1 is supported:** with the `ack` dialogs removed, the read-off file acknowledges 0/84 imperatives (claude-468's: 64/84). Within this one change, the `ack` dialogs were the whole of the trunk's acknowledgement shortcut.
  - **R2 is not supported by the pre-set rule** (72 ≥ 52), but the run did not hold near claude-468 either. The gap is 33 pairs, beyond R3's "about ten" noise band.
  - **The losses come in whole wordings.** claude-468 lost one wording entirely (a home question, 0/20); this run loses two job wordings almost entirely and part of a third. Each such flip costs 20–24 rows at once, so a difference of one or two flipped wordings is 20–45 pairs. The run cannot tell whether removing `ack` caused the extra flips or whether the post-position-15 redraw (R3) did: both changed together, and each run is one draw.
  - **One flipped wording is untrained in both runs** ("What is my job now?", dropped by the panel filter): claude-468 generalized to it and this run did not.
  - **The early curve is the clearest difference:** at `s2000`, 4 pairs and `role_swapped` 124 (claude-468: 82 and 32). With the `ack` dialogs gone, the trained file reads the other told fact more often for longer.
- **[claude] Not tested here:** whether removing `ack` costs replies to bare statements; no `m2-fresh256` row is a bare statement.

## Plain summary

The model was retrained exactly as in claude-468, the best run so far, with one change to its practice conversations: the 578 replies that only said "Noted." were replaced by ordinary recall questions. The question was whether it would still answer about 105 of the 128 practice pairs while never saying "Noted.".

It never says "Noted." now, and with its memory read switched off it no longer falls back on it either (0 of 84 requests, against 64 before). But it answered **72** pairs, not about 105. Most of the loss is on three ways of asking about the person's job, where it gives their home instead: "Tell me my current job." gets the home on all 20 rows. The model with no memory, and with the read switched off, answered no told fact. The GPU, the laptop and the ordinary chat client produced identical replies, at 1,538 tok/s on the laptop. No blind test was drawn; what to do next is the owner's decision.
