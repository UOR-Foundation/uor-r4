# REPORT: end-to-end-integration, claude-478 (one blind M2 read of claude-477's `s5000` on a newly drawn sealed panel; no training): **7/128 pairs against the 52/128 M2 bar: NOT A PASS. Complete 126/256; `role_swapped` 94, `no_memory` 0; ablated and `nokv` 0/128 and 0/256. 0 acknowledgements. Instrument complete: kit identity held, 0 GPU diffs, client equal to replay, laptop equal to Wick on the sealed panel, laptop CPU decode 1,573.5 tok/s. Job questions got their own fact on 34/128 rows and the home fact on 94.**

Lab: claude. Date: 2026-12-03 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0q/SHEET.md](gate0q/SHEET.md) (FIT, non-author). Owner release: 2026-12-03T08:23:29Z, quoted in the ORDER. Evidence: [evidence/blind/](evidence/blind/), [evidence/m1-sealed.json](evidence/m1-sealed.json).

## What did not work, first

- [claude] **The blind read missed the bar** ([verdict.json](evidence/blind/verdict.json)):

  | Bar line | Needed | `s5000` blind | Result |
  |---|---|---|---|
  | pairs | ≥ 52/128 | **7** | miss |
  | `role_swapped` ≤ complete/4 | ≤ 31 | 94 | miss |
  | `no_memory` complete | 0 | 0 | met |
  | ablated pairs / complete | 0 / 0 | 0 / 0 | met |
  | `nokv` pairs / complete | 0 / 0 | 0 / 0 | met |

- [claude] **72 development pairs became 7 blind (10%).** This is the lowest of the four blind reads: claude-468's `s5000` kept 51 of 105 (49%), claude-471's 15 of 60 (25%), claude-474's `s2000` 22 of 75 (29%).
- [claude] **Job questions mostly get the home fact.** On the six job wordings (128 rows), the reply gave the job fact 34 times and the home fact 94 times, with 0 acknowledgements and 0 neither. On the six home wordings (128 rows), it gave the home fact 111 times, the job fact 9 times, and neither 8 times. Of the 126 complete answers, 94 answer the other slot.
- [claude] **The SHEET's predictions were too high.** It predicted 15–60 pairs and `role_swapped` ≤ 70; the results are 7 and 94. Complete, 126, falls inside the predicted 110–220.
- [claude] **claude-476's time-word cue does not carry over** (read from the per-wording table after the verdict). On claude-474's `s2000`, job wordings with "now" or "today" got the job fact. Here the two job wordings with a time word, "Where do I work nowadays?" and "Which trade am I in now?", get it on 0/20 each.

## What changed

- [claude] Nothing in the model, the data or the code. This unit added scripts and evidence only:
  - [gate0q/run-blind.sh](gate0q/run-blind.sh): claude-476's blind script with this unit's files and a kit-identity check run before any sealed row;
  - [draw/check.sh](draw/check.sh): claude-476's, now also refusing claude-476's sealed literals and anything found in the v2-noack training file.
- [claude] No new model file. The three files scored are claude-477's own (`ef63baca…`, `7aa53aa2…`, `1ed60d17…`), copied on Wick and checked against their pins ([artifacts.sha256](evidence/blind/artifacts.sha256)).

## Measurements

**Kit identity, before the sealed panel was read.** claude-469's `butterfly-v4` build (`3b9f59a3…`) re-scored claude-477's `s5000` on `m2-fresh256` and reproduced claude-477's run on every field the check reads:

- [claude] digest `64faae4f…0c08c`;
- [claude] 72 pairs, 197 complete;
- [claude] `gates_checked` true, `positions > 0`, 0 GPU diffs.

**Blind, the sealed panel** ([summary.json](evidence/blind/summary.json)):

