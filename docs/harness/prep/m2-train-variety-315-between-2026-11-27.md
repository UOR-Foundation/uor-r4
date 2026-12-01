# Prep sheet: 315 between the asked opening and the reply, in the variety TRAIN of the named reader `n2rf1`, trained and read on wick's 4090 (m2-train-grounded-replies, claude-447, 27 Nov 2026)

Lab: claude. Machine: wick, Casey's own RTX 4090, bare metal. No rental. Milestone: M2 (#2030). Casey's words in chat: "Plan that sheet", in answer to "Plan the sheet for a variety TRAIN where 315 stands between the opening and the reply?" (the other choice was "Plan both arms"). The plan, guesses and rules are in [NATIVE-CHECK.md](../../loop/tasks/m2-train-grounded-replies/claude-447/NATIVE-CHECK.md), section "315 between the opening and the reply".

## The question

`var` is `n2rf1` trained on the variety TRAIN (notebook row 176, reader `f63e56e0836f`). It loses 18 home rows on each of `m2-reply512`, third same and third stated that `ctl` answers.
- Row 177: those are exactly the home rows where 315, the last id of the home reply opening, stands again after the asked statement's opening. It stands either in the asked value, or in the other told turn when the asked turn comes first.
- Row 179: on all 54, the row that answers the first value place ranks the narrow reply-anchored pointer (back 128, ahead 1, not wide) first, by its right count alone, with no wrong read. On 39 of the 54 (9, 15 and 15), `Copy` and the wide pointer are read and name the wanted id, also with no wrong read.
- In `var`'s TRAIN, no value holds 315, so the narrow pointer never meets a later 315 there.

So: a TRAIN can draw 315 into values, so that it sometimes stands between the asked opening and the reply. Does that TRAIN give the narrow pointer wrong reads, put `Copy` or the wide pointer first, and so win back those rows, without losing what `var` answers now?

What this sheet does not claim, whatever the result:

- **No milestone number moves.**
  - Every panel read here is a development panel, read many times by this unit's readers.
  - `m2-fresh256`, `m2-fresh256b` and `m2-fresh256c` are spent and are not read.
- **The rate is tuned to the bar panels.** The share of 315 among the value ids of the three bar panels' references (ids and counts only) set the number of 315 entries added. That is 72 of 8,424: 24 of 4,104 on `m2-reply512`, and 24 of 2,160 on each third panel.
- **One TRAIN draw (seed 1).** The case skeleton is `var`'s, but the value ids are drawn anew:
  - Every `below` call takes the next word of the same splitmix64 sequence, whatever its bound, and the number of calls a case makes does not depend on the pool. So each case's value lengths, openings, order of told turns, asked role and question come out as in `var`'s draw.
  - Only the value ids differ: each is the same word taken mod 2,464 instead of mod 2,443.
  - No spread of the variety stream across draws is measured. `won.jq` counts which of the lost rows come back, by row number, and it reports the rows that change the other way beside them.
- **No no-memory control.** The reader is memory. The comparison is reader against reader with the same binary and choices; the grammar's pool is the only change. The panels with values exchanged (`swapped`) and with the asked statement left out (`untold`) are the controls: on them any exact reply is wrong.
- **One id.** Only 315 is added. The 15 lost rows with no read slot naming the wanted id (9, 3 and 3) get no reader from this change.
- **Only `n2rf1`, in order.** The order-free and carry readers are not covered.

## Base artifact

No model file is loaded as a starting point. One reader (`v315`) is counted from a TRAIN stream in this run. `var`'s file is read again, not retrained. The pins:

