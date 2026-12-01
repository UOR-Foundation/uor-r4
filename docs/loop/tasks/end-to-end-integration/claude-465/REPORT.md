# REPORT: end-to-end-integration, claude-465 (the advancing copy's cursor logged, claude-464's `kv-ptr-adv` re-scored on Wick, no training): **reading B on 17 of 17 W word-boundary stops: the cursor is on the next word's first piece at full weight, the gate is as open as on copied steps, and the model chooses `.` anyway**

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #24. ORDER: [ORDER.md](ORDER.md). Sheet: [gate/SHEET.md](gate/SHEET.md) (FIT, non-author, one blocking finding fixed). Follows [claude-464](../claude-464/REPORT.md). Owner approval: "Yes, log the cursor" (2026-12-01T03:33:12Z).

## What did not work, first

- **[claude] No reply got better, and none was meant to.** This unit trains nothing. W stays 8/64, M 33/64, P and Q 0. The M2 headline is unchanged.
- **[claude] The copy does not lose its place; it loses the vote.** At every stop the sheet graded, the cursor holds the right next piece, and the reply still ends with `.`. Everything the advancing copy was built to do happens, and the reply still stops. The fix is not in the cursor.
- **[claude] What the head scores at the stop step is not logged.** The replay records the chosen token, the reads, the cursor and the gate, but not the head's own score for `.` against the copied piece. So this unit shows the copy votes are outweighed. It cannot say by how much, or whether `.` wins on the head alone.
- **[claude] The sheet's gate rule is loose.** "Open" means at least half the reply's earlier median gate. Every stop clears it by far: the ratio is 0.91 to 1.07. The rule could not have separated a mild gate dip from no change. The ratio range is reported for that reason.
- **[claude] The sheet's first version could place a stop step in the wrong row without any check failing.** The non-author review caught this ([SHEET §8](gate/SHEET.md)). The stop step must now reproduce the reply's own text. All 38 cut replies located with 0 unlocated, both before and after the fix.
- **[claude] One M reply has an empty cursor** at its stop ("zoehem", expected "zoehemera"). It is the only `A_empty` in 38, and it is not in the graded population.

## What changed

- **`claude-457/butterfly-v4/src/gate0.rs` (logging only).** `Reply` gains `cursors`: at every step, the advancing copy's cursor (`KvStepCache.cursor`), mapped to passage positions as the picks are. Each per-step read row gains `gate` and `cursor` (position, token, Q15 weight). The cursor is kept out of the replay digest.
- **`claude-465/gate/`:** [`SHEET.md`](gate/SHEET.md); [`run.sh`](gate/run.sh), which runs the replays, checks every instrument condition and writes the verdict; and [`stops.jq`](gate/stops.jq), which finds the reply kind, the stop step and the class.
- **[`evidence/run1/`](evidence/run1/):**
  - `verdict.json`;
  - `stops-W.json` and `stops-M.json`, every cut reply with its stop-step row;
  - `run1.log`, `inputs.sha256` and the GPU before/after CSVs.

  The four replay JSONs (about 1 MB each) stay on Wick under `~/work/claude/c465/run1`.

## Measurements

- **The graded result** ([`verdict.json`](evidence/run1/verdict.json)): of the 17 W word-boundary stops, 0 have an empty cursor (`A_empty`), 0 point off the next text (`A_off`), and 17 point at the next word's first piece (`B_on_next`). 17 of 17 have the gate open. **Reading B, "gate open, head wins"** (SHEET rules 3 and 5).
- **All cut replies, by class at the stop step** (W graded; W mid-word and M reported):

  | Set, kind | n | `B_on_next` | `A_empty` | `A_off` | gate open (of B) |
  |---|---|---|---|---|---|
  | W, word boundary | 17 | **17** | 0 | 0 | 17 |
  | W, mid-word | 13 | 13 | 0 | 0 | 13 |
  | M, word boundary | 1 | 1 | 0 | 0 | 1 |
  | M, mid-word | 7 | 6 | 1 | 0 | 6 |

