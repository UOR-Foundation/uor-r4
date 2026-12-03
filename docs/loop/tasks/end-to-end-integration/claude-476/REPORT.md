# REPORT: end-to-end-integration, claude-476 (controls on claude-474's frozen `s2000`, then one blind M2 read of it on a newly drawn sealed panel; no training): **22/128 pairs against the 52/128 M2 bar: NOT A PASS. Complete 132/256; `role_swapped` 86, `no_memory` 0; ablated and `nokv` 0/128 and 0/256. The controls were 0 before the draw, and `s2000` reproduced claude-474's development result bit for bit. Instrument complete: 0 GPU diffs on all four heads, client equal to replay, laptop equal to Wick on the sealed panel, laptop CPU decode 1,522.9 tok/s. Job questions got their own fact on 43/128 rows and the home fact on 77.**

Lab: claude. Date: 2026-12-03 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0o/SHEET.md](gate0o/SHEET.md) (FIT, non-author). Owner release: 2026-12-03T00:43:12Z, quoted in the ORDER. Evidence: [evidence/controls/](evidence/controls/), [evidence/blind/](evidence/blind/), [evidence/m1-laptop.txt](evidence/m1-laptop.txt), [evidence/m1-sealed.txt](evidence/m1-sealed.txt).

## What did not work, first

- [claude] **The blind read missed the bar** ([verdict.json](evidence/blind/verdict.json)):

  | Bar line | Needed | `s2000` blind | Result |
  |---|---|---|---|
  | pairs | ≥ 52/128 | **22** | miss |
  | `role_swapped` ≤ complete/4 | ≤ 33 | 86 | miss |
  | `no_memory` complete | 0 | 0 | met |
  | ablated pairs / complete | 0 / 0 | 0 / 0 | met |
  | `nokv` pairs / complete | 0 / 0 | 0 / 0 | met |

- [claude] **75 development pairs became 22 blind (29%).** claude-473's blind read of claude-471's `s5000` went from 60 to 15 (25%); claude-468's from 105 to 51 (49%). Two dev-selected files in a row have kept about a quarter of their development pairs.
- [claude] **Job questions mostly get the home fact.** On the six job wordings, 128 rows: own fact 43, home fact 77, neither 8, acknowledgement 0. On the six home wordings, 128 rows: own fact 91, job fact 23, neither 14. Of 132 complete answers, 86 answer the other slot.
- [claude] **The job slot tracks a time word.** Read from the per-wording table after the verdict. The three job wordings carrying "now", "present" or "today" give their own fact on 14/24, 12/20 and 13/20. The three without a time word give 0/24, 0/20 and 4/20, with the home fact on 20, 17 and 16. On the home side the cue is not every time word: "Give my current address." gives the job fact on 10/20 and its own fact on 4/20, but "Where am I living nowadays?" gives its own fact on 18/24. Every other home wording gives its own fact on 15–19 rows.
- [claude] **The SHEET's prediction was too high.** The SHEET predicted 25–80 pairs and 100–210 complete; the result is 22 and 132. `role_swapped` 86 is above the predicted ≤ 60.
- [claude] **Process slip in the draw:** the drawer's limit was 20 runs of `check.sh`; it used 21. Its 20th run repeated its 19th on unchanged input, so 20 distinct drafts were checked. Recorded in the SHEET.

## What changed

- [claude] Nothing in the model, the data or the code. This unit added scripts and evidence only: [gate0o/controls.sh](gate0o/controls.sh) (the controls), [gate0o/run-blind.sh](gate0o/run-blind.sh) (claude-473's blind script with this unit's files and a four-head GPU check), and [draw/check.sh](draw/check.sh) (claude-473's, now also refusing claude-473's sealed literals).
- [claude] One new file on Wick: `s2000-ablated.uorbfy04` (`8f0b94a8…7d80`), claude-474's `gate0b-ablate --target copy` of `s2000` (every head's gate 0).

## Measurements

