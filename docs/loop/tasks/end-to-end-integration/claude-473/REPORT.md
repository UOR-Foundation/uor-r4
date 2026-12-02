# REPORT: end-to-end-integration, claude-473 (one blind M2 read of claude-471's frozen `s5000` on a newly drawn sealed panel, scored through `uor-chat`): **15/128 pairs against the 52/128 M2 bar: not a pass; complete 116/256; `role_swapped` 98, `no_memory` 0, ablated 0/128 and 0/256, `nokv` 0/128 and 0/256; M1 0-diff, laptop decode 1,536.1 tok/s. Job questions got their own fact on 27/128 rows and the home fact on 85; home questions got their own fact on 94/128.**

Lab: claude. Order: [ORDER.md](ORDER.md). Sheet: [gate0l/SHEET.md](gate0l/SHEET.md) (FIT, non-author). Owner release: 2026-12-02T13:01:05Z, quoted in the ORDER.

## What did not work, first

- **[claude] `s5000` fails M2 on the blind panel: 15/128 pairs, bar 52.** On the development panel it made 60. claude-468's file went from 105 (development) to 51 (blind); this one went from 60 to 15.
- **[claude] Job questions mostly get the home fact.** On the six job wordings, 128 rows: own fact 27, home fact 85, neither 16, acknowledgement 0. On the six home wordings, 128 rows: own fact 94, job fact 18, neither 16. `role_swapped` complete is 98 of 116 complete, far over the quarter rule.
- **[claude] Five of six job wordings fail.** Only "What do I do for work lately?" works (18/20). "Remind me of my job now." 0/20 and "Recall my line of work." 0/20 (17 home); "Tell me my present occupation." 2/24 (22 home); "Which job do I hold currently?" 3/24 (18 home); "What work do I do right now?" 4/20 (10 neither).
- **[claude] Instrument slips, none of them touching a score:**
  - `main`'s panel generator no longer builds (`uor-r4-integer` fails to compile at `1d514204`), and #4139 removed its `--encode` mode. The draw used claude-469's generator binary (`9fd248fc…`, built at `32a393dc`), pinned in `check.sh`.
  - The laptop M1 build first failed at claude-471's commit `7e8f0161` (its `uor-r4-tokenizer` does not compile on a clean checkout). The laptop binaries were then built from the exact source trees Wick built from (`~/work/claude/c471/src`, `~/work/claude/c468/src`), copied byte for byte without `target/`.

## What changed [claude]

- [claude] No model, data or code change. New in this unit: the draw brief and `check.sh` (claude-470's unused kit with this unit's paths and pinned references), `run-blind.sh` (claude-470's unused script with this unit's pins), the SHEET, this REPORT, the count-only evidence and one notebook row.

## Measurements [claude]

**The verdict** ([evidence/run1/verdict.json](evidence/run1/verdict.json)), `s5000` = `e820d913…101f`:

| Arm | pairs /128 | complete /256 | `role_swapped` complete | `no_memory` complete |
|---|---|---|---|---|
| `s5000` | **15** | 116 | 98 | 0 |
| ablated (`g` = 0, `ffa9f617…`) | 0 | 0 | 0 | 0 |
| `nokv` (`1ed60d17…`) | 0 | 0 | 0 | 0 |

- [claude] Predictions (SHEET §4): pairs 15–80, complete 80–200, `role_swapped` ≤ 60. Pairs landed on the low edge; `role_swapped` 98 is outside the predicted range.
- [claude] Overlap with the v3 training file: 0 of 66 distinct panel turns, 0 of 12 distinct questions.

**Per wording, `s5000`** ([evidence/run1/wording.json](evidence/run1/wording.json); read after the verdict). Columns: own fact, other fact, acknowledgement, neither.

| Slot | Wording | n | own | other | ack | neither |
|---|---|---|---|---|---|---|
| job | What do I do for work lately? | 20 | 18 | 2 | 0 | 0 |
| job | What work do I do right now? | 20 | 4 | 6 | 0 | 10 |
| job | Which job do I hold currently? | 24 | 3 | 18 | 0 | 3 |
| job | Tell me my present occupation. | 24 | 2 | 22 | 0 | 0 |
| job | Remind me of my job now. | 20 | 0 | 20 | 0 | 0 |
| job | Recall my line of work. | 20 | 0 | 17 | 0 | 3 |
| home | Where am I living at present? | 24 | 24 | 0 | 0 | 0 |
| home | Remind me where I live now. | 20 | 19 | 0 | 0 | 1 |
| home | Which place is home for me now? | 20 | 18 | 0 | 0 | 2 |
| home | So where am I living currently? | 24 | 14 | 2 | 0 | 8 |
| home | Where is my home lately? | 20 | 13 | 7 | 0 | 0 |
| home | Can you recall where I reside? | 20 | 6 | 9 | 0 | 5 |