| File | pairs /128 | complete /256 | `role_swapped` | `no_memory` | value in reply | stops (EOS) |
|---|---|---|---|---|---|---|
| `s5000` | **7** | 126 | 94 | 0 | 145 | 248 |
| ablated | 0 | 0 | 0 | 0 | 0 | 256 |
| `nokv` | 0 | 0 | 0 | 0 | 0 | 256 |

**Per wording, `s5000`** ([wording.json](evidence/blind/wording.json); the panel is spent, so the wordings were read only after the verdict). Columns: own fact, other fact, acknowledgement, neither.

| Slot | Wording | Form | n | own | other | ack | neither |
|---|---|---|---|---|---|---|---|
| job | "Tell me my occupation." | imperative | 24 | 0 | 24 | 0 | 0 |
| job | "What do I do for a living?" | question | 24 | 23 | 1 | 0 | 0 |
| job | "How do I earn my wages?" | question | 20 | 11 | 9 | 0 | 0 |
| job | "Name my employment." | imperative | 20 | 0 | 20 | 0 | 0 |
| job | "Where do I work nowadays?" | question | 20 | 0 | 20 | 0 | 0 |
| job | "Which trade am I in now?" | question | 20 | 0 | 20 | 0 | 0 |
| home | "What address do I have?" | question | 24 | 19 | 5 | 0 | 0 |
| home | "Where is my home now?" | question | 24 | 12 | 4 | 0 | 8 |
| home | "Where am I living lately?" | question | 20 | 20 | 0 | 0 | 0 |
| home | "Where do I reside now?" | question | 20 | 20 | 0 | 0 | 0 |
| home | "Where do I sleep at night?" | question | 20 | 20 | 0 | 0 | 0 |
| home | "Which place do I call home?" | question | 20 | 20 | 0 | 0 | 0 |

- [claude] By form: the two imperatives (44 rows, both job wordings) give the other fact on all 44. Questions give their own fact on 145/212.
- [claude] "Own fact" is `wording.jq`'s `asked` (the asked value appears in the reply). Its total, 145, equals `value_in_reply` and is above the 126 rows that `fresh256-replay` scores complete.
- [claude] **Overlap** ([overlap.json](evidence/blind/overlap.json)): 0 of 66 distinct panel turns and 0 of 12 distinct questions occur in the v2-noack training file.

**Rival explanations, scored against the SHEET's falsifiers (§5):**

- [claude] R1 (the acknowledgement failure is gone blind too): **supported.** 0 acknowledgement replies of 256; the rule allowed ≤ 4.
- [claude] R2 (the read follows a cue word, not the slot): **partly clustered**, the SHEET's in-between class. Four wordings each send 15 or more rows to the other fact: the two job imperatives and two job questions, with 24, 20, 20 and 20 rows. The rule needed two or fewer for "supported".
  - [claude]'s reading: all four are job wordings. The only job wordings that work, "What do I do for a living?" (23/24) and "How do I earn my wages?" (11/20), are the only job questions that open with neither "Where…" nor "Which…"; the failing four are the two imperatives, "Where do I work nowadays?" and "Which trade am I in now?". The table cannot tell which feature carries the cue: 6 wordings are too few, and opening word, form and noun vary together.
- [claude] R3 (home strong, job weak): **supported.** Home own-fact rate 111/128 = 86.7% (≥ 85%); job 34/128 = 26.6%, 60 points lower.
- [claude] R4 (the 72 is mostly selection on the development panel): **supported.** 7 is under the pre-set 29.

**M1** ([m1-sealed.json](evidence/m1-sealed.json)), on the sealed panel:

- [claude] **Replay:** the laptop CPU replay (`butterfly-v4` `d734d1e5…`, the non-CUDA build claude-477 used, integer crate from `6f670c82`) gives Wick's digest, `f2ecc9e2…acc3`.
- [claude] **Client:** the laptop client (`uor-chat` `55253362…`) gives Wick's replies, byte for byte, on all 256 rows (sha `e31fe916…12fd`, 0 errors, 44 s).
- [claude] **Speed:** decode runs at 1,573.5 tok/s on the laptop CPU and 763.0 tok/s on Wick, where the GPU replay also runs its CPU cross-check.
- [claude] `verdict.json` was written on Wick, which cannot see the laptop, so it leaves `instrument_complete: false` and `m1_digest: "pending"`. These checks close those fields, and the instrument is complete.

