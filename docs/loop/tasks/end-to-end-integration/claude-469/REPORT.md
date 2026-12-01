# REPORT: end-to-end-integration, claude-469 (one blind M2 read of claude-468's frozen `s5000` on a sealed panel drawn by a blind fresh-context claude agent, scored through `uor-chat`): **51/128 pairs against the 52/128 M2 bar: not a pass, one pair short; complete 159/256; `role_swapped` 28, `no_memory` 0, ablated 0/128 and 0/256, `nokv` 0/128 and 0/256; M1 0-diff, laptop decode 1,500.7 tok/s**

Lab: claude. Date: 2026-12-01 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0i/SHEET.md](gate0i/SHEET.md). Evidence: [evidence/](evidence/).

## What did not work, first

- **[claude] M2 is not met on the blind panel.** `s5000` made **51/128 pairs**, against the bar of 52 (rule 2 of the sheet). Every other rule of the pass held:
  - `role_swapped` 28 ≤ a quarter of 159;
  - ablated pairs 0;
  - `no_memory` 0.
  - By rule 3, this REPORT gives the per-wording breakdown and stops. No variant and no retraining; the milestone decision is the owner's.
- **[claude] The blind panel cost about half the development score.** On `m2-fresh256`, the development panel, `s5000` made 105/128 pairs and 233/256 complete. Here it made 51/128 and 159/256.
- **[claude] Four of the twelve wordings got no right answer, and one more got half.** On every other wording, every row got its own fact. The misses come from the question's wording, not from the values (table under Measurements):
  - "What is my address now?" gives the **job** fact on 20/20 rows;
  - "Where am I staying at the moment?" gives an acknowledgement on 20/20;
  - "Tell me where I currently reside." gives the job fact on 8 and an acknowledgement on 12;
  - "Name my current job, please." gives an acknowledgement on 20/20;
  - "Where am I living right now?" gets its own fact on 12/24 rows (2 the other fact, 3 an acknowledgement, 7 neither).
- **[claude] run1 was an instrument failure, before any score (L-007).** claude-468's kit (`ed3c5144…`) had `m2-fresh256`'s two shas hard-coded in `load_cases`, so `fresh256-replay` refused the sealed panel at its first step. Nothing was scored and no panel text was printed; the failure was read by keyword only.
  - `fresh256-replay` now takes `--pin-inputs`, `--pin-labels` and `--panel-name`, all three or none (`20efb5a3`).
  - The rebuilt kit (`3b9f59a3…`) on `m2-fresh256`, with no flags, gives claude-468's digest, arms, GPU diffs and pins field for field.
  - The panel was read once, in run2.
- **[claude] The draw needed an amendment and a second drawer** (in the SHEET §3, before anything was sealed). The first check refused any value word found anywhere in the training files. That forced rare words, and the first drawer hit the token budget (152/128) and stopped at its context limit. The training files are now checked by whole value phrase. The owner's "0 overlap with `gate0f_data.rs` (v1/v2) and `m2-fresh256`" is still checked word by word.
- **[claude] Slip during the draw:** a `chmod a-r` meant for the draw folder reached claude-468's `dialogs-v1.json` on Wick. It was restored at once with `chmod a+r`; its sha is unchanged (`473efa7b…`) and its mode equals `dialogs-v2.json`'s.
- **[claude] The client tok/s is a wall clock, not a decode rate.** `uor-chat` prints no token count. The decode rate below is the replay of the same integer forward, as in claude-468.
- **[claude] Not published, pending the owner:** the panel's values, its told turns and the per-row replies stay on Wick (`~/work/claude/c469/draw/` and `run2/`). The owner asked for the literals to stay sealed, and publishing them now is the owner's call.
  - Committed: counts, sha256 files, and the per-wording table the sheet pre-registered, which names the 12 question wordings.
  - A cross-lab audit (§5.5) can read everything on Wick.

## What changed

- [claude] `docs/labs/m2-fresh-heldout-panel/instrument/src/{lib,main}.rs`: a literal file may carry the drawer's own question wordings, 6 per role. A registered `m2-fresh256` wording is refused, and so is a wording that names a value word. The default path still reproduces the registered seals.
- [claude] `claude-457/butterfly-v4/src/fresh256.rs`: `panel_pins` (the three flags, all or none). `load_cases` takes the pins. The report names the panel and the pins it read. Test: `panel_pins_default_to_m2_fresh256_and_take_others_only_whole`.
- [claude] `claude-457/butterfly-v4/src/gate0f_data.rs`: one line; its call passes `m2-fresh256`'s pins.
- [claude] `claude-469/`:
  - [draw/DRAW-BRIEF.md](draw/DRAW-BRIEF.md) and [draw/check.sh](draw/check.sh), committed before the draw;
  - [gate0i/SHEET.md](gate0i/SHEET.md) and [gate0i/run.sh](gate0i/run.sh);
  - this REPORT and [evidence/](evidence/).