- By form: questions 100/172 own fact (44 other); imperatives 21/84 (59 other). No wording drew an acknowledgement.
- "Own fact" here is `wording.jq`'s `asked` (the asked value in the reply), so its total, 121, is above the 116 rows `fresh256-replay` scores complete.

**M1 and speed** ([evidence/m1-laptop/](evidence/m1-laptop/)):
- **Replay:** the laptop's non-CUDA `fresh256-replay` of `s5000` on the sealed panel, under the panel's own pins, gives digest `429435b0…`, equal to Wick's GPU replay.
- **Client:** the laptop's `uor-chat` replies equal Wick's client replies byte for byte on all 256 rows (both `5c6098bd…`).
- **Decode: 1,536.1 tok/s** on the laptop CPU (`decode_tok_per_s_x1000` 1536136, 8,822 decode tokens). Wick's replay, CPU side, logged 773.9.
- **Client wall clock:** 45.7 s on the laptop for 256 replies, one process start and model load per reply.

## Checks run at the head [claude]

- **Instrument (L-007), all held** before any count was read:
  - every input on its pin, the panel's two included (`run-blind.sh` exits 10 otherwise);
  - 256 rows in `k` order, 128 pairs of one context and two different questions;
  - the exported conversations equal the panel's own turns;
  - GPU replay: 0 token, read and gate diffs on all three arms;
  - client equals replay on 256/256 rows, text and stop, all three arms;
  - the ablated gate is 0;
  - M1 digest equal to Wick's (above). `verdict.json` was sealed with `m1_digest: "pending"` and `instrument_complete: false`, as the SHEET specifies; the M1 lines close that rule.
- **Blindness:** `panel-jq.err` is empty; the run printed only fixed lines, counts and `verdict.json`. The panel's literals were first read after the verdict, for the wording table above.
- **The draw:** accepted on the drawer's 11th `check.sh` run (8 refused before the generator, 2 by the generator's token budget). `check.sh` refuses any reference off its pin; v1 `473efa7b…`, v2 `d438b71c…`, v3 `03987e05…`, claude-469's literals `bec92324…` and the generator `9fd248fc…` all matched.
- **Wick GPU:** no other process and 24 GB free at start (`gpu-before.csv`).

## Skills used [claude]

- `native-space-cycle`: state, operator and file unchanged; GPU, Wick CPU and laptop CPU replays are bit-identical, and the ordinary client equals the replay on Wick and on the laptop.
- L-007: the counts were read only after every Wick instrument rule held; the M1 rule was checked right after and held.

## Still open

- **[claude] No `v4` data fix is proposed** (owner's step 4). This panel is spent: no file is scored on it again and no training reads it.
- **[claude]'s reading, for the architecture decision the owner asked for.** The slot choice looks like a default toward home, overridden only by a narrow job cue:
  - The one job wording that works pairs "work" with "do" ("What do I do for work lately?"); "What work do I do right now?" mostly gives no fact (10 neither).
  - "now" and "currently" do not pull toward job: "Remind me of my job now." 0/20, "Which job do I hold currently?" 3/24, while the home wordings with "now" score 19/20 and 18/20.
  - The nouns "job", "occupation" and "line of work" are not enough: 0–3 own fact each.
  - This fits R2 (one cue decides the slot) and R3 (slot nouns decide) together. It does not fit R1 (any phrasing of the slot is read). On the development panel the one decisive cue was "current" (claude-470), then "now" (claude-471). On fresh wordings the read falls back to home.
  - One read key has to separate the slots from whatever words the question happens to carry. That points at the read, not the data, as the owner's step 4 frames it: for example, several `KvRead` heads or a wider key. That choice is the owner's.
- [claude] Side findings, not fixed here: `main` does not build `uor-r4-integer` or the panel generator, and #4139 removed the generator's `--encode`.

## Plain summary [claude]

The frozen model was tested once on a fresh test that it, and the session scoring it, had never seen. A separate helper wrote that test and kept its words sealed. The model answered both questions of a pair correctly in 15 of 128 conversations; it needed 52. Asked where the person lives, it usually got it right. Asked about the person's job, it usually gave the home instead, unless the question was phrased "What do I do for work…". With the memory switched off or removed, it answered nothing, so the answers it does give come from the memory. The laptop matched the GPU and the chat client exactly, at about 1,536 tokens a second. The test is now used up. As the owner asked, no data fix is proposed; the next step, a change to how the memory is read, is the owner's decision.