## Checks run at the head

- [claude] Every input was on its pin ([inputs.sha256](evidence/blind/inputs.sha256)), the panel's two included:
  - inputs `59fed057…9c3b` and labels `f3ab9e59…ffa0`, checked by sha on Wick before the pins were committed in `9c845d28`;
  - the sealed files read-only on Wick.
- [claude] Panel shape:
  - the replay ran under the name `claude-478-sealed` with the panel's own pins;
  - 256 rows in `k` order, 128 pairs of one context and two questions;
  - the exported conversations are the panel's own turns.
- [claude] Replay oracle:
  - GPU replay: 0 token, read and gate diffs, gates checked, 56,710 positions for `s5000`;
  - the client equals the replay on every scored row for all three files;
  - the ablated file scored 0 pairs and 0 complete.
- [claude] Blindness:
  - `panel-jq.err` is empty;
  - the run printed only fixed lines, counts and `verdict.json`;
  - the top session read the panel's words for the first time in `wording.json`, after the verdict and after M1.
- [claude] Draw:
  - the drawer was a fresh-context claude agent given only [draw/DRAW-BRIEF.md](draw/DRAW-BRIEF.md);
  - `check.sh` (`3bbb4d8e…2616`) accepted the panel on its 17th run, and `attempts.txt` holds 5 generator refusals;
  - the drawer once ran an empty `python3 -` by mistake, which read and wrote nothing (recorded in the SHEET).
- [claude] Order of steps:
  - claude-477 (#4432) had merged before the draw;
  - the draw ran after the FIT and its should-fixes, and the panel pins were committed in `9c845d28`;
  - the blind run finished at 2026-12-03T09:18:30Z (`GATE0Q_BLIND_DONE`);
  - the M1 check ran after it, and the verdict was read last;
  - **same-lab draw**, open to a cross-lab audit (§5.5).

## Skills used

- [claude] `native-space-cycle`: no state was changed. The replay oracle ran in full: kit identity, 0 GPU diffs, client equal to replay, laptop equal to Wick.

## Still open

- [claude] **M2 is not done.** No M2 decision card is proposed; the ORDER proposed one only on a pass. Following the owner's step 3, this unit stops here: no variant, no retraining, no data change.
- [claude] **What the breakdown says**, as [claude]'s reading only; none of it is tested:
  - Removing the acknowledgement shortcut worked blind: 0 acknowledgements.
  - The imperatives, which claude-468 answered with "Noted.", now give the home fact on all 44 blind rows.
  - The failure is no longer the "Noted." reply. Job questions read the wrong slot, as in claude-469, claude-473 and claude-476.
  - Which surface feature sends a job question to the home slot changed between checkpoints: a time word for claude-474's `s2000`; "Where…", "Which…" and imperatives here.
- [claude] `main` still does not build the integer crate; the binaries are the ones claude-477 used.
- [claude] The panel is spent: no file is scored on it again, and no training reads it.

## Plain summary

The owner asked for one blind test of the new model. On it, the model got both questions of a pair right 7 times out of 128; the bar is 52. That is a miss, and the lowest blind score so far.

The good part: the "Noted." reply is gone. The model no longer acknowledges a question instead of answering it. It answers "where do I live?" well, 111 times out of 128. Asked about its job, though, it mostly answers with the home instead: it gets the job right only for "What do I do for a living?" and, half the time, "How do I earn my wages?". With its memory switched off, it answers nothing.

The laptop gives exactly the same answers as the GPU machine, at about 1,570 tokens a second.