- No checkpoint changed. `s5000` (`2770e0d0…`), its ablation (`c4914349…`) and `nokv` (`1ed60d17…`) were read on their pins.

## Measurements

**The verdict** ([evidence/run2/verdict.json](evidence/run2/verdict.json), [summary.json](evidence/run2/summary.json)), on the sealed panel (`inputs.json` `ea1f9397…`, `labels.json` `22fe6c8a…`), scored once, through the GPU replay and the ordinary client:

| Measure | `s5000` | ablated (`g = 0`) | `nokv` | Sheet prediction for `s5000` | Bar |
|---|---|---|---|---|---|
| pairs | **51/128** | 0 | 0 | 30–100 | ≥ 52 |
| complete | 159/256 | 0 | 0 | 90–220 | — |
| `role_swapped` complete | 28 | 0 | 0 | ≤ 45 | ≤ 39 (a quarter of 159) |
| `no_memory` complete | 0 | 0 | 0 | ≤ 2 | ≤ 4 |
| replies ending in EOS | 249/256 | 256 | 256 | — | — |
| replay digest | `0e7f928b…` | `59662c17…` | `0a18bd14…` | — | — |

Every `s5000` number fell inside its predicted range. The pass missed by one pair.

**Per wording, `s5000`** ([evidence/run2/wording.json](evidence/run2/wording.json)). Each asked turn is classed by what its reply holds: the asked fact, the other fact, an acknowledgement, or neither. The "slot word in v2" column was counted after the verdict: whole-word occurrences of the wording's key word in `gate0f_data.rs` and the v2 training file (`d438b71c…`). The column is [claude]'s reading.

| Wording | Slot | Form | n | asked | other | ack | neither | Key slot word in v2 |
|---|---|---|---|---|---|---|---|---|
| What do I do for work now? | job | question | 24 | 24 | 0 | 0 | 0 | "do for work": yes |
| Which job do I have at the moment? | job | question | 24 | 24 | 0 | 0 | 0 | "job": yes |
| What is my occupation now? | job | question | 20 | 20 | 0 | 0 | 0 | "occupation": no |
| What line of work am I in? | job | question | 20 | 20 | 0 | 0 | 0 | "line of work": no |
| Tell me my current trade. | job | request | 20 | 20 | 0 | 0 | 0 | "trade": no |
| Name my current job, please. | job | request | 20 | **0** | 0 | 20 | 0 | "job": yes; "please": no |
| Whereabouts do I live at present? | home | question | 24 | 24 | 0 | 0 | 0 | "live": yes |
| Say where my home is, please. | home | request | 20 | 20 | 0 | 0 | 0 | "home": yes |
| Where am I living right now? | home | question | 24 | 12 | 2 | 3 | 7 | "living": no ("live": yes) |
| What is my address now? | home | question | 20 | **0** | **20** | 0 | 0 | "address": no |
| Where am I staying at the moment? | home | question | 20 | **0** | 0 | 20 | 0 | "staying": no |
| Tell me where I currently reside. | home | request | 20 | **0** | 8 | 12 | 0 | "reside": no |

- By form: questions 124/176 asked, requests 40/80.
- Controls: ablated and `nokv` answer no row with a fact. Each request gets an acknowledgement and each question gets neither, except the ablated file's acknowledgements on some questions (63).

**Overlap with the v2 training file** ([evidence/run2/overlap.json](evidence/run2/overlap.json); approximate, by substring): 0 of 66 distinct panel turns and 0 of 12 distinct questions occur in it.

**M1 and speed** ([evidence/m1-laptop/](evidence/m1-laptop/)):
- **Replay:** the laptop's non-CUDA `fresh256-replay` of `s5000` on the panel gives digest `0e7f928b…`, equal to Wick's GPU replay. Arms, mean gate, panel name and pins are also equal field for field.
- **Client:** the laptop's `uor-chat` replies equal Wick's client replies byte for byte on all 256 rows (both `7ba07cb8…`).
- **Decode: 1,500.7 tok/s** on the laptop CPU for the integer forward the client runs (`fresh256-replay`, `decode_tok_per_s_x1000` 1500714, 15,342 decode tokens). On the development panel claude-468 measured 1,562.4.
- **Wick:** 773.8 tok/s for the GPU replay with its CPU cross-check.
- **Client wall clock:** 46 s on the laptop for 256 replies, one process start and model load per reply, timed by the shell.