- **[claude] The stop steps all look alike** ([`stops-W.json`](evidence/run1/stops-W.json), [`stops-M.json`](evidence/run1/stops-M.json)):
  - All 38 cut replies choose `.` at the stop step.
  - 37 of 38 cursors hold one entry at weight 32,768 (Q15 one) on the expected next piece. For example, "The answer was dedicate." has its cursor on ` o` of ` ochraceous`, and "Milo named the boat pyrid." has it on `in` of `inium`.
  - The gate at the stop step is 14,569 to 17,124 (0.44 to 0.52 of one). That is 0.91 to 1.07 times the median gate over the same reply's earlier, correctly copied steps.
  - So neither the cursor nor the gate changes at the step where the reply ends.
- **[claude] Where the replies stop (a reading, not a sheet test):** many cut prefixes are themselves word-like: "dedicate", "change" (for "changeful"), "moose" (for "mooseberry"), "fest", "acrobatic". That fits a head that prefers to close the sentence once the emitted text looks complete. The head's scores were not logged (above), so this is not shown.

## Checks run at the head

- **`run.sh` instrument gates on Wick, all passed** ([`run1.log`](evidence/run1/run1.log)):
  - the checkpoint is claude-464's `kv-ptr-adv` (sha `9485aacf…28f9`), and the tokenizer is pinned;
  - W, M, P and Q each have 0 GPU token, read and gate diffs (9,610, 9,036, 11,478 and 11,478 positions);
  - each `replay_digest`, `fact_hits` and `value_copied` equals claude-464's: W `a5042fb2…b6a3` 8/8, M `d5f235c7…53e3` 33/36, P `8b675b8c…611c` 0/0, Q `abf2eef3…7c83` 0/0;
  - the cursor fires on 571 W read rows;
  - the cut populations equal claude-464's (W 17 + 13, M 1 + 7), with 0 unlocated stop steps.
- **Laptop CPU replay** (non-CUDA build of this branch): the W and M digests equal claude-464's and Wick's (SHEET §2).
- `cargo test --release` in `claude-457/butterfly-v4` (non-CUDA): 22 passed.

## Skills used

- `native-space-cycle`: the replay is bit-identical across CUDA, the Wick CPU and the laptop. The new field is a pure read of state the digest already pins.
- **Pre-registration (§4.5):** the sheet, `run.sh` and `stops.jq` were committed before any stop-level value was printed. Only the populations and the liveness count were seen. The fresh-context non-author review was NOT FIT on one blocking finding (no check on where the stop step lands). That was fixed, its negative gate was re-run, and the sheet was rated FIT.
- **Rivals, as the sheet set them:**
  - **R-A (cursor lost at the space):** falsified, 0 of 17.
  - **R-B1 (the head out-votes an open gate):** supported, 17 of 17.
  - **R-B2 (the gate closes at the word end):** not supported. The gate holds at 0.91 to 1.07 of the reply's copied-step median.
- **L-007:** every instrument check passed before the reading was taken.

## Still open

- **The sheet's §6 branch that applies is "B, gate open".** It says the next step is a design unit on the balance between the copy votes and the head at a word boundary, not a run. **[claude] One step is proposed to the owner in the PR, not run:** a CPU design unit that logs the head's own score for the chosen token and for the cursor's piece at each step. It would then give the gate a cursor-aware input, so the copy can win where a live full-weight cursor exists. That design would be tested only by CPU loss equality and a planted-span case, with no training.
- **No variant was run.** The abandon rule ends the unit after this report.
- **P and Q stay at 0.** That is claude-462's R3, a missing reply frame for new prose, which this unit does not touch.
- The panel instrument from claude-461 is unchanged. The D94 freeze stays.

## Plain summary

The last run taught the model to copy two-word answers but it often wrote the first word and stopped ("dedicate ochraceous" → "dedicate."). There were two possible reasons. Either the copy lost its place at the space, or it knew the next word but the model chose to end the sentence anyway. This run changed nothing in the model. It only recorded where the copy pointed at every step and re-ran the same answers on the GPU, with the same results to the last bit.

In all 17 such answers, the copy was pointing exactly at the start of the next word, at full strength. The gate that mixes the copy in was as open as on the words the model did copy. The model still wrote a full stop. So the copy works; it is being out-voted at the moment the answer looks finished. The proposed next step is a design change that lets a live copy count for more, built and tested on the CPU before any training.