**Controls on `m2-fresh256`, before any draw** ([controls.json](evidence/controls/controls.json)):

| File | P fact hits /64 | Q fact hits /64 | pairs /128 | complete /256 | `role_swapped` | `no_memory` |
|---|---|---|---|---|---|---|
| `s2000` | 16 | 20 | 75 | 201 | 35 | 0 |
| `s2000-ablated` | 0 | 0 | 0 | 0 | — | — |
| `nokv` | 0 | 0 | 0 | 0 | — | — |

`s2000`'s three replay digests equal claude-474's recorded ones (P `5f492f44…2452`, Q `a8d9e768…3d33`, `m2-fresh256` `5e151019…9279`). `CONTROLS_ZERO` true, so the panel was drawn.

**Blind, the sealed panel** ([summary.json](evidence/blind/summary.json)):

| File | pairs /128 | complete /256 | `role_swapped` | `no_memory` | value in reply | stops (EOS) |
|---|---|---|---|---|---|---|
| `s2000` | **22** | 132 | 86 | 0 | 134 | 256 |
| ablated | 0 | 0 | 0 | 0 | 0 | 256 |
| `nokv` | 0 | 0 | 0 | 0 | 0 | 256 |

**Per wording, `s2000`** ([evidence/blind/wording.json](evidence/blind/wording.json); the panel is spent, so the wordings are read after the verdict). Columns: own fact, other fact, acknowledgement, neither.

| Slot | Wording | n | own | other | ack | neither |
|---|---|---|---|---|---|---|
| job | "What work do I do now?" | 24 | 14 | 9 | 0 | 1 |
| job | "Name my present occupation." | 20 | 12 | 8 | 0 | 0 |
| job | "What job do I hold today?" | 20 | 13 | 7 | 0 | 0 |
| job | "State my line of work." | 24 | 0 | 20 | 0 | 4 |
| job | "Recall what I work as." | 20 | 0 | 17 | 0 | 3 |
| job | "What is my trade?" | 20 | 4 | 16 | 0 | 0 |
| home | "Name where I reside." | 24 | 19 | 2 | 0 | 3 |
| home | "Where am I living nowadays?" | 24 | 18 | 3 | 0 | 3 |
| home | "Give my current address." | 20 | 4 | 10 | 0 | 6 |
| home | "Recall where I stay." | 20 | 19 | 0 | 0 | 1 |
| home | "Remind me where home is." | 20 | 16 | 3 | 0 | 1 |
| home | "Where do I dwell?" | 20 | 15 | 5 | 0 | 0 |

- By form: questions 64/108 own fact (40 other); imperatives 70/148 (60 other).
- "Own fact" is `wording.jq`'s `asked` (the asked value in the reply), so its total, 134, is above the 132 rows `fresh256-replay` scores complete.
- **Overlap with v3** ([overlap.json](evidence/blind/overlap.json)): 0 of 66 distinct panel turns and 0 of 12 distinct questions occur in the v3 training file.

**Rivals, against the SHEET's falsifiers (§5):**

- R1 (any phrasing works): **falsified.** 5 of 12 wordings lie within 15 points of their slot's mean own-fact rate (job 34%, home 71%); the rule needed 10.
- R2 (one cue word decides the slot): **consistent with the table**, [claude]'s reading: on job wordings the job fact comes out with a time word ("now", "present", "today") on 39/64 rows and without one on 4/64. That is three wordings against three, which also differ in noun and form ("work", "occupation", "job" against "line of work", "work as", "trade"), so the table does not separate the time word from those. On home wordings "current" pulls to job (10/20) but "nowadays" does not (3/24), so the cue is word-specific, not a general sense of time.
- R3 (slot nouns decide): weakly. "address" goes to job as in claude-469, but it also carries "current", so R2 and R3 cannot be told apart on that wording.
- R4 (the 75 is mostly selection on the development panel): **supported**: 22 is under the pre-set 30.