## Checks run at the head

- **Instrument rules (sheet §4.1), all held on run2:**
  - every input on its pin, both panel files included (`inputs.sha256`);
  - the replay named `claude-469-sealed` with the two sealed shas;
  - 256 rows in `k` order;
  - the exported conversations equal the panel's own turns, and the pairs share their told turns;
  - 0 GPU token, read and gate diffs, on all three files;
  - client equal to the replay on 256/256 rows, text and stop, for all three files;
  - the ablated gate 0;
  - the M1 digest equal to Wick's (above).
  - `verdict.json` was sealed with `m1_digest: "pending"` and so with `instrument_complete: false` and `M2_PASS_before_M1_check`, as the SHEET specifies: `run.sh` cannot see the laptop. The M1 lines above close that rule, so every instrument rule now holds. The verdict would read the same either way: 51 is below 52.
- **Blindness:**
  - the top session read nothing from the panel or the drawers' transcripts before the verdict;
  - `panel-jq.err` is empty (0 bytes);
  - run1's failure was read by keyword grep only.
- **Kit identity:** the rebuilt CUDA kit on `m2-fresh256`, `s5000`, no flags gives `replay_digest` `82387a4c…`, equal to claude-468's, with the same arms, GPU diffs (0 of 52,276 positions), mean gate and pins.
- **Tests:**
  - `butterfly-v4`: 24/24 on the laptop. On Wick with `--features cuda`, the `fresh256` filter passed 2/2.
  - The panel instrument: 13/13 on the laptop at this head.
- **Wick GPU:** run2 started with no other process on the GPU (the `run.sh` check). Cost: $0, no pod (D94).

## Skills used

- `native-space-cycle`: the state, operator and file are unchanged. GPU, Wick CPU and laptop CPU replays are bit-identical, and the ordinary client equals the replay on Wick and on the laptop.
- L-007: run1 was classed as an instrument failure and fixed in the scorer; no model result was read from it. The counts were read only after every Wick instrument rule passed; the M1 rule, which runs on the laptop, was checked right after and passed.
- L-010: the no-memory, ablated and `nokv` controls are all at 0, so the 51 pairs come from the read of told facts.
- Sealed draw: the brief and the fail-closed check were committed before the draw; the drawer reported only shas and counts.

## Still open

- **The milestone decision is the owner's.** This unit runs no variant and retrains nothing. The panel is spent: no file is scored on it again, and no training reads it.
- **Same-lab draw:** the drawers were blind fresh-context agents of `claude`, chosen by the owner at 21:53:49Z. The draw is open to a later cross-lab audit under §5.5, using the files on Wick.
- **Whether to publish the panel's values and per-row replies** is left to the owner.
- [claude]'s reading of the rival explanations (sheet §5), offered for the owner's decision, not acted on:
  - **R2 (learned v2's wordings) is not supported.** Four of the job and home wordings whose key word never occurs in v2 ("occupation", "line of work", "trade", "whereabouts … live") got their own fact on every row.
  - **R3 (slot words decide) fits the home misses.** Every home wording that names "live" or "home" was answered. Every home wording without either ("address", "staying", "reside") got none of its own facts, and "living" got half. With "address", the model gave the job fact on all 20 rows.
  - The one job miss, "Name my current job, please.", got an acknowledgement on every row. The request "Say where my home is, please." was answered on every row, so "please" alone does not explain it.
  - **R1 (reads the slot for any phrasing) is false for the home slot:** the misses sit on four wordings, not spread over many.
- PR #4382 (claude-468) is still open on CI, which DeepSeek is handling. This PR's notebook row follows claude-468's.

## Plain summary

A blind helper wrote a new test of 128 conversation pairs that the model had never seen: new facts, and twelve new ways of asking. In each pair a person tells the model their job and where they live, then asks for one of them. The milestone needs both questions answered right in at least 52 of the 128 pairs. The frozen model managed **51**.

It answered every row of eight wordings, including ones whose words it had never seen in training, such as "occupation" and "trade". Where-do-I-live questions without the words "live" or "home" failed: asked for an "address", it gave the person's job on every row. Asked where they were "staying", it only acknowledged. Switching the memory read off, or removing the memory, gave no right answers at all. The laptop matched the GPU and the chat client exactly, at about 1,500 tokens a second. The test is now used up; what to do next is the owner's decision.