| | sha256 |
|---|---|
| `runs/conj/bin/conjunction-probe-v106` | `5676c369c6e2d9317e850c694701539b430a0c329714ba738ac8fe32960a5c4e` |
| `runs/conj/bin/conjunction-probe-v117` (slot traces only) | `824358bc602b2b81c98b86967a95c2a7a75cf67ca2465b84376e024a57afbef7` |
| `data/seed1-trunk-key.json` | `05df76adf8827f0861af6fb47df6f59dce12c77aac4b0166888f776c755af6c4` |
| `data/m2fmt/m2-grammar.json` (base grammar) | `90429301dccbf2e1b9c1594fb9869c7b285e61f137beffe6008392e5a4ba32c4` |
| `data/m2fmt/tokens.u16` (base stream) | `bfbf581256a1ef332c005134cfaeefc3bcd0d9653281fa248cab84c0bc0bfc24` |
| `data/m2fmt/response_mask.u8` | `89e0732b5858363e31a9729627e55e775107ababd4fda19ecc55e2aa9cb47e0f` |
| `runs/c447/var1/var-grammar.json` (the variety grammar) | `a7825f4e3490d7727d7bc2e0e1472ce624d6e9bc90155571ef29ddc8f996f424` |
| `data/m2fmt-var/tokens.u16` (the variety stream) | `9d75fe250be3a78521ae4b517ccafb8cb240086d16ff45a0046ea65e41e61b4c` |
| `data/m2fmt-var/response_mask.u8` | `381ff6a73bdbdae998347708afdf84e14bc976ba74d9f5ce4875907b06d2f003` |
| `runs/c447/var1/var.uorrdr` (`var`) | `f63e56e0836f408d03d3bf9441237802336972e88236894ff9653950add69ab0` |
| `v315-grammar.jq` | `0d56ec566ef233694a2ddd88f836c58081cb4d07cfee5f019f2f294af1c0d889` |
| `v315-check.jq` | `b7a93185e07960749a9ff846e686e884b746134fb5f8c5aff125bb631f2fd9b2` |
| `won.jq` | `0b35a4915b9ee43ffd71a1e91cd8ba7bda7a4f0b4c9a7ff062d230d07a1bab45` |
| the 315 grammar the run writes | `fba07bc0c35b6a79ebc73066e67761365ab15a6e12a4a0af39bee3420e1d7d37` |
| `pins.sha256` (55 rows: every row above but the 315 grammar, `var1`'s fifteen `var` reads and three `ctl` reads, the fifteen panels, the eight fixture files and the run script) | `9e8c6444b21e4c9f1450a21e0a70d2e95ee624e1275fb409ebdae81f7ea437ed` |
| run script `v315-run.sh` | `be79a6ab759ec30e60495d4f358112db70ae2a984972baaac2af522e74e61afa` |

**Reader choices** (`v315`, as `var`):
- vocabulary 4096, window 192, reply limit 48, BOS 0, EOS 1, 8 slots;
- no suffix orders, `1`, no token codes, pair stand, open forms;
- host `precise,across,named,replyfirst1`, GPU `inorder,named,replyfirst1`;
- keyed `frame+frame/hwarq` by the trunk key.

These are `runs/c447/var1/var1-run.sh`'s choices.

**Code.** No build and no source change. The reader's native state, shared operator path and replay oracle are those of the unit's NATIVE-SPACE.md. The oracle here: the GPU-trained bytes equal the host's, and each GPU read equals the host replay.

## Data split

- **TRAIN `v315`.** 20,000 cases, seed 1, drawn by `conjunction-probe m2-format` from the 315 grammar with an empty case list. The draw reads no case; the case list only fills `panel.json`.
  - The 315 grammar is the variety grammar with 21 more value-pool entries, each 315 (`v315-grammar.jq`).
  - `m2-format` draws each value id as `pool[below(pool.len())]`, uniform by pool place (`conjunction-probe.rs` 246–248). So 315 is drawn at 21 of 2,464 places, 0.85%.
  - 21 is the whole number nearest to the bar panels' share of 315 (72 of 8,424 value ids) on a pool of 2,443 plus the added entries.
  - The variety pool holds 2,443 distinct ids, none of them 315. Replacing entries would keep every value id but the replaced ones, but it would take those ids out of TRAIN's values. So the change appends.
  - `v315-check.jq` checks that the 315 grammar equals the variety grammar but for the pool, and that the pool is the variety pool followed by 21 entries of 315. Facts, checked on wick through pipes before this sheet: pool 2,464; 18 home openings, 10 of them ending in 315; 0 of 315 in the variety pool.
  - The draw is known before the run. The stream was drawn once by v106 in a wick temp folder outside the run folder, then removed. Against the variety stream:
    - same mask, byte for byte (`381ff6a73bdb…`), and same 1,685,334 tokens;
    - 387,898 token places differ, all value ids;
    - 3,376 of those are now 315, so 22,113 places hold 315 there against 25,489 in the 315 stream;
    - tokens sha256 `e48f0736e115…`.
    The run draws it again and prints the same comparison (step 5).
  - Expected from the draw (arithmetic, not measured): a value of n ids holds 315 with chance 1 − (2,443/2,464)^n, about 5.3% over n from 1 to 12. A home-asked case has 315 between the asked opening and the reply when its home value holds it, or when the job turn is told after it and its value holds it: about 8%.
  - The value places are about 19.5 a case: two told values of 6.5 ids on average, and the reply repeats the asked value (`reply`, `conjunction-probe.rs` 154–159). That is 390,000 in all, and 390,000 × 21/2,464 ≈ 3,324, against the 3,376 seen.
- **The control reader `var`.** `runs/c447/var1/var.uorrdr`, read again on the same fifteen panels. Its reply ids are compared with `var1`'s reads.
- **Panels.** The fifteen of `var1`:
  - `m2-reply512`;
  - blind and third, each same, s, swapped, untold, q and qs;
  - `runs/c447/stated1/{blind,third}.swapped.stated.json`.
- **Bar panels.** `m2-reply512`, third same and third stated, each with 18 lost home rows: home reply opening, `var` not exact, `ctl` exact, by `var1`'s reads.
- Nothing of the D87 corpus is read. No sealed panel is read.

## Steps

One script on wick, `runs/c447/v315/v315-run.sh`. The laptop copy, not committed, is `local/c443/r121/v315-run.sh`. It runs in the new folder `runs/c447/v315`, and it refuses an existing `inputs.sha256` or an existing `data/m2fmt-v315`.

1. **Pins.** Hash every file `pins.sha256` lists. `sha256sum -c pins.sha256` prints `PINS OK inputs`, or the run stops. A GPU reading that is not a number stops the run, and every stop also prints on stderr.
2. **Recipe.** `m2-format` with no cases, 20,000 cases at seed 1:
   - the base grammar must make `data/m2fmt`'s tokens and mask again, byte for byte, `RECIPE OK base`;
   - the variety grammar must make `data/m2fmt-var`'s again, `RECIPE OK var`;
   - or the run stops.
3. **Grammar.** Write the 315 grammar with `v315-grammar.jq`. Its sha256 must be the pin (`PINS OK grammar`), and `v315-check.jq` must give `ok` true, or the run stops.
4. **The counting program.** `won.jq` must give the laptop's outputs byte for byte on six hand-built rows (`fx-*.json`, one set with a wrong printed count, which must give `ok` false). On each bar panel it must give the known answers from `var1`'s own reads:
   - `var` as the arm: 18 lost home rows, 0 won back, 0 new losses, 0 other wins;
   - `ctl` as the arm: every lost row won back, 0 new losses;
   - or the run stops (`FIXTURES OK`). The same checks passed on wick through pipes before this sheet.
5. **Stream.** `m2-format` of the 315 grammar, no cases, 20,000 cases, seed 1, into `data/m2fmt-v315`; hash it. Printed only:
   - whether its mask is the variety stream's (`MASK SAME AS var`);
   - the count of 315 in it and in the variety stream;
   - the token places where the two streams differ, and how many of those are now 315.
   The UORT header is 64 bytes (`uort_bytes`, `carrier_fresh.rs` 23–34): 64 + 2 × 1,685,334 = 3,370,732, the variety stream's size.
6. **Control first.** `reader-gpu` of `var`'s file on the fifteen panels. Each read's reply ids are compared with `var1`'s read of the same panel (`same_replies_as_var1`). A read that exits non-zero or gives `equal` false is logged and does not stop the run. The Bar's valid run then fails on the printed line.
7. **`v315`.** As `var1-run.sh` trains `var`:
   - `reader-save` on the host;
   - `reader-gpu-train` against that file, which exits with an error unless every form, held row, slot and pair row equals the host's;
   - `reader-gpu` of the GPU-written file on the fifteen panels, each read exiting with an error unless `equal`. A failed read is logged, as in step 6. If the train did not exit 0, the run stops and nothing is read.
   - The run waits while another job holds more than 6 GB of the GPU.
8. **Rows won back.** `won.jq` on `v315`'s read of each bar panel, against `var1`'s `var` and `ctl` reads:
   - exact counts recomputed from the reply ids, each checked against the printed count;
   - lost home rows, won back, new losses (`var` exact, `v315` not), other wins;
   - the row numbers of the lost rows and of those won back.
9. **Slot traces.** `conjunction-probe-v117 slot-trace` of `v315`'s file on the three bar panels (limit 48, control place 3), saved only.
10. Hash every output. Record the counts in NATIVE-CHECK.md and the notebook.

## Bar (pre-registered)

**A valid run** shows all of these:
- `PINS OK inputs`, `RECIPE OK base`, `RECIPE OK var`, `PINS OK grammar` and `FIXTURES OK`;
- the host save exiting 0;
- the GPU train exiting 0, with `equal`, `host_trained_bytes_are_the_file`, `gpu_reader_bytes_are_the_file` and `gpu_reader_bytes_are_the_same_on_a_second_run` all true;
- every read exiting 0 with `equal` true;
- `ok` true on the three `won` lines.

**Not a count.** A parity failure (GPU-trained bytes or a GPU read that is not the host's) is Not PASS. It is a finding for the finite kernel tests, not a count, and it is not run again under this sheet. A crash, a refused folder, a pin, a fixture or the 12-hour wait is an instrument stop and gives no count.

The counts are `gpu_count.exact` of 512; "won back" is `won.jq`'s `won`.

- **Control first.** `var` read again should give `var1`'s reply ids on all fifteen panels, and so `var1`'s counts:
  - `m2-reply512` 488;
  - blind same 512, s 199, q 48, qs 7, stated 512;
  - third same 492, s 390, q 8, qs 1, stated 492;
  - 0 on the four swapped and untold panels.
  - A difference is reported first, as a finding of the binary or the script. The comparison then uses the counts read again. `won.jq` keeps `var1`'s reads.
- **Cost.** `v315` more than 16 under `var` on any of `m2-reply512`, blind same, blind s, blind stated, third same, third s and third stated; or `v315` above 0 on any swapped or untold panel. Cost is Not PASS, and it is reported before any gain.
- **PASS** needs all of:
  - no cost;
  - won back at least 6 on `m2-reply512`, 10 on third same and 10 on third stated: two-thirds of the 9, 15 and 15 lost rows where row 179 found `Copy` naming the wanted id;
  - `v315`'s count at least `var`'s plus the same number on each of the three (6, 10, 10). Here, and in Cost, `var`'s count is the one read again in step 6. It equals `var1`'s unless the control-first line says otherwise.
- **Partial.** Neither cost nor PASS, and won back summed over the three bar panels at least 13, a third of those 39.
- **None.** Otherwise.
- **The cause of a None** (L-007). `v315`'s saved traces are read on the host afterwards.
  - If the row answering more than half of the 54 lost rows still holds the narrow pointer with no wrong read, the change did not reach those rows. That is a finding of the draw, not of the mechanism.
  - Otherwise the TRAIN change reached them and did not win them back, for this configuration.
- **No bar of their own.** The q and qs counts, new losses, other wins, the 315 counts and the slot traces are reported only.

## Minimum test power

- **Items.** Each panel holds 512 prompts in 32 bases of 16, so it is closer to 32 independent items than to 512.
- **The rows the bar reads.** The lost home rows are 18 a bar panel, 54 in all.
  - On 39 of them (9, 15, 15), `Copy` and the wide pointer are read in the answering row and name the wanted id, with no wrong read (row 179). PASS asks two-thirds of those on each panel.
  - The other 15 have no read slot naming the wanted id. This change gives them no reader, so the bar does not count on them.
- **Reach, from `ranked` (arithmetic, not measured).** The narrow pointer counted 206 to 276 right reads in those answering rows; `Copy` counted 58 to 83.
  - 2 or 3 wrong reads on the narrow pointer would put a slot with no wrong read first.
  - About 8% of the home-asked cases is 16 to 22 wrong reads, if those cases reach the same rows.
  - Whether `Copy` and the wide pointer also meet wrong reads is not known before the run.
- **Spread seen.** `n2rf1` on the base grammar gave the same counts on TRAIN seeds 1 and 2 on `m2-reply512`, third same and the stated panels (512 each); blind q moved from 76 to 60. The variety stream has no second draw.
  - Here the case skeleton is held: only value ids are drawn anew.
  - `won.jq` names the rows, so a gain that is churn shows as other wins and new losses beside it.
- **No power** on the 15 rows without a reader, on a second draw of the 315 stream, or on the sealed panels.

## Cost

- **Host.** Three `m2-format` draws (seconds each), one host save and the host train inside the GPU command (`var1`'s `var`: 17.7 s), the counting programs, and three slot traces of under a second each.
- **GPU.**
  - One `reader-gpu-train` command, which trains `n2rf1` on the GPU three times (the file, a second run and a control). `var1`'s `var` command took 533 s of kernel time.
  - Thirty reads of seconds each.
- **Total.** Under 40 minutes of the shared 4090, $0, no rental, plus any wait for another job. The run waits while another job holds more than 6 GB of the 24 GB card.

## Stop rule

One pass of steps 1 to 10. A tooling stop gives no count. It may be repaired and the whole script run again in new folders (`runs/c447/v315b`, `data/m2fmt-v315b`). Every run and its outcome is recorded, and no run writes into an earlier run's folder. A change to the grammar, the reader, the panels or the bar needs a new sheet.

What each outcome unlocks:
- **PASS.** A sheet for the other step of row 179: home openings that do not all end in 315, so that place 2 is read from a place for the 15 rows without a reader, as its own arm against `var`. A second draw of the 315 stream comes before any claim beyond this draw.
- **Partial.** A host read of `v315`'s saved traces: which lost rows' answering row now ranks `Copy` or the wide pointer first, and with what counts. No train.
- **None.** The cause read above, from the saved traces. If the change did not reach the rows, a host count of 315-between cases per answering row in the 315 stream comes next. No train.
- **Cost.** A trace of `v315`'s new losses against their answering row's first slot, before any other plan.

Fitness read. Read 1 was by a fresh-context reader that is not the author (same lab).
- It read the sheet, the script, its pins, the three jq programs and the fixtures, the source of `m2-format`, and the usage of `reader-save`, `reader-gpu-train`, `reader-gpu` and `slot-trace`.
- On wick, read-only and through pipes only, it read the staged folder, the pins and `var1`'s reads.

Verdict: FIT WITH NOTES, no blocker.

What it confirmed:
- All 55 pins match on wick, and the 14 laptop files match. The staged folder holds only the staged files, and neither output path exists.
- Through pipes, the grammar hashes to the pin and its check gives `ok` true.
- The script follows the steps in order, with the stop conditions the valid run needs. Its argument orders match `var1-run.sh` and the usage strings. `panel()` maps the fifteen tags to the fifteen pinned panels.
- `won.jq`'s fixture outputs check by hand. Its known answers on `var1`'s reads hold; with `ctl` as the arm the other wins are 6, 2 and 2.
- `var1`'s counts are the control-first list.
- The thresholds are consistent and can be decided from printed lines.
- No sealed panel and no D87 path is read, and the rate's source is disclosed.

Its four notes are written in above:
1. A failed read is logged and does not stop the run (steps 6 and 7).
2. In PASS and Cost, `var`'s count is the one read again.
3. The 19.5 value places a case: the reply repeats the asked value.
4. The 64-byte UORT header.

Changes after the read, which the reader did not see:
- **The draw.** The reader took "a longer pool redraws the stream" as written. The author then found that each case's skeleton is `var`'s and only the value ids are drawn anew, by the source and by one draw in a wick temp folder: same mask, 387,898 places differ, 3,376 more 315s. The sheet now says so.
- **Step 5** prints the mask comparison and the differing places. The script's and the pins file's sha256 above are those after this change.

Not checked by the reader:
- the plan section in NATIVE-CHECK.md (it worked from the sheet);
- that v106 and v117 match the current source beyond their usage strings;
- the GPU's load;
- the run itself.

Pre-run review (the author, claude). Passed:
- **Chain.** Row 177 found the lost rows are the 315-later rows. Row 179 found the narrow pointer first there with no wrong read, and `Copy` naming the wanted id on 39. This change is the one row 179's Next named, as the owner's single-arm choice.
- **Tools and inputs.** Every pin is checked on wick. v106 and v117 are the binaries `var1` and row 179 ran. Both output paths are free, and nothing is built.
- **Unlocks.** What each outcome unlocks is written in the Stop rule.
- **Fitness.** Read 1, with its notes written in.
- **Compute.** wick is Casey's own 4090: no rental, no lease and no pod cap. The run waits while another job holds more than 6 GB. When this was written, another process held 3.3 GB at full use, so the run shares the card.
- No milestone number moves.

No other lab has read this sheet.

TEST FITNESS: FIT - read 1, a fresh-context reader that is not the author (same lab, claude), with notes and no blocker; the notes are written in. No other lab has read this sheet.