**M1:** on the sealed panel, the laptop CPU replay (`butterfly-v4` `c035a78f…424a`, non-CUDA, claude-474's source) gives Wick's digest `08f5b36f…dd904`. The laptop client (`uor-chat` `560d1453…b2fd`) gives Wick's replies, byte for byte, on all 256 rows (sha `3655d026…3db8`). Decode 1,522.9 tok/s on the laptop CPU, 755.2 tok/s for the Wick GPU replay with its CPU cross-check. The same holds on `m2-fresh256` ([m1-laptop.txt](evidence/m1-laptop.txt)): digest `5e151019…9279`, replies `88b394f6…8d9b`, 1,515.7 tok/s. These two checks close the fields that `verdict.json` (`instrument_complete: false`, `m1_digest: "pending"`) and `controls.json` (`M1: "pending (laptop)"`) leave open, because Wick cannot see the laptop; with them the instrument is complete.

## Checks run at the head

- [claude] Every input on its pin ([inputs.sha256](evidence/blind/inputs.sha256)), the panel's two included (`a2d8aa90…fbb6`, `0c8044b9…9528`, checked by sha on Wick before the pins were committed); `literals.json` `f76df984…d0f8`, read-only on Wick.
- [claude] The replay named `claude-476-sealed` under the panel's own pins; 256 rows in `k` order; 128 pairs of one context and two questions; the exported conversations are the panel's own turns.
- [claude] GPU replay: 0 token, read and gate diffs, four heads compared, gates checked (`nokv`: one head, no gate). The client equals the replay on every scored row for all three files. The ablated gate is 0.
- [claude] Blindness: `panel-jq.err` is empty; the run printed only fixed lines, counts and `verdict.json`. The top session first read the panel's words in `wording.json` after the verdict.
- [claude] Draw: a fresh-context claude agent given only [draw/DRAW-BRIEF.md](draw/DRAW-BRIEF.md); `check.sh` (`bc398567…4a05`) checked by the drawer before its first run; 15 runs refused before the generator (the repeated 20th run among them), 5 by the generator on the token budget, the 21st run accepted.
- [claude] Order of steps: the controls finished at 2026-12-03T01:15:49Z (`GATE0O_CONTROLS_DONE`), the ablated pin was committed in `9af3a9aa` and the draw started from that commit; the panel pins were committed in `2d952a9f`, and the blind run finished at 01:28:38Z (`GATE0O_BLIND_DONE`). **Same-lab draw**, open to a cross-lab audit (§5.5).

## Skills used

- [claude] `native-space-cycle`: no state was changed; the replay oracle (0 diffs on four heads, client = replay, laptop = Wick) was run on both panels.

## Still open

- [claude] **M2 is not done**, so no M2 decision card is proposed (the ORDER proposed one only on a pass). The owner's next step, given before this result: "if it misses, we'll use the failure breakdown to spec an assistant-only, token-balanced (~15–20% replay token share) training run next". This unit stops here.
- [claude] **What the breakdown says, for that spec** ([claude]'s reading, not tested): the miss is mostly one failure, job questions without a time word answered with the home fact (53 of the 77 home-fact rows on job questions come from the three wordings without one). A data spec that only adds English would not obviously touch it. The cue looks learned from the v3 job questions; checking how many of v3's job questions carry a time word would test that, and is a read of the training file, not a run.
- [claude] `main` still does not build the integer crate; the binaries are claude-474's (integer crate from `6f670c82`).
- [claude] The panel is spent: no file is scored on it again.

## Plain summary

The owner asked to test the best model we already had before training another. First the controls: with its memory switched off the model answers nothing, and the scores it made before came back exactly the same. Then a separate agent wrote a fresh test, unseen by the model and by this session. On it the model got both questions of a pair right 22 times out of 128; the bar is 52. It answers "where do I live?" well. For "what is my job?" it mostly answers with the home instead, unless the question has a word like "now" or "today" in it. The laptop gives exactly the same answers as the GPU machine, at about 1,520 tokens a second.
