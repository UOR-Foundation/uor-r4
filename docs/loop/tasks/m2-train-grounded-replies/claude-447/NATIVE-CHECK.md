# Native-space check of the trunk-keyed reader, claude-447 (D85)

After the owner's "Native-space check" [claude]. The check the skill
`.agents/skills/native-space-cycle/SKILL.md` asks for, against the five items
of [NATIVE-SPACE.md](NATIVE-SPACE.md). Written before any build or run on
wick; the result is added below it.

## What is not true, known before any run

- **The replay oracle never ran on a trunk-keyed reader.** `reader-replay`
  took no trunk and read the served file alone, which a trunk-keyed file
  refuses. Rows 100 to 107 compared the GPU to the host and files to files;
  none ran item 3's oracle. The source here lets it run.
- **The installed `uor-harness` runs 0 rules for
  `harness.native_space_contract`.** The rule is in this branch's source; the
  check below uses a build of that source.
- **Item 2 names a portable runtime (`uor-r4-reader-runtime`, host and
  `wasm32-wasip1`) and `discrete_d11`.** This branch has no such crate. The
  trunk-keyed reader has two implementations, the host Rust and the CUDA
  kernels; no WASM or browser build reads it.
- **Item 5 names a new kind `UORRDR06`.** What was built is `UORRDR05` with a
  digest that names the trunk tables, what the other keys are read from and
  the key marks. The design page was not followed to the letter; the refusals
  it asks for are tested (`saved.rs`).
- **Still token ids:** a reply's ids and a slot's token (the output, as item
  1 says), and a pointer's value compare in training.
- **No gradient and no whole-state save,** as NATIVE-SPACE.md says: learning
  is counting.

## Source

`conjunction-probe reader-replay` takes the trunk argument of `reader-save`
as a last, optional argument. TRAIN keys the reader in memory as that
argument says; the served reader is read from the file beside the bare trunk
tables, as `reader-replies` reads it, so how it is keyed comes from the file
alone. The report adds the trunk's SHA-256, the key marks and whether the
file alone, with no trunk, is refused. No reader code changes.

## Checks and what I expect

1. `uor-harness check --only harness.native_space_contract`, built from this
   branch: run on the laptop before this page, 1 rule, 0 failed.
2. `reader-replay` on wick's host over the M2 stream and `m2-reply512` (512
   prompts, raw `u32` words, 36 a step), for the token reader (a check of the
   changed command against claude-443's oracle) and the trunk-keyed `hwar`,
   `hwarq` and `hwarp` (rows 104 and 106 files). Expected for each: the
   reader TRAIN leaves in memory is the file byte for byte; 0 prompts whose
   served words differ from the trained; 0 prompts whose forced TRAIN read
   differs from the served; the three trunk-keyed files refused without the
   trunk. I rate all four readers passing on the first run at about four in
   five; the forced read has never run on a trunk-keyed reader.
3. The second implementation: the CUDA read and TRAIN kernels against the
   host, already measured (rows 103 to 106: 0 prompts whose step words
   differ, GPU-written bytes the host file). Not run again here.
4. The 94 conjunction tests, among them the refusal beside another trunk and
   `a_replay_compares_raw_step_words`.

## Result (row 108)

Wick, host only, binary `conjunction-probe-v85` (`6ee1c41d49b4`), run
`runs/c447/native1`; 94 conjunction tests pass. 512 prompts, 6,664 reply ids,
36 raw `u32` words a step.

| reader | key marks | TRAIN in memory is the file | prompts served ≠ trained | prompts forced ≠ served | refused without the trunk | served words |
|---|---|---|---|---|---|---|
| token `3de50f21a01c` | none | yes | 0 | 0 | not a trunk file | `440d7cd0df34` |
| `hwar` `eb0b7ac9abc8` | 45 | yes | 0 | 0 | yes | `96db1d40a0f8` |
| `hwarq` `d00b5e4a1965` | 173 | yes | 0 | 0 | yes | `96db1d40a0f8` |
| `hwarp` `8c815fdecec0` | 109 | yes | 0 | 0 | yes | `96db1d40a0f8` |

The forced TRAIN read left 0 steps unread on every reader. The served words
are the words the CUDA read kernel wrote in rows 104 and 106 (the same two
hashes), so the host oracle and the kernel agree through one hash.

What the oracle did not reach: the panel reads no ladder step (2,790 steps a
place's own row, 3,874 a shared row, 0 the ladder), so the coded pair rows of
`hwarq` and `hwarp` are in the bytes compared but in no replayed step; their
only read is row 106's ladder alone, GPU against host. One development panel.

Against the five items: 1 holds with the three token-id fields named above;
2 holds for the host and the CUDA kernels and is not met for a portable or
WASM build, which this branch does not have; 3 holds on this panel, less the
ladder; 4 holds (rows 105 and 106: GPU-written bytes are the host file);
5 holds as `UORRDR05` with the keyed digest, not as the `UORRDR06` named.

## A panel that reads ladder steps (after the owner's "Ladder-step panel")

Written before any read. Row 108 left the coded pair rows in no replayed
step, because `m2-reply512` reads none from the ladder. No new panel is drawn
and no source changes: the readers of row 108 and the binary `v85` read the
development panels of claude-443 that other hands worded (wick
`data/reword-blind-20261124/panels`, six, and
`data/reword-third-20261124/panels`), each read many times already and never a
bar. The sealed and spent panels are not opened. No count here is a milestone
number, and the exact counts on these panels are not the point: the steps by
kind and the comparisons are.

Reads: `reader-replay` on the host for the token reader, `hwar`, `hwarq` and
`hwarp` on every panel; then `reader-gpu` for the same on wick's RTX 4090,
when the card is free of other labs' work.

What I expect:

- I do not know that any of these panels makes the reader take a ladder step
  under a kept form; I rate at least one panel with one such step at about
  one in two. If none has one, this read says so and a panel must be made
  for it, which is a design of its own.
- Every reader on every panel: TRAIN in memory is the file, 0 prompts whose
  served words differ from the trained, 0 whose forced read differs from the
  served (about four in five).
- Where there are ladder steps, `hwarq` and `hwarp` may give other words than
  `hwar`; where there are none the three are one hash.
- GPU: on every prompt the kernel reads, the same words as the host, and as
  many ladder steps as the host; about three in five where ladder steps
  exist, since the coded ladder step was read on the GPU only alone (row
  106). A prompt with no kept form is not read by the kernel and makes
  `equal` false without a word differing; I count those apart.

## Result (row 109)

Wick, binary `conjunction-probe-v85` (`6ee1c41d49b4`, no rebuild), run
`runs/c447/ladder1`: 48 host replays and 48 reads on the RTX 4090, four
readers on twelve panels (512 prompts each; my plan commit said ten, it is
twelve). The readers read unrouted, as `reader-replay` and `reader-gpu` do;
the panels were made for the routed reader, so reply counts here do not
compare with earlier rows on them and none is given.

Steps under a kept form that no held row answered (the ladder names the
token), by reader, and prompts no kept form meets:

| panel | token | `hwar` | `hwarq` | `hwarp` | prompts with no form |
|---|---|---|---|---|---|
| blind q | 10,724 | 10,724 | 9,596 | 4,024 | 256 |
| blind qs | 4,269 | 4,269 | 4,158 | 2,689 | 256 |
| blind s | 4,096 | 4,279 | 4,279 | 2,657 | 0 |
| blind untold | 4,056 | 4,352 | 4,352 | 2,688 | 0 |
| blind same, swapped | 0 | 0 | 0 | 0 | 0 |
| third q | 11,712 | 11,712 | 11,400 | 3,264 | 256 |
| third qs | 4,303 | 4,303 | 4,225 | 2,639 | 256 |
| third s | 3,698 | 4,001 | 4,001 | 2,346 | 0 |
| third untold | 4,056 | 4,352 | 4,352 | 2,688 | 0 |
| third same, swapped | 0 | 0 | 0 | 0 | 0 |

- Host, all 48: TRAIN in memory is the file; 0 prompts whose served words
  differ from the trained; 0 whose forced read differs from the served.
  164,264 ladder steps under a kept form in all, 385,706 reply ids.
- GPU, all 48: 0 prompts read by the kernel differ from the host in any
  word; ladder steps 164,264 on the GPU and 164,264 on the host; 0 prompts
  stopped at the ladder; the ladder alone differs from the host ladder on 0
  prompts. On the 32 reads of panels where every prompt meets a form, the
  words hash is the host's and `equal` is true.
- `hwarp` gives other words than `hwar` on all eight panels with ladder
  steps; `hwarq` on the four q and qs panels only.

What did not hold, and limits:

- On the 16 reads of the q and qs panels, 256 prompts meet no kept form.
  The kernel does not read them, `equal` is false, and the report counts
  them as 256 prompts whose words differ (I wrote "without a word
  differing"). On the host the ladder alone names their 103,193 tokens;
  nothing on the GPU is compared with those.
- The forced read does not run the ladder: at a ladder step it carries the
  given token. So "forced is the served" tests the step's address and
  cursor there, and the ladder's choice is tested only by memory against
  file and by GPU against host.
- On the s and untold panels `hwarq` gives the words of `hwar`, so its
  coded pair rows decide no step there. The control that swaps the pair
  trust changes 0 prompts on the untold panels for the token reader, `hwar`
  and `hwarq`, and 2 to 17 on the others without the q word.
- Another lab's job was on the card during my reads (5,258 MiB in use at
  the start, under the 6 GB I wait at). My reads are kernels of a few
  milliseconds; I did not measure whether theirs slowed.
- No source change, no new test, the 94 tests were not run again.

## The kernel reads a prompt no kept form meets (after the owner's "Read no-form prompts")

Written before any build or run on wick. Row 109 left 256 prompts on each q
and qs panel that the kernel did not read. The host reads them from the
ladder alone (`Ladder::reply`), one step the words `3`, 34 times none, the
token.

Source: `reader_read.cu` reads such a prompt from the pair row and the copy
read, the `ladder_next` it already uses under a kept form, on the same
window, and writes those words. The status stays "no form" and a bit of the
fourth meta word marks the read (`Read::ladder_alone`). A reader whose
ladder has a suffix order above the pair still stops there with nothing
read. `reader-gpu` counts such prompts read, left unread and differing, the
no-form steps on both sides, and the pair-trust control over them; `equal`
now needs every no-form prompt read and equal. The routed batch reads the
status only and leaves such a reply unread as before.

Reads: the twelve panels of row 109 and `m2-reply512`, four readers, the
new binary.

What I expect:

- The 16 reads of the q and qs panels: 256 prompts read from the ladder
  alone, 0 differing from the host, `equal` true; in all 48 reads `equal`
  true and the no-form steps 103,193 on both sides (about seven in ten; the
  change passed only a type-check against a stub compiler, and no host code
  mirrors the kernel's loop, so a first build or run that fails is
  possible).
- The other 32 reads and `m2-reply512` give the words hashes of rows 109
  and 108; anything else is a fault of this change.
- The pair-trust control changes some no-form prompts on every q and qs
  read (about three in five).

## Result (row 110)

Wick's RTX 4090, binary `conjunction-probe-v86` (`96e3264f56c3`), kernel
`ec9f33ca9213`, run `runs/c447/noform1`; 94 conjunction tests pass. 52 reads:
four readers on the twelve panels of row 109 and on `m2-reply512`.

- All 52 reads `equal`: 0 prompts differ from the host in words, in reply
  ids or in the empty mark; 0 stopped at the ladder; 0 left unread.
- The 16 reads of the q and qs panels: 256 prompts each read from the
  ladder alone, 0 of them differing from the host. Steps of such prompts:
  103,193 on the host and 103,193 on the GPU. The words hash of each of the
  16 is now the host's of row 109.
- Ladder steps under a kept form: 164,264 and 164,264, as in row 109.
- The other 32 reads and `m2-reply512` give the hashes of rows 109 and 108
  (`440d7cd0df34`, `96db1d40a0f8`).
- Control: the pair trust swapped changes all 256 no-form prompts on each
  of the 16 reads.

All three expectations held. Limits:

- No host code mirrors the kernel's loop and there is no unit test of it;
  the check is these reads.
- A reader whose ladder has a suffix order above the pair still stops at
  such a prompt; none of the four readers is one, so that path was not read.
- The routed command still does not compare the steps of such a prompt, and
  the routed reader leaves such a reply unread: no routed reply changes.
- Another lab's job held the card when the run began (17,034 MiB in use);
  the script waited for under 6 GB before each read. I did not record how
  long it waited or whether their job slowed.
- The panels are development panels read many times; no reply count is
  given.

## The turned-tables control on `hwarq`: plan and expectations (before reading)

After the owner's "Read hwarq control". The decision card needs the
turned-tables control recorded for the candidate `hwarq` `d00b5e4a1965`; it
is in rows 103 and 104 for earlier arms only.

What is found before reading: `reader-gpu` runs this control on every read
and writes it in its report (`trunk_tables_turned_in_the_control`,
`control_prompts_differ_with_trunk_tables_turned`), so the 13 `hwarq`
reports of `runs/c447/noform1` (binary v86, row 110) already hold it. I
never copied the field into a row. No new build and no new GPU read: the
fields are read from those reports, for all four readers.

What the control is: every trunk table the reader lays out (steps, history,
tail, word, stand and pair codes) is turned by one id, all at once, and the
same kernel reads the panel; it counts the prompts whose step words differ
from the host's read of the unturned reader.

Expectations, written before the fields are read:

1. `hwarq` on `m2-reply512`: 512 of 512 prompts differ, with five or six
   tables turned. About eight in ten.
2. `hwarq` on each of the twelve panels: 256 of 256 differ. About seven in
   ten; a prompt read from the ladder alone with no coded key could stay.
3. The token reader has no such table: the field is null.

What this cannot show, whatever the count: it is a count of prompts that
differ, not a graded reply count, so it does not give the card's "under 13
of 128 pairs"; all tables are turned together, so it does not say which
table matters; and a renaming of ids passes it, so it does not show the
trunk takes part.

## The turned-tables control on `hwarq`: result

Read from the 52 reports of `runs/c447/noform1` on wick (binary v86
`96e3264f56c3`, kernel `ec9f33ca9213`, row 110's run), field
`trunk_keys.control_prompts_differ_with_trunk_tables_turned`. No build and
no GPU read was made for this; the report of `hwarq` on `m2-reply512` is
`8aa565e3b97b`. Every panel holds 512 prompts.

| Reader | Tables turned | `m2-reply512` | q and qs panels (4) | other panels (8) |
|---|---|---|---|---|
| `hwarq` | 5 | 512 of 512 | 512 of 512 each | 512 of 512 each |
| `hwarp` | 5 | 512 of 512 | 512 of 512 each | 512 of 512 each |
| `hwar` | 4 | 512 of 512 | 256 of 512 each | 512 of 512 each |
| token | 0 | none | none | none |

- Expectation 1 held: 512 of 512, five tables (the step table, and the
  tail, word, stand and pair codes; the reply so far is keyed by the frame,
  so there is no history code table, and the 64 by 64 composition table is
  not turned).
- Expectation 2 held as "every prompt", but I wrote 256 of 256: the panels
  hold 512 prompts, 256 was the count of prompts no kept form meets.
- Expectation 3 held.
- Not expected: `hwar` on the four q and qs panels differs on 256 of 512.
  Those panels have 256 prompts no kept form meets, and `hwar`'s pair rows
  are keyed by token ids, so I read the 256 unchanged prompts as those; I
  did not check prompt by prompt that they are the same 256.
- My card and its review were both off on one point: the review's fix says
  row 110 "has no such control". The row records none, but row 110's run
  made it for every reader; so did the runs of rows 106 to 109.

Limits, unchanged by the count: prompts that differ, not graded replies, so
this is not the card's "under 13 of 128 pairs" and no reply count under
turned tables exists; five tables turned together, so it does not say which
one matters; a renaming passes it, so it does not show the trunk takes
part; development panels read many times.

## The two trunk controls counted as replies: source and expectations (before any build)

After the owner's "Build both controls". The card's controls are thresholds
on replies; `reader-gpu` counted only prompts that differ, and had no
control that turns the transport alone.

Source (`conjunction-probe.rs`, `reader-gpu` only; no kernel or library
change, so the kernel hash should stay `ec9f33ca9213`):

- `control_count_with_trunk_tables_turned`: the replies the kernel writes
  over the turned tables, counted against the panel's references as the
  read itself is counted.
- `control_prompts_differ_with_only_the_step_table_turned` and
  `control_count_with_only_the_step_table_turned`: the same kernel with only
  the step table turned by one id, every address code as it was; null where
  the reader has no step table.

Not built: no unit test (the command needs the GPU); the change was not
compiled on the laptop, so a first build that fails is possible. The count
is rows whose reply is exactly the reference; a pair count needs the fresh
panel's grader, but fewer than 13 exact rows means fewer than 13 pairs.

Plan: build v87 on wick, 94 conjunction tests, then `reader-gpu` for the
four readers on `m2-reply512` and the twelve development panels (52 reads),
waiting while another job holds more than 6 GB of the card.

Expectations for `hwarq` on `m2-reply512`, written before the build. One
thing read first, from row 110's reports: with every held row gone the
ladder alone gives 34 exact rows of 512 for `hwarq`.

1. All 52 reads `equal`, words hashes those of row 110 (the read itself is
   untouched). About nine in ten.
2. Tables turned: 512 of 512 differ as in row 111, and fewer than 13 exact
   rows of 512. About seven in ten.
3. Step table alone turned: 512 of 512 differ. Exact rows: I expect the
   forms go unmet and the reply falls to the ladder, so near 34, and under
   52 of 512 (one in ten, the card's 13 of 128 as a share). About six in
   ten; if a form is still met under the neighbour's frame it could be
   higher, and that would be a finding against the frame claim.
4. Token reader: both new fields null.

## The two trunk controls counted as replies: result

Wick's RTX 4090 (4 MiB in use at the start, no other job), binary
`conjunction-probe-v87` (`5bb2555d3df1`), kernel `ec9f33ca9213` unchanged,
run `runs/c447/ctrl1`, script `c0c9ebb04f74`; 94 conjunction tests pass. 52
reads, all `equal`, words hashes those of row 110.

Exact rows of 512 (rows whose first id is right in brackets). "Read" is the
unturned reader; the token reader has no trunk table and no control.

| Panel | `hwarq` read | tables turned | step table alone | `hwarp` step alone | `hwar` step alone |
|---|---|---|---|---|---|
| `m2-reply512` | 512 | 0 (0) | 34 (256) | 62 | 0 |
| blind same | 512 | 0 | 76 | 88 | 44 |
| third same | 512 | 0 | 16 | 136 | 8 |
| blind q | 76 | 0 | 76 | 88 | 44 |
| third q | 16 | 0 | 16 | 136 | 8 |
| blind qs | 11 | 0 | 11 | 9 | 7 |
| third qs | 1 | 0 | 1 | 16 | 1 |
| blind s | 19 | 0 | 11 | 9 | 7 |
| third s | 41 | 0 | 1 | 16 | 1 |
| swapped, untold (4) | 0 | 0 | 0 | 0 | 0 |

- Expectation 1 held. Expectation 4 held.
- Expectation 2 held: with the five tables turned `hwarq` gives 0 exact
  rows on every panel. Every reply is then one id, the end mark (512 reply
  ids for 512 prompts): the reader says nothing. So this control shows the
  tables are needed to say anything; it is not a reader that answers
  wrongly.
- Expectation 3 held on `m2-reply512`: 512 of 512 differ and 34 exact rows,
  the count of the ladder alone (row 110's reports). With the step table
  turned no form is met and the reply is the pair rows and the copy read.
  If a pair needs both its rows exact, 34 rows are at most 17 pairs of 256,
  under 26 of 256 (the share of 13 of 128).
- Not expected, and against a wide reading of the frame's part:
  (a) on the four q and qs panels the step-table control leaves the exact
  count as it is (76, 16, 11, 1 for `hwarq`). Half the prompts there meet
  no form and are read from the ladder alone already; the other half differ
  in words under the control and are exact in neither read. On reworded
  questions no exact row of `hwarq` comes from a frame-keyed form.
  (b) on blind same the control still gives 76 of 512, above one in ten;
  `hwarp` gives 136 of 512 on third same. A reader with no frame at all
  answers that share of an unreworded panel from the pair rows.
- For `hwar` the two controls give the same count on every panel: once the
  step table is turned its other three tables change nothing more.

Limits: exact rows, not pairs, and not the fresh panel's grader; one turn
by one id, no other permutation tried; the composition table is not turned;
no unit test of the command; development panels read many times, so no
reply count of the reader is claimed; one lab.

## Reworded questions and the frame-keyed forms: plan and expectations (before any read)

After the owner's "Trace frame forms". Row 112: on the four panels with
reworded questions, 256 of 512 prompts meet a kept form of `hwarq` and none
of those replies is exact. This asks what names the first wrong id there.

Plan, no source change and no GPU: the host command `reader-replies`
(binary v87, already built) writes for every prompt what named each reply
id. It is run on wick's host for `hwarq` beside the trunk tables on the
four q and qs panels, the two same panels and `m2-reply512`. The GPU read
equals the host's words on all of these (row 112), so the host trace speaks
for it. The traces are counted with jq on wick: per prompt, whether a form
is met, the place of the first id that is not the reference's, and what
named it. Ids and counts only leave wick.

Expectations, written before any trace is read:

1. Of the 256 prompts of blind q that meet a form, the first wrong id is
   the reply's first id on at least 200, and a held row names it, not the
   ladder. About five in ten. My guess at the cause: the frame has 64
   values, so a reworded question lands on the kept frame of another
   question and that form's rows answer.
2. On the same panels the first id is named by a held row on all 512 and
   is right. About eight in ten.
3. The 256 prompts that meet no form are the ones row 112's count of 256
   first ids right comes from. About five in ten.

If 1 fails the cause is elsewhere (the tail, the stand or the word key) and
the trace should say which place and which kind of step.

## Reworded questions and the frame-keyed forms: result

Wick's host, `reader-replies` of `conjunction-probe-v87` for `hwarq` beside
the trunk tables, run `runs/c447/frm1` (trace of blind q `7e8b5d3bfa18`);
no source change, no GPU read. Counts of the seven traces match row 112.

| Panel | prompts with no form | first id named by a held row | first id from the ladder under a form | steps by own row | by shared row | by the ladder under a form |
|---|---|---|---|---|---|---|
| blind q | 256 | 0 | 256 | 0 | 0 | 9,596 |
| third q | 256 | 0 | 256 | 0 | 0 | 11,400 |
| blind qs | 256 | 0 | 256 | 0 | 0 | 4,158 |
| third qs | 256 | 0 | 256 | 0 | 0 | 4,225 |
| blind same | 0 | 512 | 0 | 3,344 | 2,928 | 0 |
| third same | 0 | 512 | 0 | 2,824 | 1,896 | 0 |
| `m2-reply512` | 0 | 512 | 0 | 2,790 | 3,874 | 0 |

(On the three unreworded panels 8 prompts met an empty read and were
answered again from the rows; their first id is by a row too.)

What the trace says, on each of the four panels with reworded questions:

- No reply id on these panels is named by a held row: 0 steps of 512
  prompts. The frame-keyed forms contribute no exact row because they
  answer nothing there.
- The 256 prompts that meet no form are the `home` questions, all of them,
  for every wording (q0 to q5) and both orders. They are read from the pair
  rows and the copy read alone: the first id is right on 256, 76 are exact
  on blind q, and the rest go wrong 6 to 16 ids in and run to the limit of
  48.
- The 256 prompts that do meet a form are the `job` questions, all of
  them. A form is met, but no held row answers any place, so every id is
  from the ladder under that form, and the first id is wrong on 256 of 256.

Against the expectations: 1 half held (first id wrong on 256, more than
200) and half failed: the ladder names it, not a held row, so my guess that
another question's rows answer is wrong. 2 held (512 by a row; exact 512).
3 held (the 256 first ids right are the no-form `home` prompts).

Not traced: why every reworded `job` question meets a form while no
reworded `home` question does (it follows the role for all six wordings, so
I doubt it is chance among 64 frames, but I have not read which form is met
or its frame); which part of a row's key fails under that form (reply so
far, tail, word or stand); why the ladder's first id is wrong for `job` and
right for `home`. The host trace does not hold a form's words; the step
words of `reader-gpu` do and are not saved.

Correction to row 112's wording: it said the form-met half "differ in
words under the control and are exact in neither read". True, and now
narrower: that half is never read from a row at all.

## The key of a reworded question's first place: source and expectations (before any run)

After the owner's "Trace the key". Row 113 left open which form a reworded
`job` question meets and which part of a row's key fails under it.

Source, host only (no kernel change, no GPU):

- `Asked::key_trace` (`conjunction.rs`): for a prompt, the kind of form its
  reply is read under, each form met (id, gap, tokens kept and frame), the
  rows held under the form, the rows at the address of an empty reply so
  far with their tails, the place's own and shared tail, whether a held row
  answers, and the rows at those tails slot by slot.
- `conjunction-probe key-trace READER TRUNK|- PANEL OUT`: one trace a
  prompt, and the prompts grouped by what they meet.

Not built: no unit test of `key_trace`; it compiled on the laptop without
the cuda feature and was not run on any reader. A text replace of mine
failed on shell quoting and changed nothing; that half was made again with
the editor. Wick's `src` is the tree before the merge of main, so the two
changed files are copied over that tree, as in every run of this unit.

Plan: build v88 on wick, 94 conjunction tests, `key-trace` for `hwarq`
beside the trunk tables on the four q and qs panels, the two same panels
and `m2-reply512`. Counts and ids only leave wick.

Expectations, written before any run:

1. Blind q, the 256 `job` questions: read under a `form` with a gap of at
   least one token, not the whole turn. About seven in ten.
2. For at least 200 of them the most specific form met holds no row at the
   address of an empty reply so far. About seven in ten. My guess at why,
   about five in ten: that form holds no row at all, because in TRAIN every
   turn it fits had six more specific kept forms and rows are written under
   six forms at most.
3. Blind q, the 256 `home` questions: kind `none`. About nine in ten (row
   113 says no form is met).
4. Blind same and `m2-reply512`: the whole-turn form (gap 0) is met and a
   held row answers on 512 of 512. About eight in ten.

If 2 fails, a row is there and no slot of it answers, and the slots listed
say whether it is a pointer that names nothing here or a count below two.

## The key of a reworded question's first place: result

Wick's host, `conjunction-probe-v88` (`a9ed74c9d8da`), `key-trace` for
`hwarq` beside the trunk tables, run `runs/c447/key1` (trace of blind q
`ef6f84ec32fc`); 94 conjunction tests pass. No GPU read.

On each of the four panels with reworded questions:

- The 256 `job` questions are one turn: the same 19 token ids on every
  prompt of a panel (checked by ids on blind q and third q). The six
  wordings in a row's name are the case's, not the question's.
- That turn is read under six forms, the same six ids on all four panels
  (11977, 9306, 8835, 6202, 5907, 7120). Each is keyed by the trunk and
  leaves a run of the turn out: 5 tokens from place 7; 6 from 6; 6 from 7;
  7 from 5; 7 from 6; 7 from 7. No form of the whole turn, and none with a
  gap under 5, is kept.
- **None of the six holds a row: 0 rows under each form, at any reply so
  far, any tail, for an empty read or not.** So the part of the key that
  fails is the form. The reply so far, the tail, the word and the stand are
  never reached.
- The 256 `home` questions are one turn of 15 tokens and meet no form of
  any kind (token, class or open).

On blind same, third same and `m2-reply512`: the whole-turn form (gap 0) is
met on 512 of 512, a held row answers on 512, twelve whole-turn forms in
all, six forms read a prompt and every one of the six holds rows (2,320 to
3,684 under the first).

All four expectations held, the guess in 2 included as far as it is
observed: the forms hold no row at all.

What I infer and did not observe:

- The six gaps are exactly the gaps of 5 to 7 tokens that cover places 7 to
  11 of the turn. So the reworded `job` turn has the frame of a TRAIN turn
  on its first 7 and its last 7 tokens and differs in the 5 between. I read
  that as a real kinship with a TRAIN wording and not a chance meeting of
  frames, but a form holds a frame and no tokens, so the reader cannot say
  which TRAIN wording.
- Why the forms hold no row: TRAIN writes a reply under the six most
  specific kept forms of its turn. A TRAIN turn has its whole-turn form and
  small gaps kept, so its six are used up before a gap of 5. A form with a
  wide gap is then counted and kept in the first pass and never written to.
  I did not read TRAIN to confirm it.

Not traced: why the ladder's first id is wrong for the `job` turn and right
for the `home` turn. No unit test of `key_trace`. Development panels read
many times.

## Count of the kept forms that hold no row: plan and expectations

Written before any build or run on wick, after the owner's "Count empty
forms". Host only, no GPU read, no bar, no panel read: the reader `hwarq`
beside the trunk key, against the TRAIN stream it was trained from
(`data/m2fmt/tokens.u16`, `response_mask.u8`).

Source: `Asked::form_census` in `conjunction.rs` and
`conjunction-probe form-census READER TRUNK|- TOKENS MASK OUT [IDS]`. From
the reader alone: the kept forms by kind (token, class, open) and gap, and
those no row is held under. From TRAIN: for each reply (a run of adjacent
targets) the kept forms of its turn in the order TRAIN lists them, of each
kind, counted as among the first six (written under) or past them. The
census does not write and does not call the reader's write path; it lists
the forms the way `held`, `held_classes` and `held_open` do, without the
cut at six.

Expectations:

1. Each of the six forms the reworded `job` turn is read under (ids 11977,
   9306, 8835, 6202, 5907, 7120) holds 0 rows, is among the first six of 0
   TRAIN turns and past them in 8 or more. Eight in ten.
2. No kept form without a row is among the first six of any TRAIN turn, and
   none is met by no TRAIN turn. Seven in ten: a reply TRAIN does not write
   at all would break it.
3. No kept form with a row is never among the first six. If one is, the
   census does not list forms the way TRAIN does and its counts are not to
   be used. Eight in ten.
4. More than half of the kept token forms hold no row. A guess, five in ten.

Negatives known before the run: no unit test of `form_census`; it was
compiled on the laptop without the cuda feature only; the census takes a
reply to be a run of adjacent targets as `reader-save` does, read from the
probe and not checked against a second source; one TRAIN stream, one reader.

### First read of the census: an instrument fault, counts not used

Run `runs/c447/census1` on wick (conjunction-probe-v89 `97a1b096d3c1`, 94
conjunction tests pass). Expectation 3 failed, so by its own rule the counts
are not used: 4,513 kept token forms and 5,097 kept open forms hold rows
though the census never lists them among a turn's first six, and 10,223 kept
token forms and 1,628 open forms are met by no turn of the census at all.

The fault is the census, not the reader. The probe took a reply to be a run
of adjacent targets (20,000 of them). TRAIN's replies are
`trained::replies`: those runs and every told turn's EOS as a reply of one
token, each with its own turn, counted in the first pass and written in the
second. I had read the runs from the probe's `reader-save` path and did not
read `Reader::train_rest`.

Fix, committed before the second run: `form_census` takes the targets and
makes the replies with `trained::replies` and the reader's own BOS and EOS.
The four expectations stand as written. The second run is
`runs/c447/census2` with conjunction-probe-v90. A text replace of mine broke
an unrelated line of the probe on the laptop; the file was restored from the
commit and the change made again with the editor, nothing of it reached
wick.

### Second read of the census: result

Run `runs/c447/census2` on wick (conjunction-probe-v90 `6ec9b08b15c4`, 94
conjunction tests pass, host only). `hwarq` `d00b5e4a1965` beside trunk
tables `05df76adf882`, against `data/m2fmt/tokens.u16` `bfbf581256a1` and
`response_mask.u8` `89e0732b5858`: 1,637,594 tokens, 60,000 replies (20,000
runs of targets and 40,000 told turns' EOS). Every reply's turn has a kept
form past its first six.

The census passes its own check: no kept form with a row is absent from
every turn's first six, and every kept form is met by some turn.

Kept forms 23,419: 16,636 token forms, 6,783 open forms, no class form.

| kind | kept | hold no row | met only past the first six | among some turn's first six, still no row |
|---|---|---|---|---|
| token | 16,636 | 12,052 | 11,914 | 138 |
| open | 6,783 | 1,643 | 968 | 675 |
| all | 23,419 | 13,695 | 12,882 | 813 |

Token forms by gap (kept, no row): 0: 34, 0; 1: 815, 473; 2: 808, 569;
3: 860, 510; 4: 895, 653; 5: 975, 677; 6: 1,075, 769; 7: 1,294, 900;
8: 1,520, 1,109; 9: 1,727, 1,315; 10: 1,989, 1,536; 11: 2,316, 1,750;
12: 2,328, 1,791. Open forms by tail kept (kept, no row): 0: 1,192, 240;
1: 1,090, 192; 2: 941, 78; 3: 674, 3; 4: 287, 0; 5: 59, 0; 6: 43, 4;
7: 35, 4; 8: 2,462, 1,122.

The six forms the reworded `job` turn is read under (5907, 6202, 7120,
8835, 9306, 11977): 0 rows each, among the first six of 0 TRAIN turns, past
them in 1,682 TRAIN turns each.

Expectations: 1 held. 2 failed in part: no kept form is met by no turn, but
813 kept forms (138 token, 675 open) are among some TRAIN turn's first six
and hold no row. 3 held. 4 held: 12,052 of 16,636 token forms hold no row.

So row 114's inference is confirmed for the six forms and for 12,882 of the
13,695 kept forms without a row: TRAIN counts every form of a turn in the
first pass, keeps those seen 8 times, and writes a reply under the first six
kept forms of its turn only, so a kept form that is never among a turn's
first six is never written to. Even a gap of one token is mostly empty (473
of 815).

Not traced: why 813 kept forms are among a turn's first six and hold no
row (the census counts where TRAIN would list a form, it does not run the
write; the third pass and the free update were not read). Not measured:
how often a prompt of any panel is read under a form without a row, beyond
the `job` turn of row 114. No unit test of `form_census`. One reader, one
TRAIN stream.

## The 813 empty forms among a turn's first six: plan and expectations

Written before any build or run on wick, after the owner's "Trace the 813".
Host only, no GPU read, no panel read, no bar.

Read in the source, not yet observed: `Reader::to_bytes` writes a held row
only where a slot of it has been right `ROW_RIGHT` (2) times
(`saved.rs`, the filter before `held_order`). Row 115 read the saved file.
So a form TRAIN wrote under, none of whose rows had a slot right twice,
holds rows in TRAIN's memory and none in the file.

Source: `Asked::form_census` now counts, by form, every row written apart
from the rows a saved reader keeps; `conjunction-probe reader-form-rows`
takes the arguments of `reader-replay` (`-` for the panel), trains the
reader again on the host, refuses unless the trained bytes are the file,
and runs the census on the reader TRAIN leaves in memory. `hwarq` is
trained as it was saved (`4096 192 48 0 1 8 - 1 - pair open
precise,across`, trunk `frame+frame/hwarq:` the seed-1 key).

Expectations:

1. The bytes trained again are the file `d00b5e4a1965`. Nine in ten.
2. In memory the forms with no kept row are again 13,695, of which 813 are
   among some turn's first six (138 token, 675 open). Nine in ten given 1.
3. All 813 have rows written and none kept, and no form among a turn's
   first six has no row written at all. Eight in ten.
4. No form has a row written though no TRAIN turn has it among its first
   six. Nine in ten.
5. The 813 are among the first six of few turns: under 4 turns a form on
   average (under 3,252 in all). A guess, five in ten.

Negatives known before the run: no unit test of `form_census` or of the new
command; compiled on the laptop without the cuda feature only; a second
text replace of mine failed on braces and changed nothing, the edits were
made with the editor; one reader, one TRAIN stream.

### The 813: result

Run `runs/c447/rows1` on wick (conjunction-probe-v91 `0598b09a120e`, 94
conjunction tests pass, host only). `hwarq` trained again from
`data/m2fmt` with the arguments it was saved with: the trained bytes are
the file `d00b5e4a1965`. TRAIN leaves 494,733 held rows in memory; the file
keeps 376,192.

In memory, by the same census: 13,695 kept forms hold no row the file
keeps (token 12,052, open 1,643), 12,882 met only past the first six, 813
among some turn's first six (138 token, 675 open), as in row 115.

All 813 have rows written and none kept. Each of the 813 is among the
first six of exactly one TRAIN turn (813 turns in all: 138 and 675). No
form among a turn's first six has no row written; no form has a row written
though no turn has it among its first six.

By kind and gap (forms, each with one turn): token 1: 2; 2: 7; 3: 12; 4: 5;
5: 11; 6: 9; 7: 16; 8: 22; 9: 9; 10: 11; 11: 18; 12: 16. Open, by tail
kept: 0: 173; 1: 139; 2: 62; 3: 2; 8: 299.

All five expectations held; the guess in 5 by a wide margin (one turn a
form, not under four).

So the 813 are forms written under once. A row written once has every slot
right once, and the file keeps a row only where a slot has been right
`ROW_RIGHT` (2) times. A form is kept when 8 TRAIN turns have it anywhere
in their lists; these 813 are first-six for one of those turns and past
the sixth for the others.

Together with row 115 every kept form without a row is accounted for:
12,882 never written under, 813 written under once.

Not traced or measured: how often a prompt of any panel is read under a
form without a row, beyond the `job` turn of row 114. No unit test of
`form_census` or of `reader-form-rows`. One reader, one TRAIN stream.

## Panel prompts read under a form without a row: plan and expectations

Written before any read, after the owner's "Count on panels". No source
change and no build: the host command `key-trace` of conjunction-probe-v91
(the command of row 114, unchanged since v88) is run for `hwarq` beside the
trunk tables on `m2-reply512` and all twelve development panels (q, qs, s,
same, swapped, untold of the blind and third draws), in a new folder
`runs/c447/emp1`. Host only, no GPU read, no bar. Sealed panels are not
read. Row 114 read seven of these panels; the s, swapped and untold panels
are read by this trace for the first time.

Counted on each panel, at the reply's first place: prompts read under no
form; prompts read under forms that all hold no row; prompts read under
some form with rows and some without; prompts whose forms all hold rows;
form reads in all and those of a form without a row; distinct forms without
a row; prompts a held row answers.

Expectations:

1. On the four q and qs panels: 256 prompts under no form, 256 under forms
   that all hold no row (6 form reads each, 6 distinct forms). Nine in ten;
   it is row 114 counted again.
2. On blind same, third same and `m2-reply512`: 0 prompts under forms that
   all hold no row and 0 reads of a form without a row. Eight in ten.
3. On the s, swapped and untold panels: of the prompts that meet a form, at
   least half meet only forms without a row. A guess, five in ten.

Negatives known before the read: the count is of the reply's first place
only, later places are not traced; development panels read many times, no
reply count of a reader is claimed; `key_trace` has no unit test; the host
is taken as equal to the GPU on row 112's evidence.

### Panel prompts read under a form without a row: result

Run `runs/c447/emp1` on wick (conjunction-probe-v91 `0598b09a120e`,
`key-trace`, host only, no build). `hwarq` `d00b5e4a1965` beside trunk
tables `05df76adf882`, thirteen development panels of 512 prompts, the
reply's first place.

| panels | no form | forms all without a row | forms all with rows | form reads | reads of a form without a row | a held row answers |
|---|---|---|---|---|---|---|
| blind q, third q, blind qs, third qs (each) | 256 | 256 | 0 | 1,536 | 1,536 | 0 |
| `m2-reply512`, blind and third same, s, swapped, untold (each of nine) | 0 | 0 | 512 | 3,072 | 0 | 512 |

No prompt on any panel is read under some forms with rows and some
without. On the four q and qs panels the 1,536 reads are of 6 distinct
forms (gaps of 5, 6 and 7 tokens; the `job` turn of 19 tokens), and the 256
prompts under no form are the `home` turn of 15 tokens. On the other nine
panels every prompt is read under its whole-turn form and five forms with a
gap of one token (seven turn lengths, 16 to 23 tokens).

Over the thirteen panels: 6,656 prompts, 1,024 under no form, 1,024 under
forms that all hold no row, 4,608 under forms that all hold rows.

Expectations: 1 and 2 held. 3 failed: on the s, swapped and untold panels
no prompt meets a form without a row; all 512 on each are read under forms
with rows and a held row answers the first place.

So on these panels a form without a row is read only where the question
itself is reworded, and there it is all the reader has. The s, swapped and
untold panels keep the question's wording, so their turns are TRAIN turns
and are read under forms with rows; what they lose (rows 111 and 112: 19 and
41 exact of 512 on s, 0 on swapped and untold) is lost after the form is
met, not for want of a row under it.

My watcher stopped before the last panel was traced (about 30 seconds a
panel); the run was left to finish and the last panel counted after. Not
traced: places after the first. One reader. Development panels read many
times; no reply count of a reader is claimed.

## Where the s, swapped and untold replies go wrong: plan and expectations

Written before any read, after the owner's "Trace later places". No source
change and no build: the host command `reader-replies` of
conjunction-probe-v91 (limit 48, `trunk:` the seed-1 key; the command of
row 113) is run for `hwarq` on the blind and third s, swapped and untold
panels, and on blind and third same as the control, in a new folder
`runs/c447/late1`. Host only, no GPU read, no bar. Sealed panels are not
read.

Counted on each panel against the panel's references: replies exact; for
each reply that is not, the first place where it leaves the reference
(a wrong id, an early end, or ids past the reference's end); what named the
id at that place (a held row of the question's own, a shared held row, or
the ladder) and the kind of slot (a token, a pointer, a copy, the next);
the same by `job` and `home` question.

Expectations:

1. Blind and third same: 512 exact each. Nine in ten.
2. On the s, swapped and untold panels the id at the first wrong place is
   named by a held row, not the ladder, on nine in ten of the replies that
   are not exact. Six in ten.
3. The slot that names it is a token (a value TRAIN wrote, where the reply
   should read the told turn) on more than half of them. A guess, five in
   ten.

Negatives known before the read: the trace says what named the wrong id,
not what the right slot would have been; development panels read many
times, no reply count of a reader is claimed; the host is taken as equal to
the GPU on row 112's evidence; one reader.

### Where the s, swapped and untold replies go wrong: result

Run `runs/c447/late1` on wick (conjunction-probe-v91 `0598b09a120e`,
`reader-replies`, limit 48, host only, no build). `hwarq` `d00b5e4a1965`
beside trunk tables `05df76adf882`. The first place where a reply leaves
its reference, counted with `runs/c447/late1/late.jq`.

| panel | exact of 512 | first wrong place (replies) | named there by (replies) |
|---|---|---|---|
| blind same | 512 | none | none |
| third same | 512 | none | none |
| blind s | 19 | place 3: 450; 0: 40; 7, 11, 13: 1 each | own token 366; own pointer 84; "empty read" 40; ladder 3 |
| third s | 41 | 3: 400; 0: 36; 2: 25; 9: 4; 7: 3; 8: 2; 4: 1 | own token 325; own pointer 100; "empty read" 36; ladder 10 |
| blind swapped | 0 | 3: 512 | shared next 358; own copy 116; own next 22; own pointer 14; own token 2 |
| third swapped | 0 | 3: 480; 4: 32 | shared next 344; own copy 116; own next 36; own pointer 14; own token 2 |
| blind untold | 0 | 3: 472; 0: 40 | own token 388; own pointer 84; "empty read" 40 |
| third untold | 0 | 3: 472; 0: 40 | own token 388; own pointer 84; "empty read" 40 |

Places count from 0. Almost every departure is a wrong id (blind s 490 of
493, third s 462 of 471, the other four all); the rest run on past the
reference's end (3 and 9). None ends early. By question: the "empty read"
replies are all `home` questions; the pointer slots on s and untold are
`job` questions but for 25 on third s; on swapped the copy and pointer
slots are all `job`.

Expectations: 1 held. 2 held on all six panels, on third s barely: a held
row names the id at the first wrong place on 450 of 493, 425 of 471, 512,
512, 472 and 472 (the "empty read" places are not counted as a held row).
3 held on s and untold (a token slot on 366 of 493, 325 of 471, 388 and
388 of 512) and failed on swapped, where a token slot names 2 of 512 and
the id is read by a next, copy or pointer slot on 510.

So after the form is met these replies leave the reference at one place,
the fourth id of the reply (place 3) on 2,786 of the 3,000 replies that are
not exact, and a held row of the question names the id there. On s and
untold the row gives a token TRAIN wrote; on swapped it reads an id (next
or copy) and the id read is not the reference's.

Not traced: what the right slot at place 3 would have been, and which id
the next and copy slots read on swapped; what the trace's "empty read" at
place 0 is on 40 `home` replies, where row 117 found a held row answering
the first place (key_trace's first pass; the two were not reconciled); the
three panels' construction was not re-read, so what place 3 holds in the
reference (I take it to be where the told value starts) is my reading and
not checked. One reader. Development panels read many times; no reply
count of a reader is claimed beyond the counts of rows 111 and 112, which
these repeat.

## The right slot at the first wrong place: plan and expectations (2026-11-25, before any read)

After the owner's "Trace the right slot". Row 118 found where the
candidate's replies on the s, swapped and untold panels leave the reference
(the fourth id, place 3, on 2,786 of 3,000) and what named the wrong id. It
did not say what would have named the right one. This trace does.

Source: `Asked::slot_trace` in `conjunction.rs` and the probe command
`slot-trace READER TRUNK|- PANEL OUT LIMIT`. Host only, no GPU read, no
training, no bar. For each prompt it reads the reply as `reply_traced` does
(again from the rows for an empty read where the first pass met one), stops
at the first place the named id is not the reference's, and there records:
what named the id (row: own, shared, ladder; slot: token, pointer, next,
copy); every held row the place reads under any form of the turn (own and
shared tail, and the rows for an empty read on that pass); the best slot
with a count of at least `ROW_RIGHT` in the answering row that names the
reference's id, with its right and wrong counts and its place among the
row's slots; the first such slot in another row read; and whether a read
TRAIN could have written at this place names the reference's id: `Next`,
`Copy`, or any pointer `Entry::pointer` builds (back below 16, ahead up to
4, wide or not); and whether the id stands in the prompt at all.

Run: `hwarq` (`d00b5e4a1965`) beside the trunk key (`05df76adf882`), limit
48, on blind and third s, swapped, untold, and the two same panels as
controls; wick host, binary v92, folder `runs/c447/slot1`.

Checks the trace must pass before its counts are used: its exact count on
each panel equals the reader's own (`replies_exact_by_the_reader` in the
same report) and row 118's (512, 512, 19, 41, 0, 0, 0, 0); its first wrong
places equal row 118's.

Expectations (my guesses, rated):

1. Where a token slot names the wrong id at place 3 on s and untold, the
   answering row holds no slot naming the reference's id on more than half
   of those replies (six in ten). If so the row is right for what it saw
   in TRAIN and the key does not tell these prompts apart.
2. On s and untold some pointer TRAIN could have written names the
   reference's id on at least nine in ten of the place-3 departures (seven
   in ten): the id wanted there stands in the prompt.
3. On swapped, `Next` or `Copy` at that place names the reference's id on
   fewer than one in ten of the departures, and some pointer names it on at
   least nine in ten (six in ten).
4. No other row the place reads holds a slot naming the reference's id on
   more than one in ten of the departures of any panel (five in ten).

Limits known before the run: the trace says which slots would name the
right id here, not which TRAIN turns would have written them or whether
writing them would hurt other prompts; rows kept under any history
(`tail_row`) are not listed, the candidate does not read them; the
development panels have been read many times, no new reply count is
claimed; `slot_trace` has no unit test, its checks are the two above; one
reader.

## The right slot at the first wrong place: result (2026-11-25)

Plan and source `cedef8a40dadf47b0bb2c4fc78ad33452e231a21`. wick host,
conjunction-probe-v92 `ca0f530d08d7` (94 conjunction tests pass with cuda),
`slot-trace` for `hwarq` `d00b5e4a1965` beside trunk tables `05df76adf882`,
limit 48, folder `runs/c447/slot1` (tally `slot.jq`). No GPU read, no
training, no bar. Both checks passed: the trace's exact counts equal the
reader's own and row 118's (512, 512, 19, 41, 0, 0, 0, 0) and its first
wrong places equal row 118's.

**A correction to row 118 first.** Row 118's column "named there by" is
wrong on the s and untold panels. Its tally read the trace of
`reader-replies` at the index of the place, and a reply read again for an
empty read carries one marker line ("empty read") ahead of its steps, so on
those replies the tally read the step before the wrong place. That is also
all the "empty read at place 0" was: the marker. Replies read again for an
empty read: blind s 494 of 512, third s 446, untold 512 each, swapped 8
each, same 8 each. Row 118's tally run again with the marker skipped gives
what this trace gives. Corrected, what names the id at the first wrong
place:

| panel | row 118 said | corrected |
|---|---|---|
| blind s (493) | own token 366; own pointer 84; "empty read" 40; ladder 3 | ladder 281; own token 212 |
| third s (471) | own token 325; own pointer 100; "empty read" 36; ladder 10 | ladder 257; own token 189; own pointer 25 |
| blind swapped (512) | shared next 358; own copy 116; own next 22; own pointer 14; own token 2 | shared next 358; own copy 116; own next 22; own pointer 16 |
| third swapped (512) | shared next 344; own copy 116; own next 36; own pointer 14; own token 2 | shared next 344; own copy 116; own next 36; own pointer 16 |
| blind untold (512) | own token 388; own pointer 84; "empty read" 40 | ladder 300; own token 212 |
| third untold (512) | the same | ladder 300; own token 212 |

So row 118's sentence "a held row of the question names the wrong id
there" does not hold on s and untold: at the fourth id the ladder names it
on 278 of 450 (blind s), 247 of 400 (third s) and 300 of 472 (each
untold), and a token slot of a held row on 172, 153, 172 and 172. Row
118's third expectation, recorded as held on s and untold, fails there
too (a token slot names 212 of 493, 189 of 471, 212 and 212 of 512). Row
118's exact counts and places stand. Row 118 is not rewritten.

**What would have named the reference's id** (places from 0):

| panel, place | replies | a slot of the answering row | a slot of another row read | `Next` or `Copy` | some pointer TRAIN's builder makes | the id stands in the prompt |
|---|---|---|---|---|---|---|
| blind s, 3 | 450 | 0 | 0 | 0 | 116 | 450 |
| third s, 3 | 400 | 0 | 32 | 0 | 162 | 400 |
| third s, 2 | 25 | 25 (a token slot ranked below the pointer that won: second on 21, fourth on 4) | 25 | 0 | 5 | 8 |
| blind swapped, 3 | 512 | 0 | 0 | 0 | 326 | 512 |
| third swapped, 3 | 480 | 0 | 0 | 0 | 302 | 480 |
| third swapped, 4 | 32 | 0 | 0 | 0 | 8 | 32 |
| blind untold, 3 | 472 | 0 | 0 | 0 | 2 | 28 |
| third untold, 3 | 472 | 0 | 0 | 0 | 16 | 32 |
| s and untold, 0 | 40, 36, 40, 40 | 0 | all (the best slot, a token, of a row of the place's own tail not kept for an empty read) | 0 | 0 | 0 |

Rows read at place 3 where the ladder names the id: none at all on 194 of
278 (blind s), 173 of 247 (third s), 216 of 300 and 216 of 300 (untold);
on the others 6 or 12 rows are read and none holds a slot that names
anything. The id the ladder or the token slot gives at place 3 on s and
untold is one of six ids on every reply (896, 1502, 1301, 3639, 3794,
2830). At place 0 the wanted id is 617 and the id named is 2997 on all
156.

On the same panels (row 118's trace, marker skipped) the fourth id is read
by shared next 358, own copy 116, own next 22, own pointer 16 (blind) and
364, 116, 16, 16 (third): the same slots that name the wrong id on
swapped. On swapped the ids named at place 3 and the ids wanted there have
the same counts for the 18 most frequent ids of each panel.

Reading (mine):

- swapped: the rows hold the reads that are right on the same panels
  (`Next`, `Copy`), and here those reads land on an id of the other told
  value. Nothing the place reads holds the right slot. A pointer the
  builder can make names the right id on 326 and 310 of 512; on 186 and
  202 the id is in the prompt and no such pointer reaches it.
- s: the wanted id is in the prompt on every reply, `Next` and `Copy` do
  not name it, no row read holds a slot naming it (but 32 on third s), and
  on most replies no row is read at all, so the ladder gives a stock id. A
  pointer names it on 116 of 450 and 162 of 400.
- untold: the wanted id is not in the prompt on 444 and 440 of 472, so no
  read of the prompt can name it; only a token could and no row read holds
  it. That untold cannot be answered by reading the prompt is my reading
  of these counts; the panel's construction was not re-read.
- place 0 on 156 `home` replies: the first pass has a held row for the
  place (row 117); the reply is read again for an empty read met later,
  and on that pass place 0 is named 2997 while a row read on the same pass
  holds 617 as its best slot. Row 117 and row 118 are reconciled by this.
  Whether the row that answers is one kept for an empty read is not
  recorded by the trace; the read order makes it likely.

Expectations: 1 held (the answering row holds no slot naming the
reference's id on 172, 153, 172 and 172 of the token-named place-3
replies, all of them). 2 failed (116 of 450, 162 of 400, 2 and 16 of 472,
not nine in ten). 3 half: `Next` or `Copy` names it on 0, held; a pointer
names it on 326 and 310 of 512, not nine in ten, failed. 4 held on blind s
(40 of 493), untold (40 of 512) and swapped (0), failed on third s (93 of
471).

Not done: which TRAIN turns would have written a right pointer and what
writing it would cost the same panels; why 186 and 202 swapped replies and
334 and 238 s replies have the id in the prompt beyond every pointer the
builder makes (distance or anchor, not traced); which row answers place 0
on the pass for an empty read; no unit test for `slot_trace`. One reader.
Development panels read many times; no reply count of a reader is claimed
beyond the counts of rows 111 and 112, which these repeat.

## Why no pointer reaches the right id: plan and expectations (2026-11-25, before any read)

After the owner's "Trace pointer reach". Row 119 left open why, on 186 and
202 swapped replies and 334 and 238 s replies, the right id stands in the
prompt and no pointer TRAIN's builder makes names it.

How a pointer reads (`pointer_source`): it anchors on the question token
`back` places before the reply (`back` below 16), finds an earlier stand of
that token, and reads the token `ahead` places after the stand (`ahead` up
to 4; 0 reads the anchor itself). The candidate picks the stand by pair:
the latest stand of the token whose word before the value is the one the
slot holds. So a pointer can fail for four reasons: no question token
stands before the id at all; one stands, more than 4 places before it; one
stands near it and the anchor is 16 or more places before the reply; or a
stand is in reach and the latest stand with that word reads another id.

Source: `Reach` and `reach_of` in `conjunction.rs`, added to
`Asked::slot_trace`, and an optional last argument `CONTROL_PLACE` of the
probe's `slot-trace`. At the first wrong place it records, for the
reference's id: how often it stands in the window the reads see and before
it; how far the latest lies before the reply; the least reach ahead from an
earlier stand of a token an anchor below 16 holds; the least `back` of an
anchor whose token stands within 4 places before the id; the least reach
ahead with any anchor. With `CONTROL_PLACE` the same is recorded where the
reply is right at that place, with the slot that named it. Host only, no
GPU read, no training, no bar.

Run: `hwarq` beside the trunk key, limit 48, control place 3, the eight
panels of row 119; wick host, binary v93, folder `runs/c447/reach1`.

Checks before the counts are used: exact counts and first wrong places
equal row 119's; the replies a pointer names the id on equal row 119's
(116, 162, 326, 310, 2, 16 at their places); and wherever a pointer names
the id, the least reach ahead under an anchor below 16 is at most 4 or the
id itself lies fewer than 16 places before the reply.

Expectations (my guesses, rated):

1. Swapped, the 186 and 202 replies with no pointer: a stand in reach
   exists (least reach ahead at most 4 under an anchor below 16) on more
   than half; the latest stand with the word reads the other value (six in
   ten).
2. s, the 334 and 238 replies with no pointer at place 3: on more than
   half the least reach ahead under an anchor below 16 is more than 4 or
   there is none (six in ten).
3. The anchor limit alone (a token within 4 before the id whose anchor is
   16 or more back, and none nearer) is the reason on fewer than one in
   five of those replies on any of the four panels (five in ten).
4. Control: on the same panels at place 3 the least reach ahead under an
   anchor below 16 is at most 4 on at least nine in ten (six in ten).

Limits known before the run: the trace compares tokens as the reader's
stand codes them and ignores the wide pair and the word before the value,
so "in reach" is necessary for a pointer and not sufficient; it does not
say which TRAIN turns would write such a pointer; `reach_of` has no unit
test; development panels read many times, no reply count is claimed; one
reader.

## Why no pointer reaches the right id: result (2026-11-25)

Plan and source `e522da78bf7de018e2345b4d8aef5232659e9ed5`. wick host,
conjunction-probe-v93 `93b608805bfd` (94 conjunction tests pass with cuda),
`slot-trace` with control place 3 for `hwarq` `d00b5e4a1965` beside trunk
tables `05df76adf882`, limit 48, folder `runs/c447/reach1` (tally
`reach.jq`). No GPU read, no training, no bar. The three checks passed:
exact counts and first wrong places equal row 119's; the replies a pointer
names the id on equal row 119's (116; 162 and 5 at places 3 and 2 of third
s with 10 later; 326; 302 and 8; 2; 16); every reply a pointer names the
id on is in reach by the trace (0 exceptions on the eight panels). The
candidate picks the stand by pair on every reply.

Replies where the right id stands in the window and no pointer names it,
by why (place 3 unless said):

| panel | replies | the nearest question token (anchor below 16) stands more than 4 before the id | a token stands within 4 before the id and its anchor is 16 or more back | a stand is in reach, no pointer names the id |
|---|---|---|---|---|
| blind s | 334 | 253 | 81 (16 to 31 back: 24; 32 or more: 57) | 0 |
| third s | 238 | 182 | 42 (16; 26) | 14 |
| blind swapped | 186 | 102 | 84 (25; 59) | 0 |
| third swapped | 178 | 94 | 78 (50; 28) | 6 |
| third swapped, place 4 | 24 | 11 | 13 | 0 |
| blind untold | 26 | 0 | 26 | 0 |
| third untold | 16 | 0 | 16 | 0 |

The first two columns are the two limits of a pointer, `POINTER_AHEAD` 4
and `POINTER_BACK` 16. A reply is in the second column whenever some token
stands within 4 before the id, whatever stands farther. On every one of
these replies some token an anchor below 16 holds stands before the id;
the least reach ahead it would need: blind s 5 to 17 (5 to 8 on 153 of
334), third s 5 to 13 on 224, blind swapped 5 to 10 (8 or 9 on 156 of
186), third swapped 5 to 10 on 172 (8 or 9 on 146). None of the ids lies
before the window the reads see, and none lies among the last 16 prompt
tokens (the latest stand is 24 to 87 tokens before the reply). On untold
the id is not in the window on 444 and 440 of 472 (row 119).

Control, the fourth id where the reply is right there: on the same panels
(512 each, read by next 380, copy 116, pointer 16) the least reach ahead
under an anchor below 16 is at most 4 on 508 and 508, and 5 on 4 and 4.
So where the candidate is right the value stands within a pointer's reach
of a question token, and on the swapped and s replies above it stands
just past it or behind an anchor too far back.

Expectations: 1 failed (swapped: a stand is in reach on 0 of 186 and 6 of
202, not more than half; the limits are the reason, not a stand that reads
the other value). 2 held (s: past the reach or none in reach on 334 of 334
and 224 of 238). 3 failed (the anchor limit is the reason on 81 of 334, 42
of 238, 84 of 186 and 91 of 202, more than one in five on three of the
four). 4 held (508 of 512 on each same panel).

Not done: no reader was trained with wider limits, so whether reach 10 or
anchors past 16 would make these replies right, and what they would cost
the same panels and the TRAIN rows, is not known; the 14 and 6 replies in
reach with no pointer were not traced further (the word before the value
or the wide pair); the trace ignores the wide pair and the word before the
value; `reach_of` has no unit test; the panels' construction was not
re-read, so that s rewords the told turn is still my reading. One reader.
Development panels read many times; no reply count is claimed beyond rows
111 and 112.

## A reader trained with wider pointer limits: plan and expectations (2026-11-25, before any train or read)

After the owner's "Train wider limits". Row 120 found the right id out of a
pointer's reach by the two limits TRAIN writes pointers under (16 question
tokens back, 4 places ahead). No reader with wider limits existed.

Source: the two limits become a TRAIN choice of the host trainer, not
saved (`Stand.back`, `Stand.ahead`, `Asked::with_reach`,
`Reader::train_reach`; the probe's read-choice list takes `backN` and
`aheadN`). 0 keeps 16 and 4, and `Reader::train_rest` calls with 0, so
every reader trained before is trained as before. The read path is not
changed: a slot holds its own `back` and `ahead` and `pointer_source` reads
whatever a slot holds, on TRAIN and in serving alike. `POINTERS_ADDED`
stays 3 a target. The saved format already holds a full word for each. The
GPU train kernel (`reader_train.cu`) keeps its own 16 and 4 and is not
changed.

Run, wick host (`runs/c447/wide1`, binary v94), four readers trained by
`reader-save` with the candidate's arguments (`pair open precise,across`,
`frame+frame/hwarq`, TRAIN `bfbf581256a1`, mask `89e0732b5858`, trunk
tables `05df76adf882`) and one more choice each: none (`base`), `ahead10`
(`a10`), `back64` (`b64`), `back64,ahead10` (`a10b64`). Each is read by the
host `reader-replies` (limit 48) on the thirteen development panels:
m2-reply512 and, for blind and third, same, s, swapped, untold, q, qs. No
GPU read, no bar, no sealed panel.

Check before any count is used: `base` is byte-equal to the candidate
file `d00b5e4a1965`, and its thirteen exact counts equal the candidate's.

Expectations (my guesses, rated):

1. `a10b64` is exact on more than 100 of the 1,024 swapped replies, where
   the candidate is exact on 0 (four in ten). The rows there hold next and
   copy reads that have been right often; a new pointer has to outrank
   them, and it is right on the same turns too, so I do not expect most.
2. `a10b64` gains more than 50 exact over the candidate's 60 of 1,024 on
   the s panels (three in ten): on most of those replies no row is read at
   the fourth id, and a wider pointer does not make a row.
3. No wide arm loses more than 5 exact on m2-reply512 or on either same
   panel (five in ten). Three pointers a target are still taken, lowest
   `back` first, so a longer reach can push out a pointer taken today.
4. The untold panels stay at 0 for every arm (nine in ten).

Limits known before the run: host-trained readers and host reads only;
the GPU train kernel cannot train these arms and the GPU read kernel is
not run on them, so no arm here is a candidate until both are; one seed of
trunk tables; development panels read many times, no count here is a
milestone number; `with_reach` has no unit test beyond the byte check of
`base`; training time and file size are reported, not bounded.

## A reader trained with wider pointer limits: result (2026-11-25)

Plan and source `5a782b3d9f7f861f5bc661ac2846242863bc4304`. wick host,
conjunction-probe-v94 `118f2f31211a` (94 conjunction tests pass with cuda),
`reader-save` and `reader-replies` (limit 48), folder `runs/c447/wide1`.
No GPU read, no bar. The check passed: `base` is byte-equal to the
candidate file (`d00b5e4a1965`) and its thirteen exact counts equal the
candidate's.

Exact replies of 512 a panel:

| panel | base (16 back, 4 ahead) | a10 (16, 10) | b64 (64, 4) | a10b64 (64, 10) |
|---|---|---|---|---|
| m2-reply512 | 512 | 512 | 512 | 512 |
| blind same | 512 | 512 | 512 | 512 |
| third same | 512 | 512 | 512 | 512 |
| blind s | 19 | 19 | 23 | 24 |
| third s | 41 | 46 | 59 | 50 |
| blind swapped | 0 | 0 | 0 | 0 |
| third swapped | 0 | 0 | 0 | 0 |
| blind untold | 0 | 0 | 0 | 0 |
| third untold | 0 | 0 | 0 | 0 |
| blind q | 76 | 76 | 76 | 76 |
| third q | 16 | 16 | 16 | 16 |
| blind qs | 11 | 11 | 11 | 11 |
| third qs | 1 | 1 | 1 | 1 |

| arm | file | rows in memory | rows saved | bytes | TRAIN replies with an empty read | train ms |
|---|---|---|---|---|---|---|
| base | `d00b5e4a1965` | 494,733 | 376,192 | 37,440,114 | 3,578 | 7,489 |
| a10 | `2e45d685d772` | 513,912 | 385,038 | 38,383,694 | 3,217 | 9,306 |
| b64 | `aef0ccb5335f` | 496,498 | 375,925 | 37,971,620 | 3,578 | 9,079 |
| a10b64 | `a199a204a52e` | 536,568 | 392,850 | 39,299,878 | 3,217 | 10,906 |

Wider limits do not move swapped at all, and move s by at most 18 of 512
(third s, `b64`). Why, from `slot-trace` of `a10b64` on blind swapped
and blind s: on swapped the id at the fourth place is still named by
shared next 318, own copy 156, own next 22, own pointer 16, and on all 512
neither the answering row nor any other row read holds a slot that names
the right id. The wider pointers were not written into those rows. In
TRAIN a row gains reads only at a target none of its slots named
(`HeldRow`'s add returns once a read slot hit); on the turns TRAIN told,
the next or copy read of those rows is right, so no pointer is ever added
beside it, whatever its reach. On blind s the first wrong id is named by a
token slot on 286 and the ladder on 202 (candidate 212 and 281), no row
read holds the right id but the 40 at place 0, and no row is read at all
on 158.

So row 120's finding stands as a necessary condition only: the right id
is out of reach of the pointers TRAIN writes, and putting it in reach
changes nothing on swapped because TRAIN never writes a pointer where a
next or copy read already answers.

Expectations: 1 failed (`a10b64` exact on 0 of 1,024 swapped, not more
than 100). 2 failed (`a10b64` 74 of 1,024 on s against the candidate's
60, a gain of 14, not more than 50; the best arm is `b64` with 82). 3
held (no arm loses a reply on m2-reply512 or a same panel). 4 held.

Not done: no arm was trained where a row also gains the reads that name a
target a read slot already named (the `explain` read choice adds reads
only where token slots alone named it); no GPU train or GPU read of a wide
arm, the GPU train kernel keeps 16 and 4; the s gains were not traced by
reply; one seed of trunk tables; `with_reach` has no unit test beyond the
byte check. Development panels read many times; no count here is a
milestone number and no arm is a candidate.

## Pointers written beside a next or copy read: plan and expectations (2026-11-25, before any train or read)

After the owner's "Train that arm". Row 121 left one cause standing: in
TRAIN a row gains pointers only at a target none of its slots named, so
where a next or copy read answers on the told turns no pointer is written
beside it, and on the swapped panels the same row then reads next or copy
and names the wrong id.

What is added (host trainer only, a TRAIN choice, not saved, off unless
asked): `Asked::with_beside`, the third number of `Reader::train_reach`,
probe read choices `beside` and `besidefirst`. Under either, at a target a
next or copy slot of the row named and no pointer slot of it did, the row
also gains the pointers that name the target (at most three, the same
search and the same reach as before). Under `beside` each new pointer
starts right once. Under `besidefirst` it starts right once more than the
next or copy slot that named the target.

Why two: a row ranks its slots by times right of times it named anything
plus one, then a read before a token, then the larger count, then the
lower slot. A pointer added beside a next slot that is always right starts
behind it and both gain one a visit, so the next slot stays first and the
row reads as before; `beside` can change a reply only in a row whose next
or copy slot was sometimes wrong in TRAIN. `besidefirst` puts the pointer
first until it names a wrong id. The read path is not changed, a loaded
file reads as any other. `besidefirst` is a count the row did not earn: it
is a research arm, not a proposal for the candidate.

Arms (wick host, `reader-save` and `reader-replies`, limit 48, the
candidate's other choices): `base` (no choice), `bs` (`beside`), `bf`
(`besidefirst`), `bsw` (`beside,back64,ahead10`), `bfw`
(`besidefirst,back64,ahead10`). Thirteen development panels each. Check
before any count is read: `base` is byte-equal to the candidate file
`d00b5e4a1965`. If swapped is still 0 on `bfw`, `slot-trace` of it on
blind swapped.

Expectations, written before any run:

1. `bs` exact on swapped (1,024): more than 0 — three in ten. The next
   and copy slots that answer there are, I expect, never wrong in TRAIN.
2. `bfw` exact on swapped: more than 100 of 1,024 — four in ten; more
   than 0 — six in ten. Against: the right pointer of a swapped reply
   anchors on a question token whose TRAIN pointer is written for the
   told order, and may name the told id again.
3. `bf` or `bfw` loses at least one reply on m2-reply512 or a same panel
   (3 x 512) — six in ten: a pointer put first that later names a wrong
   id answers until its record falls.
4. Untold stays 0 of 1,024 on every arm — nine in ten.
5. Rows saved grow on every arm against `base` (376,192) — nine in ten.

Not covered by this plan: the GPU train kernel does not take the choice
and the GPU read is not run on an arm, so no arm is a candidate; the
order-free update (`free`) does not take it; `with_beside` and the changed
`HeldRow` add have no unit test of their own, the checks are the 94
conjunction tests and the byte-equal `base`; one seed of trunk tables;
development panels read many times, no count is a milestone number.

## Pointers written beside a next or copy read: result (2026-11-25)

Plan commit a6e617b95739bd728497e99870ff01885e627b12. wick host,
`conjunction-probe-v95` (`19f65dea8a33`), `runs/c447/beside1`, limit 48,
no GPU read. The 94 conjunction tests passed on wick with the cuda
feature. Check passed: `base` is byte-equal to the candidate file
`d00b5e4a1965`.

Negatives first: the arm does not make one swapped reply right. Every arm
is exact on 0 of 1,024 swapped replies, and the two arms that put the new
pointer first lose replies the candidate has.

Exact of 512 (`base`; `bs` beside; `bf` besidefirst; `bsw` beside with 64
back and 10 ahead; `bfw` besidefirst with 64 and 10):

| panel | base | bs | bf | bsw | bfw |
|---|---|---|---|---|---|
| m2-reply512 | 512 | 512 | 490 | 512 | 499 |
| blind same | 512 | 512 | 462 | 512 | 378 |
| third same | 512 | 512 | 476 | 512 | 456 |
| blind s | 19 | 19 | 18 | 24 | 25 |
| third s | 41 | 41 | 72 | 50 | 57 |
| blind swapped | 0 | 0 | 0 | 0 | 0 |
| third swapped | 0 | 0 | 0 | 0 | 0 |
| blind untold | 0 | 0 | 0 | 0 | 0 |
| third untold | 0 | 0 | 0 | 0 | 0 |
| blind q | 76 | 76 | 76 | 76 | 76 |
| third q | 16 | 16 | 16 | 16 | 16 |
| blind qs | 11 | 11 | 11 | 11 | 11 |
| third qs | 1 | 1 | 1 | 1 | 1 |

Files: `bs` `dfef3060d366`, `bf` `02258c91f481`, `bsw` `2c7f713def47`,
`bfw` `498627b98810`. Rows and slots saved: `base` 376,192 and 1,119,541;
`bs` 376,192 and 1,135,335; `bf` 572,660 and 2,287,256; `bsw` 392,850 and
1,212,537; `bfw` 649,151 and 4,396,376 (the file grows from 37 MB to 64
and 101 MB on `bf` and `bfw`).

`bs` reads every panel as `base` does and `bsw` reads every panel as row
121's `a10b64` did: a pointer added beside a next or copy slot stays
behind it, as the plan said it would where that slot is never wrong.

`slot-trace` of blind swapped (512 replies, all leave the reference at
the fourth id). Named there by: `base` shared next 358, own copy 116, own
next 22, own pointer 16; `bf` shared next 348, own copy 116, own next 20,
own pointer 16, shared pointer 12; `bfw` shared next 260, own copy 198,
own next 14, own pointer 20, shared pointer 20. A slot naming the right
id in the answering row: 0, 0 and 2 of 512; in another row read: 0, 0 and
5. A pointer TRAIN's search would write at that place for the right id
exists on 326 of 512 on each.

So the pointers TRAIN writes on the told turns are not the ones that name
the right id once the order is swapped. On the told turn a row takes the
first three pointers that name the target, nearest question token first;
put first in the row (`bf`, `bfw`), on swapped none of them names the
right id on all but 7 of 512, and a next or copy slot still names the
fourth id on 484 and 472 of 512. What those three pointers anchor on, and what they name on
swapped, was not traced.

Expectations: 1 failed (`bs` 0 of 1,024 on swapped). 2 failed both ways
(`bfw` 0 of 1,024). 3 held: `bf` loses 22, 50 and 36 and `bfw` 13, 134
and 56 on m2-reply512, blind same and third same. 4 held. 5 failed for
`bs` (rows equal to `base`, 15,794 more slots) and held for the others.

Not done: which pointers the row gained and what each names on swapped;
an arm that writes every pointer that names the target, or prefers one
anchored on the question token that tells the two facts apart; the s
gains (`bf` 72 on third s against 41) by reply; the lost same replies by
reply; no GPU train or read, so no arm is a candidate; `with_beside` has
no unit test; one seed. Development panels read many times; no count here
is a milestone number.

## Which pointers the rows gained: plan and expectations (2026-11-25, before any read)

After the owner's "Trace gained pointers". Row 122 left open which
pointers the rows of `bf` and `bfw` gained and what each names once the
order is swapped.

What is added (a trace only, no read or TRAIN path changed):
`Asked::slot_trace` also returns `pointers_held`, every pointer slot
(right at least twice) of every row the first wrong place reads, with its
tokens back, places ahead, wide or not, times right and wrong, its place
in its row and what it names there (nothing, the wanted id, the id the
reply named, another id); `pointers_searched`, the first three pointers
TRAIN's search would write there for the wanted id; and
`control_pointers_held`, the same slots at the control place of a reply
that is right there.

Reads (wick host, `slot-trace`, limit 48, control place 3, no train, no
GPU): `base`, `bf` and `bfw` of `runs/c447/beside1`, each on blind
swapped and blind same. Check: the counts row 122 gave for blind swapped
(named by, a slot naming the right id) come out the same.

Expectations, written before any read:

1. On blind swapped under `bf`, of the pointer slots held in the
   answering row, more than half name nothing at the fourth id — five in
   ten. Else they name the id the reply named.
2. On blind swapped, where the search finds a pointer for the right id
   (326 of 512), its first pointer's tokens back differ from every
   pointer the answering row holds on more than 300 — six in ten.
3. On blind same under `bf` at place 3 the answering row holds a pointer
   that names the right id on more than 400 of 512 — seven in ten.
4. Under `base` the answering row holds no pointer slot on more than 400
   of 512 swapped replies — seven in ten.

Not covered: the s panels and the lost same replies; why a held pointer
names nothing (no stand of its anchor, or its word before the value not
matching) is not split; `pointers_held` has no unit test; one panel pair;
development panels read many times, no count is a milestone number.

## Which pointers the rows gained: result (2026-11-25)

Plan commit 2663010f1d991b940d7c60b40a4e402be1caf499. wick host,
`conjunction-probe-v96` (`b5dfea93ad14`), `runs/c447/gain1` (summary
`gain.jq`), `slot-trace` with control place 3, limit 48, no train, no GPU
read. The 94 conjunction tests passed on wick. Check passed: blind
swapped gives row 122's counts again (named by, a slot naming the right
id 0, 0, 2 and 0, 0, 5, a searched pointer on 326).

Negatives first: this corrects rows 121 and 122. The candidate's rows are
not short of pointers. On 494 of 512 blind swapped replies the answering
row of `base` already holds pointer slots (none on 18); on 420 one of
them names the id the reply named, on 74 another id, on none the right
id. On blind same the same slots name the right id on 420 of 512. They
were written at earlier output errors and rank below the next or copy
slot. So what the rows lack is not a pointer beside the read but a
pointer that follows the question when the order is swapped.

Blind swapped, the answering row at the fourth id (512 replies; `base`,
`bf`, `bfw`):

| the row's pointer slots | base | bf | bfw |
|---|---|---|---|
| holds none | 18 | 8 | 0 |
| all name nothing | 0 | 8 | 54 |
| one names the id the reply named | 420 | 492 | 354 |
| one names another id (none the reply's) | 74 | 4 | 102 |
| one names the right id | 0 | 0 | 2 |
| slots in all: nothing / reply's id / another / right | 194 / 950 / 886 / 0 | 1,650 / 768 / 356 / 0 | 1,970 / 669 / 169 / 2 |
| first slot of the row is a pointer naming nothing | 0 | 324 | 288 |
| first slot is a pointer naming the reply's id | 16 | 14 | 12 |
| first slot is not a pointer | 496 | 174 | 212 |

The pointers `besidefirst` put first name nothing on swapped on 324 and
288 of 512, and nothing on blind same too (318 of 500 and 276 of 494
replies right at place 3): right at the place they were written and
silent elsewhere, they hold the first slots and the row answers from the
next or copy slot behind them. They gain no wrong count for naming
nothing.

The pointer TRAIN's search would write for the right id on swapped (326
of 512): its tokens back and places ahead are 8 and 4 on 118, 8 and 3 on
80, 9 and 3 on 76, 10 and 3 on 38. The answering row holds no pointer
with that back and ahead on 258 (`base`), 252 (`bf`), 290 (`bfw`), and
none with that back on 142, 174, 206. On the other 68, 74 and 36 the row
holds a pointer with the same back and ahead that does not name the right
id: it differs in the word before the value or in wide. The most held
slots of `base`: 1 back 2 ahead (another id, 482), 7 and 2 (the reply's
id, 404), 8 and 3 (the reply's id, 200).

Blind same, `bf` and `bfw` (462 and 378 exact): all 50 and 134 replies
that leave the reference are named by a pointer (own 30 and 112, shared
20 and 22) while a slot naming the right id is in the answering row.

Expectations: 1 held (1,650 of 2,774 slots name nothing under `bf`). 2
failed (the back of the searched pointer is unheld on 174 of 326, not
more than 300). 3 held (480 of the 500 replies right at place 3). 4
failed: under `base` the answering row holds no pointer on 18, not more
than 400; I had rows 121 and 122 wrong on this.

Not done: which question token each held and each searched pointer
anchors on, and whether it is one both facts share; the 68, 74 and 36
split by word before the value and wide; why a pointer names nothing (no
stand or no matching word); third panels, s panels; `pointers_held` has
no unit test; one seed. Development panels read many times; no count here
is a milestone number.

## What the pointers anchor on: plan and expectations (2026-11-25, before any read)

After the owner's "Trace the anchors". Row 123 left open which question
token each held and each searched pointer anchors on, and whether both
facts share it.

What is added (a trace only): each `pointers_held` slot and each
searched pointer carries `anchor`: the question token's id, the earlier
places in the window it stands at (as the reader's stand codes it, with
the token before it for a wide pointer), how many of those stands have
the pointer's word just before the value, and which stand the pointer
reads from, counted from the latest (0).

Reads (wick host, `slot-trace`, limit 48, control place 3, no train, no
GPU): `base` of `runs/c447/beside1` (the candidate's bytes) on blind
swapped and blind same. Check: row 123's counts for `base` come out
again (holds none 18, reply's id 420, another 74; searched 326).

Expectations, written before any read:

1. On blind swapped, of the held pointers of the answering row that name
   the id the reply named, more than three in four anchor on a token that
   stands at two or more earlier places — seven in ten: both facts share
   the anchor and the pointer takes the latest.
2. Of those, more than three in four read from the latest stand (0) —
   seven in ten.
3. The first searched pointer for the right id (326) anchors on a token
   with two or more stands and reads a stand that is not the latest on
   more than 250 — six in ten: the word before the value, not the anchor,
   tells the facts apart.
4. A searched pointer whose anchor stands at exactly one earlier place
   (an anchor only the asked fact holds) exists on fewer than 50 of 326 —
   five in ten.

Not covered: what the anchor tokens are as text (ids only); the held
pointers that name nothing; third and s panels; `anchor_of` has no unit
test; the word match is counted as the pair stand reads it; development
panels read many times, no count is a milestone number.

## What the pointers anchor on: result (2026-11-25)

Plan commit 490f51fec2be5625aa2824c7c3c4d2df89cbd668. wick host,
`conjunction-probe-v97` (`a719fd839857`), `runs/c447/anchor1` (summary
`anchor.jq`), `slot-trace` of the candidate's bytes (`d00b5e4a1965`) with
control place 3 on blind swapped and blind same, limit 48, no train, no
GPU read. The 94 conjunction tests passed on wick. Check passed: row
123's counts come out again (holds none 18, the reply's id 420, another
74; a searched pointer on 326).

Negatives first: my reading that both facts share the anchor and the
pointer takes the latest stand is wrong on most slots. Three of four
guesses failed.

Blind swapped, the answering row at the fourth id. The 950 held pointer
slots that name the id the reply named: the anchor token stands at one
earlier place on 718 and at two or more on 232; the slot reads the latest
stand on 834 and the one before it on 116; every one has exactly one
stand with its word before the value. Their anchor tokens, by id: 1541
(342 slots), 2097 (244), 349 (204), 463 (80), 275 (42), 435 (38). On
blind same the slots of the same rows that name the right id at place 3
anchor on the same tokens (1541 342, 2097 236, 349 204, 463 72, 275 42,
435 38): they are the same slots.

The first pointer the search would write for the right id (326 of 512):
its anchor is token 349 on 270, 463 on 42, 960 on 6, 1541 on 4, 2097 on
4. The anchor stands at two or more earlier places on 258 and at one on
68; the pointer reads the latest stand on 197 and the one before it on
129; each has exactly one stand with its word. A searched pointer whose
anchor stands once exists on 70.

Reply by reply (326): the answering row holds a pointer naming the
reply's id on the searched pointer's anchor token on 118 (on 8 of them at
the same stand, reading 2 ahead where 4 is wanted); on another anchor
token only on 128; it holds no pointer naming the reply's id on 80.

So the held pointers mostly anchor on question tokens 1541 and 2097,
which stand once before the reply, and read a fixed number of places
after that one stand: where the told order puts the value. The pointer
that reads the right id after the swap anchors on another question token,
349, which stands at several places and whose stand is picked by the word
before the value. The rows hold 204 slots on 349 too, with another reach
or word.

Expectations: 1 failed (232 of 950, not more than three in four, anchor
on a token with two or more stands). 2 held (834 of 950 read the latest
stand). 3 failed (129 of 326 have two or more stands and read one that is
not the latest, not more than 250). 4 failed (a searched pointer with a
one-stand anchor on 70, not fewer than 50).

Not done: what tokens 1541, 2097, 349 and 463 are in the turn (ids only;
the place of each in the question and in the facts was not read); how the
swapped panel is built was not re-read, so "where the told order puts the
value" is read from the slots, not from the panel's construction; the
held pointers that name nothing or another id; third and s panels;
`anchor_of` has no unit test; one seed. Development panels read many
times; no count here is a milestone number.

## Where the anchor tokens stand: plan and expectations (2026-11-25, before any read)

After the owner's "Place the tokens". Row 124 left open where tokens
1541, 2097, 349 and 463 stand in the question and the facts, and how the
swapped panel differs from the same panel.

No source change: a jq read on wick of the panel files (ids) joined by
row with `runs/c447/anchor1/base.swapped.json`. Before this plan only the
shape of a panel row was looked at (an id, a prompt of ids, a reference
of ids; the first row's lengths 75 and 12).

Reads: blind same and blind swapped, 512 rows each, by row: how the two
prompts and the two references differ (lengths, places that differ,
whether one is a reordering of the other); for each of the four tokens
how often it stands in the prompt, how far its last stand is before the
reply and how far its earlier stands are; how far before the reply the
wanted fourth id and the id the reply named stand. Check: the trace is
row for row the panel (the wanted id of the trace is the reference's id
at the trace's place on all 512).

Expectations, written before the read:

1. Tokens 1541 and 2097 each stand exactly twice in the prompt (once in
   the question, once before) on more than 400 of 512 — six in ten.
2. Token 349 stands three or more times on more than 250 — six in ten.
3. The swapped prompt is a reordering of the same prompt (the same ids,
   the same length) on more than 500 — seven in ten; the two references
   are equal on more than 500 — five in ten.
4. On swapped the wanted fourth id stands further before the reply than
   the id the reply named on more than 400 — six in ten.

Not covered: what the tokens are as text; third, s, q and untold panels;
the TRAIN turns; no reader is read; development panels read many times,
no count is a milestone number.

## Where the anchor tokens stand: result (2026-11-25)

Plan commit 5f6b37b2b29319d6ce0a720365851c49996b9949. wick host, jq
reads of the blind same and blind swapped panels joined with
`runs/c447/anchor1/base.swapped.json` (`place.jq`, `place2.jq`,
`place3.jq` and their outputs in `runs/c447/anchor1`). No source change,
no reader read. Check passed: the trace is row for row the panel (512 of
512).

Negatives first: rows 119 to 124 read the swapped panels wrongly, and
the fault is mine. `swapped.json` is a control. `m2-reword` in
`conjunction-probe.rs` says so where it builds it: the two statements
carry each other's value and the references are unchanged, "so a reader
that reads the asked role's statement gives the other value". A reader
that follows the statements is exact on 0 of 512 there by construction.
The candidate's 0 of 1,024 on swapped is what the control asks of it, not
a fault to mend; an arm exact on swapped would be answering against what
the prompt states. I carried "panels' construction not re-read" as a
caveat through six rows and did not re-read it until now.

What the read shows:

- The swapped prompt is the same prompt's ids in another order on 512 of
  512, of the same length, and the references are equal on 512.
- Tokens 1541 and 2097 (the anchors of most held pointers) stand in the
  question and at one earlier place on 256 and 176 rows. On same the
  wanted fourth id stands 2 places after that earlier stand on 232 of 256
  and 172 of 176. On swapped the id the reply named stands there on the
  same 232 and 172, and the wanted id is within 4 places after it on 2
  and 2. The earlier stand is the opening of the asked role's statement;
  the candidate's pointer reads the value that statement now carries.
- Token 349 (the anchor of the searched pointer) stands three or more
  times on 318 rows and twice on 184. The wanted id and the named id each
  stand 3 or 4 places after a stand of it on about 385 of 502: it stands
  in both statements.
- The wanted id stands further before the reply than the named id on 256
  and nearer on 256: the order of the statements does not decide the
  reply.

An added read, not in the plan: the candidate's saved replies on the two
swapped panels (`runs/c447/wide1/base.*-swapped.json`, the candidate's
bytes `d00b5e4a1965`) against the reply a reader of the asked statement
gives (the reference with its value replaced by the value standing where
the reply's fourth id stands, up to the statement's end). Equal on 480 of
512 on blind swapped and 480 of 512 on third swapped; equal to the
reference on 0. The other 32 on each were not resolved: my rebuilding of
the stated value from ids is rough (it found five different ids as the
statement's end).

So on the swapped control the candidate gives the stated value on at
least 480 of 512 on each panel. Rows 121 and 122 trained arms to move a
count that should stay at 0, and `besidefirst` lost same replies for it.
The untold panels are the same kind of control (the asked role's
statement is left out, the reference unchanged): 0 exact there is also
what a reader of the statements gives, and what the candidate does say
there was read in rows 118 and 119.

Expectations: 1 failed (1541 stands twice on 256 and 2097 on 176, not
more than 400). 2 held (349 three or more times on 318). 3 held both
ways (a reordering on 512, references equal on 512). 4 failed (further
on 256, not more than 400).

Not done: the 32 replies on each swapped panel that are not the rebuilt
stated-value reply; the same count for the untold panels (what a reader
should say with the statement left out is not defined by the panel); a
`reader-replies` count against stated-value references written by
`m2-reword` itself rather than rebuilt in jq; the s, q and qs panels,
where the references do follow the statements and the candidate's 60 of
1,024 and 104 of 2,048 remain real gaps; what the tokens are as text.
Development panels read many times; no count here is a milestone number.

## Stated-value references for the two controls: plan and expectations (2026-11-25, before any run)

The owner's "Score stated values". Row 125 rebuilt the stated-value reply
in jq and left 32 replies on each swapped panel unresolved. This writes
the references with the grammar's own parser and scores the candidate
against them.

Source change, one command and no reader change: `conjunction-probe
m2-stated GRAMMAR_JSON PANEL_JSON OUT_JSON` parses each prompt with
`M2Grammar::parse`, keeps the prompt, and writes the reference
`reply(asked role, value)` where the value is that of the asked role's
statement in the prompt (the later one where it stands twice). Where no
statement of the asked role stands (the untold panels), the value is
that of the later statement, the only value the prompt holds: that
reference says what an echo gives and is right about nothing. The
command refuses to write over a file and prints how many rows have the
asked role stated, stated twice, and how many references are unchanged.
It has no unit test; its check is below.

Plan, wick host only, no train, no GPU read, no bar:

1. Build v98 from the tree with this command; the 94 conjunction tests.
2. Check: `m2-stated` on blind `same.json` and third `same.json` must
   give references unchanged on 512 of 512 each. If not, stop and report.
3. `m2-stated` on blind and third `swapped.json` and `untold.json`, into
   `runs/c447/stated1`.
4. `reader-replies` of the candidate (`runs/c447/pair1/hwarq.uorrdr`,
   `d00b5e4a1965`, limit 48, trunk key `05df76adf882`) on the four new
   panels, and on the two unchanged `same.json` as the check that the
   binary reads as before (478 and 468 of 512 in row 120's table, to be
   compared with what was recorded).

Expectations, written before any run:

1. Swapped, references unchanged by `m2-stated`: 0 of 512 on each (nine
   in ten); asked role stated on 512, twice on 0.
2. Candidate on swapped with stated references: 480 or more of 512 on
   each panel (eight in ten); 512 on either (two in ten).
3. Untold: asked role stated on 0 of 512 on each (nine in ten).
4. Candidate on untold with the other statement's value: more than 256
   of 512 on each (four in ten). Rows 118 and 119 read these replies as
   mostly naming a value from the prompt, but I did not count against
   this reference.

Not covered: the s, q and qs panels (their references already follow the
statements); m2-reply512; any trained arm; a second seed. A count
against a reference written here is a description of what the candidate
says on a control, not a count of right answers, and for untold no right
answer is defined by the panel. Development panels read many times; no
count here is a milestone number.

## Stated-value references for the two controls: result (2026-11-25)

Plan commit `ab9d6a5d02b022844d972ea74f4ffc9826808422`. wick host,
`runs/c447/stated1`, conjunction-probe-v98 `476aae0e87f9`, candidate
`d00b5e4a1965`, trunk key `05df76adf882`, grammar `90429301dccb`. The 94
conjunction tests passed on wick. No train, no GPU read, no bar.

Check passed: `m2-stated` gives the references of blind `same.json` and
third `same.json` unchanged on 512 of 512 each, and the candidate is
exact on 512 of 512 on each with v98, as row 117 recorded. The plan
named 478 and 468 for these two; that was my recollection and it was
wrong, the recorded counts are 512 and 512.

| panel (512 each) | asked role stated | references unchanged | candidate exact against the written reference |
|---|---|---|---|
| blind swapped | 512 | 0 | 512 |
| third swapped | 512 | 0 | 512 |
| blind untold | 0 | 0 | 0 |
| third untold | 0 | 0 | 0 |

- Swapped: the candidate gives the value the asked statement carries on
  every prompt of both panels. The 32 replies on each that row 125 left
  unresolved were a limit of my jq rebuild.
- Untold, against the other statement's value: exact 0 on each. The
  first three ids are right on 472 of 512 (the reply's opening); the
  fourth id of the reply stands nowhere in the prompt on 512 of 512. The
  512 replies are 7 distinct ones (the most frequent on 216, 84 and 44),
  and they are the same 512 replies on the blind and the third panel,
  whose prompts differ. So with the asked statement left out the
  candidate does not echo the statement that stands; it gives one of a
  few fixed replies with a value the prompt does not hold.

Expectations: 1 held (0 unchanged, stated on 512, twice on 0). 2 held,
and at its upper end (512 on both, which I gave two in ten). 3 held
(stated on 0). 4 failed (0 of 512 on each, not more than 256).

Not done: which values the 7 untold replies carry and where the TRAIN
turns hold them (ids only were counted, and the TRAIN turns were not
read); what a reader should say on untold is not defined by the panel,
so the 0 there is not a count of wrong answers against a right one; the
40 untold replies whose opening is not the reference's; s, q and qs;
trained arms; one seed. `m2-stated` has no unit test. Development panels
read many times; no count here is a milestone number.

## What the candidate says on the s panels: plan and expectations (2026-11-25, before any read)

The owner's "Work on s panels". The builder was read first this time:
`m2-reword` writes `s-NAME.json` with both statements under openings the
grammar does not hold (9 for each role on the blind level, taken by the
row's index), the question and the references unchanged. So the value is
stated in the prompt and the reference is the right answer: the
candidate's 19 of 512 (blind s) and 41 of 512 (third s) are real gaps.
Row 117 found the replies leave the reference at the fourth id, where
the answering row gives its own token on 366 and 325 and reads a pointer
on 84 and 100. Rows 124 and 125 found the held pointers anchor on the
grammar's statement-opening tokens. Row 126 found 7 fixed replies on
untold. The reading to test: on s the grammar's opening tokens are gone,
the pointer has nothing to anchor on, and the row falls back to the same
fixed reply it gives on untold.

Plan, wick host, jq only, no source change, no build, no reader read, no
bar. For blind s and third s, row by row, join the panel (prompt,
reference), the candidate's saved replies (`runs/c447/wide1/base.*-s.json`,
`d00b5e4a1965`) and the candidate's untold replies for the same row
(`runs/c447/stated1`). Count:

- the s reply exact; equal to the row's untold reply; neither;
- of the non-exact, the reply's fourth id standing in the prompt;
- exact by the opening of the asked role's statement (the row's index
  modulo the number of openings) and by asked role;
- the tokens 1541, 2097, 349 and 463 standing before the question turn.

Check first: the exact counts must repeat 19 and 41, and the saved
replies must be 512 rows aligned with the panel.

Expectations, written before the read:

1. The s reply equals the row's untold reply on more than 300 of 512 on
   each panel (six in ten).
2. Of the non-exact s replies, the fourth id stands in the prompt on
   fewer than 150 on each panel (six in ten).
3. Eight in ten or more of the exact replies fall under at most 2 of the
   asked statement's openings on each panel (five in ten).
4. Tokens 1541 and 2097 stand before the question on fewer than 100 of
   512 on each panel (five in ten).

Not covered: what the tokens are as text; the q and qs panels; a trace
of the slots on s (row 117 has one); any trained arm or fix; one seed.
Development panels read many times; no count here is a milestone number.

## What the candidate says on the s panels: result (2026-11-25)

Plan commit `b076396b53e093b8d08665b30853ffb8aca92e11`. wick host, jq
only (`runs/c447/stated1/s.jq`, outputs `s.blind.out`, `s.third.out`),
the candidate's saved replies `runs/c447/wide1/base.*-s.json`
(`d00b5e4a1965`), no source change, no build, no reader read, no bar.

Check passed: 512 replies aligned with 512 rows on each panel; exact
repeats 19 (blind s) and 41 (third s).

| of 512 | blind s | third s |
|---|---|---|
| exact | 19 | 41 |
| equal to the row's untold reply | 490 | 436 |
| neither | 3 | 35 |
| neither, fourth id stands in the prompt | 3 | 35 |
| neither, first three ids right | 3 | 10 |
| distinct replies | 25 | 66 |

- On s the candidate gives, row for row, the reply it gives when the
  asked statement is left out: 490 and 436 of 512. The value stands in
  the prompt and is not read.
- The exact replies fall under single openings. Blind s: all 19 under
  home opening 0 (asked home, 28 or 29 rows of the panel). Third s: 23
  under job opening 6 and 18 under home opening 0 (28 or 29 rows each).
  No exact reply under any other of the 18 openings on either level.
- Tokens before the question turn: blind s 1541 on 0, 2097 on 57, 349 on
  57, 463 on 57; third s 1541 on 114, 2097 on 114, 349 on 86, 463 on 0.

An added read, not in the plan: each new opening against the grammar's
openings of the same role, by the longest shared ending. The three
openings that hold every exact reply are the only three whose last two
tokens are the last two of a grammar opening of the same role (blind
home 0 and third home 0 end as the grammar's home openings do, with
2097 second from the end; third job 6 ends as the grammar's first job
opening does, with 1541 second from the end). Every other new opening
shares at most its last token. Five other openings hold one of the
anchor tokens at another place (blind home 1 holds 463, blind home 5
holds 349, third job 2 holds 349, third job 5 holds 1541, third home 6
holds 2097) and none of them has an exact reply.

So the candidate reads the value by a token standing at a fixed place
before it. Where a reworded statement keeps that token at that place the
value is read (19 of 28 or 29, 23 and 18 of 28 or 29); where the token
is gone or stands elsewhere the row gives its fixed reply. This agrees
with row 125 (the wanted id stands 2 places after the anchor) and is the
gap a statement in other words opens.

Expectations: 1 held (490 and 436, more than 300). 2 held (3 and 35,
fewer than 150). 3 held (one opening on blind s, two on third s). 4 held
on blind s (0 and 57) and failed on third s (114 and 114, not fewer
than 100).

Not done: why 9 or 10 rows under a kept ending are still not exact; the
35 third s replies that are neither (their fourth id is in the prompt,
which value it is was not read); whether any token of a reworded
statement stands at a fixed place before the value on every row (the
searched pointers of `slot-trace` on s would say); q and qs; what the
tokens are as text; no arm trained and no fix proposed; one seed.
Development panels read many times; no count here is a milestone number.

## Tokens at a fixed place before the value on s: plan and expectations (2026-11-25, before any read)

The owner's "Trace s anchors". Row 127 found the candidate reads the
value only where a reworded opening keeps a grammar opening's last two
tokens. The question here: does any token stand at a fixed place before
the value across the reworded openings, so that a pointer could read
the value there at all, and does the reader's own search find one?

Plan, wick host, no source change, no build, no train, no GPU read, no
bar. Two reads on blind s and third s, with blind same and third same
as the control of the first:

A. The panels alone (jq, no reader). For each row find the asked
   statement (its opening, the value from the reference, the period) and
   take the tokens 1, 2, 3 and 4 places before the value's first id. Per
   asked role and place: the most frequent token and the rows it covers;
   and how often that token stands exactly once before the question.
   Check first: the asked statement is found on 512 of 512, and on the
   same panels the token 2 places before is 1541, 2878 or 2097 on every
   row (the grammar's openings).
B. The reader's search (`slot-trace` of conjunction-probe-v97
   `a719fd839857`, candidate `d00b5e4a1965`, limit 48, control place 3,
   as in row 124): on the replies that leave the reference, whether a
   searched pointer names the wanted id, the first one's anchor token,
   how many times it stands, and its back and ahead.

Expectations, written before the reads. From row 127's added read I
already know most third openings and seven of nine blind home openings
share their last token with a grammar opening, and no blind job opening
does; guesses 1 and 2 lean on that.

1. Third s: one token per asked role stands 1 place before the value on
   more than 400 of 512 rows in all (eight in ten).
2. Blind s: the same count is fewer than 300 of 512 (seven in ten).
3. A searched pointer for the wanted id exists on more than 400 of the
   departing replies on each panel (six in ten).
4. On third s the first searched pointer anchors on a last token of a
   grammar opening (435, 268 or 315) on more than half of the replies
   where one exists (five in ten).

Not covered: what the tokens are as text; whether TRAIN ever writes a
pointer on such an anchor (no train is run); q and qs; one seed.
Development panels read many times; no count here is a milestone number.

## Tokens at a fixed place before the value on s: result (2026-11-25)

Plan commit `6b18460592aafd6c0c911c746fe3d3f36b359656`. wick host,
`runs/c447/sanchor1` (`fix.jq`, `sanchor.jq`, `ctx.jq` and their
outputs), `slot-trace` of conjunction-probe-v97 `a719fd839857` on the
candidate `d00b5e4a1965`, limit 48, control place 3. No source change,
no build, no train, no GPU read, no bar.

Check passed: the asked statement is found on 512 of 512 on all four
panels; on blind same and third same the token 2 places before the
value is 2097 on 256, 1541 on 240 and 2878 on 16.

A. The panels alone. Rows of 512 covered by the most frequent token per
asked role at each place before the value (and of those, the rows where
that token stands once before the question):

| place before the value | blind same | third same | blind s | third s |
|---|---|---|---|---|
| 1 | 496 (496) | 496 (472) | 455 (455) | 455 (351) |
| 2 | 496 (496) | 496 (496) | 114 (114) | 115 (115) |
| 3 | 480 (256) | 480 (256) | 58 (49) | 87 (87) |
| 4 | 480 (16) | 480 (16) | 87 (14) | 113 (85) |

- One place before the value a single token per role covers 455 of 512
  on each s panel: on blind s token 450 on all 256 job rows and 315 on
  199 home rows; on third s 435 on all 256 job rows and 315 on 199 home
  rows. 435 and 315 are the tokens the grammar's own openings end in
  (435 on 240 and 315 on 256 of the same panels); 450 is not.
- Two places before, where the candidate's pointers anchor (1541, 2097),
  no token covers more than 85 rows of a role on s.

B. The reader's search on the replies that leave the reference (493 on
blind s, 471 on third s). The search tries anchors among the last 16
tokens before the reply's place and reads up to 4 ahead of the anchor's
earlier stand:

| | blind s | third s |
|---|---|---|
| a searched pointer names the wanted id | 119 | 177 |
| its first anchor stands once | 64 | 130 |
| its first anchor is 435, 268 or 315 | 11 | 62 |
| most frequent first anchor and ahead | 340 ahead 4 on 28 | 435 ahead 1 on 62 |

So on 374 of 493 and 294 of 471 departing replies no pointer within the
search's bounds names the wanted id at all.

An added read, not in the plan (`ctx.jq`): a pointer anchors on a token
of the question or the reply so far and reads ahead of where that token
stood before, so the token before the value helps only if it also
stands there. The token one place before the value also stands in the
question turn or the reply's first three ids on 209 of 512 (blind s),
475 (third s), 496 and 496 (same panels). Some token within 4 places
before the value does, with its latest earlier stand there, on 273
(blind s), 461 (third s), 512 and 512.

Reading: on the grammar's wording the question and the statement share
tokens right before the value, and the pointer follows them. On blind s
the shared tokens are gone on about half the rows (273 of 512), which
bounds what any pointer of this kind can read there. On third s they are
there on 461 rows by my count, yet the search finds a pointer on 177 of
471 and the candidate is exact on 41. That difference is not explained
by this read.

Expectations: 1 held (third s 455, more than 400). 2 failed (blind s
455, not fewer than 300: every blind job opening ends in token 450,
which row 127's added read could not show because 450 is not a grammar
ending). 3 failed (119 and 177, not more than 400). 4 failed (62 of
177, not more than half).

Not done: why the search finds a pointer on 177 of third s where my
count gives 461 (the question turn and reply prefix are 18 to 25 tokens
and the search looks back 16; the wide and narrow word match and the
choice of the earlier stand were not read against the rows); whether
TRAIN writes a pointer on 435 or 315 at 1 ahead, and whether the row
ranking would use it; what the tokens are as text; q and qs; one seed.
`ctx.jq` has no check of its own beyond the same panels giving 512.
Development panels read many times; no count here is a milestone number.

## Why the search finds so few pointers on third s: plan and expectations (2026-11-25, before any read)

The owner's "Trace the search". Row 128 left open why `slot-trace`
finds a pointer naming the wanted id on 177 of 471 departing third s
replies where my count of readable rows gave 461.

Read first, in `conjunction.rs` (`pointer_source`, `Entry::pointer`, the
search in `slot_trace`): at the reply's place the search tries as anchor
each of the last 16 tokens before it (`POINTER_BACK`), and for each an
earlier stand of that token from which the wanted id is 1 to 4 places
ahead (`POINTER_AHEAD`), or the anchor itself at 0 ahead. At the fourth
id of the reply the last 16 tokens are the reply's three ids, the six
ids that open the assistant turn and the last seven of the question. My
count in row 128 took the whole question turn (18 to 25 tokens with the
reply's opening). So the guess: the shared token stands in the question
more than 16 places back.

Plan, wick host, jq only, no source change, no build, no reader read,
no bar. Rebuild the search in jq on blind s, third s and the two same
panels, at the fourth id (wanted = the reference's fourth id), narrow
pointers only, token equality for the stand, with a look-back of 16 and
with the look-back open to the start of the question turn. Count rows
where a pointer exists under each, the smallest back that finds one,
and compare the 16-back answer row by row with `slot-trace`
(`runs/c447/sanchor1`) on the replies that depart at the fourth id.

Expectations, written before the read:

1. The jq rebuild at 16 back agrees with `slot-trace` on whether a
   pointer exists on 95 in 100 or more of the replies departing at the
   fourth id, on each s panel (six in ten; the reader compares stand
   codes, my rebuild compares tokens).
2. With the look-back open a pointer exists on more than 400 of 512 on
   third s (seven in ten) and on fewer than 300 on blind s (seven in
   ten).
3. On third s the smallest back that finds a pointer is 16 or more on
   more than 200 rows (six in ten).

Not covered: whether TRAIN would write such a pointer and whether the
row ranking would use it; a reader with a longer look-back (no source
change, no train); wide pointers; q and qs; one seed. Development
panels read many times; no count here is a milestone number.

## Why the search finds so few pointers on third s: result (2026-11-25)

Plan commit `564a60391a657e1b73b7021388bbd3fa3a541505`. wick host, jq
only (`runs/c447/sanchor1/search.jq`, `search2.jq`, `search3.jq` and
their outputs), compared with the `slot-trace` of row 128. No source
change, no build, no reader read, no bar.

The plan's reading of the code was wrong in one point, and its guess
failed with it. A place's `start` is the prompt's length, at every id of
the reply (`slot_trace`, and the reply paths set it the same way). So
the 16 anchors the search tries are the last 16 tokens of the prompt:
the six ids that open the assistant turn and the last ten of the
question. The reply's own ids are never anchors. I had written that the
reply's three ids are among them.

The planned rebuild (`search.jq`, reply ids taken as anchors) did not
agree with the trace: on the replies departing at the fourth id it
agreed on 306 of 450 (blind s) and 170 of 400 (third s). Its other
counts stand under that wrong model only: a pointer within 16 back on
288 and 488 of 512, with the look-back open on 305 and 502, the
smallest back 16 or more on 17 and 14. The look-back is not what hides
the pointers.

Two added reads, not in the plan. `search2.jq` adds the reader's rule
for the stand a pointer reads (bound to the word before the value, the
latest stand of the anchor token with that word); still no agreement
(306 and 169). `search3.jq` then takes the anchors from the prompt
alone, and agrees with the trace on every reply departing at the fourth
id:

| | blind s | third s |
|---|---|---|
| replies departing at the fourth id | 450 | 400 |
| rebuild and trace agree on whether a pointer exists | 450 | 400 |
| a pointer exists, both | 116 | 162 |
| the same first pointer (back, ahead), both | 116 | 162 |

Over all 512 rows, at the fourth id, a pointer that names the wanted id
under the reader's rule:

| anchors taken from | blind s | third s |
|---|---|---|
| the prompt's last 16 tokens (what the reader does) | 153 | 247 |
| those and the reply's own three ids | 288 | 427 |
| of which the reply's third id, 1 ahead | 199 | 332 |

The reply's third id is 435 for a job reply and 315 for a home reply
(the grammar's `replies`). These are the tokens that stand one place
before the value on the s panels (row 128: 435 on all 256 third s job
rows, 315 on 199 home rows of each panel). So the reply itself, by the
time it reaches the value, has just said the word the statement says
before its value, and the reader cannot anchor on it because it anchors
on the question only. On third s 39 and 84 more rows lose that read to
a later stand of the same token (before the question, and in the
question).

Expectations: 1 failed (the planned rebuild agreed on 306 of 450 and
170 of 400, not 95 in 100; the corrected one agrees on all). 2 held on
third s (502) and failed on blind s (305, not fewer than 300), both
under the wrong model. 3 failed (14 rows, not more than 200).

Not done: a reader that may anchor on the reply's own ids (a source
change in the read and in TRAIN, no train run here); whether TRAIN
would then write that pointer and the ranking use it; whether such an
anchor costs replies on the same panels and m2-reply512; the 113 blind
s home rows and all 256 blind s job rows where the reply's third id
does not stand before the value (job openings end in 450); the place's
floor (the context window) was taken as the prompt's start and the
agreement suggests that is right on these panels; wide pointers; q and
qs; one seed. Development panels read many times; no count here is a
milestone number.

## Pointers anchored on the reply so far: source, plan and expectations (2026-11-25, before any run on wick)

The owner's "Build that arm". Row 129: the reader's pointers anchor on
the last 16 tokens of the prompt only; on the s panels the reply's own
third id is the word the statement says before its value.

Source (`conjunction.rs`, `free.rs`, `saved.rs`, `flat.rs`, the probe):

- A pointer slot's `back` from 128 up (`REPLY_ANCHOR`) anchors on the
  reply's own id `back - 128` places before the reply's end
  (`anchor_place`); below 128 it is as before, a token before the reply.
  A reply anchor reads nothing before the reply has that id and never
  falls back on the question. The stand it reads, the word before the
  value and the reach ahead are the same operator as before
  (`pointer_source`). One operator in TRAIN and in the read (D85); the
  slot's bytes in the reader file are unchanged in shape (`back` is one
  byte).
- A TRAIN choice, not saved, `replyN` or `replyfirstN` (N 1 to 8): the
  pointers TRAIN tries also anchor on the reply's last N ids, after or
  before the question's tokens (TRAIN keeps the first three that read
  the target). Without the choice TRAIN tries what it tried before.
- `with_reach` now refuses a question reach past 128 tokens back (it
  took up to 255); no arm used more than 64.
- The flat tables (the GPU read) refuse a reader that holds a
  reply-anchored pointer. These arms are read on the host only; no GPU
  read of them exists and none is claimed.
- A unit test, `a_pointer_anchors_on_the_reply_so_far`: the anchor
  places, what such a pointer names, none before the reply's first id,
  and the order TRAIN tries. On the laptop the 95 conjunction tests pass
  and the probe builds.
- On the laptop the whole discrete library suite gives 555 passed and 1
  failed: `tests::apply_calls_are_confined_to_bounded_fixture_and_admitted_transition`
  in `lib.rs` names a call in `native_vector_device.rs` its list does
  not hold. Neither that file nor the test's list is changed on this
  branch against main; I did not run it on a main checkout. Not fixed
  here, listed as a follow-up.

Plan, wick host, no GPU train, no GPU read, no bar. Build v99, the
conjunction tests, then five arms trained as the candidate was
(`reader-save ... pair open CHOICES frame+frame/hwarq`, trunk key
`05df76adf882`) and read with `reader-replies` (limit 48) on the
thirteen development panels, and on the two stated-value swapped panels
of row 126: `base` (`precise,across`), `r1` (`reply1`), `r3` (`reply3`),
`rf1` (`replyfirst1`), `rf3` (`replyfirst3`).

Check first: the `base` arm's file must be the candidate's bytes
(`d00b5e4a1965`). If not, the source change moved the reader without
the choice: stop and report.

Expectations, written before any run:

1. `base` is the candidate's bytes (nine in ten).
2. `r1` and `r3` give the same exact counts as `base` on all thirteen
   panels (six in ten): on TRAIN turns three question pointers already
   read the target, so a reply anchor tried after them is not kept.
3. `rf1`: blind s more than 100 of 512 (from 19) and third s more than
   150 of 512 (from 41) (five in ten). Row 129's count over the ids
   gives 199 and 332 as what that one pointer could read.
4. `rf1` loses no more than 10 exact on each of m2-reply512, blind same
   and third same (five in ten; `besidefirst` lost 22, 50 and 36).
5. Every arm stays at 0 of 512 on the swapped panels against the
   unchanged reference (eight in ten), and `rf1` gives the stated value
   on 480 or more of 512 on each stated-value swapped panel (six in
   ten; the candidate gives 512).

Not covered: a GPU read or GPU train of these arms (the flat tables
refuse them; the CUDA kernels hold no reply anchor); q and qs are read
but nothing is expected of them; sealed panels are not read; one seed;
no bar and no milestone claim. Development panels read many times; no
count here is a milestone number.

## Pointers anchored on the reply so far: result (2026-11-25)

Source, plan and expectations: `ea0999cd6ffedf8e37c8e132e5ecd9d7dee82ec9`.
wick host, `runs/c447/reply1`, binary `conjunction-probe-v99`
(`d27415d4f0e3`), trunk key `05df76adf882`. No GPU train, no GPU read,
no bar. The 95 conjunction tests pass on wick.

Negatives first.

- Three of five expectations failed. (2) failed: `r1` and `r3` are not
  the candidate's counts; they lose 4 on m2-reply512 and gain on s.
  (3) failed on both halves: `rf1` gives 28 of 512 on blind s, not more
  than 100, and 150 of 512 on third s, not more than 150.
- Every arm with a reply anchor loses the same four rows of m2-reply512
  (rows 403, 407, 409, 413; 508 of 512). I did not read why.
- Blind s moves from 19 to 28 at most. Row 129 counted 199 rows where
  the reply's third id at 1 ahead names the wanted id; the trained
  reader reads 28. Not explained: whether TRAIN writes the pointer on
  those rows' classes, or the ranking does not use it, was not read.
- `rf3` gives 51 on third s where `rf1` gives 150. Three reply anchors
  tried first do worse than one. Not explained, not read.
- q and qs do not move on any arm (76, 11, 16, 1).
- Host only. The flat tables refuse these readers, so no GPU read of
  them exists. One seed. Reader files grow from 37.4 MB to 42.5 MB
  (`r1`) and 46.2 MB (`rf1`).
- Development panels read many times; no count here is a milestone
  number. Same-lab work.

Check passed: `base.uorrdr` is the candidate's bytes (`d00b5e4a1965`).

Exact replies of 512:

| panel | base | r1 | r3 | rf1 | rf3 |
|---|---|---|---|---|---|
| m2-reply512 | 512 | 508 | 508 | 508 | 508 |
| blind same | 512 | 512 | 512 | 512 | 512 |
| third same | 512 | 512 | 512 | 512 | 512 |
| blind s | 19 | 24 | 24 | 28 | 28 |
| third s | 41 | 77 | 77 | 150 | 51 |
| blind q | 76 | 76 | 76 | 76 | 76 |
| blind qs | 11 | 11 | 11 | 11 | 11 |
| third q | 16 | 16 | 16 | 16 | 16 |
| third qs | 1 | 1 | 1 | 1 | 1 |
| blind swapped, third swapped (controls) | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| blind untold, third untold (controls) | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| stated-value swapped, blind and third | 512, 512 | 512, 512 | 512, 512 | 512, 512 | 512, 512 |

Reader bytes: `r1` `234fe1bd1aeb`, `r3` `1a6b7996270b`, `rf1`
`820a4e1d8e2f`, `rf3` `84e6958a4c42`.

Added read, not in the plan (jq over the replies and the panels'
references): rows of 512 whose fourth id is the wanted id. Blind s: 22,
28, 28, 28, 28. Third s: 69, 112, 112, 178, 79.

Expectations: (1) held. (2) failed. (3) failed. (4) held: `rf1` loses 4,
0 and 0. (5) held: 0 on both swapped panels for every arm, and 512 of
512 on both stated-value swapped panels.

What this says and does not: a pointer anchored on the reply's last id,
tried first in TRAIN, reads the value on 150 of 512 third s rows (from
41) at a cost of 4 rows on m2-reply512 and none on the same panels. It
does little on blind s. It is not a milestone number and nothing here
changes the draft card's ask.

## Why the reply-anchored arm reads so few blind s rows: plan and expectations (2026-11-25, before any read)

After the owner's "Trace blind s". Row 130: `rf1` gives the wanted
fourth id on 28 of 512 blind s rows and 178 of 512 third s rows; row
129 counted 199 and 332 rows where the reply's third id at 1 ahead
names it.

Plan, wick host, no source change, no build, no train, no GPU read, no
bar. `slot-trace` with `conjunction-probe-v99` of `rf1.uorrdr`
(`820a4e1d8e2f`) on the blind s and third s panels (limit 48), then a
jq tally over the replies that depart at the fourth id (place 3). Each
is put in one class by the pointers the trace lists as held:

- A: the answering row holds no reply-anchored pointer (back 128 or
  more).
- B: it holds one, and none names the wanted id.
- C: it holds one that names the wanted id, and the reply departs
  anyway.

I also tally the back and ahead of the reply-anchored pointers held,
and what answered instead (`by_row`, `by_slot`).

Expectations, written before the read:

1. On blind s more than 300 of the replies departing at place 3 are
   class A: TRAIN wrote no reply-anchored pointer in the row that
   answers (six in ten).
2. Class C is fewer than 20 on each panel: where the pointer is held
   and names the id, the reader says it (six in ten).
3. The share of class A among those departures is higher on blind s
   than on third s (seven in ten).

Not covered: why TRAIN did or did not write the pointer in a row (that
needs a TRAIN trace, which does not exist); the four lost rows of
m2-reply512; `rf3`; q and qs; a second seed. I have not read how
`slot-trace` picks the row it calls answering beyond its field names,
so the classes lean on those names. Development panels read many times;
no count here is a milestone number.

## Why the reply-anchored arm reads so few blind s rows: result (2026-11-25)

Plan and expectations: `244be69d297f9e64d5f6ee475bfcbe96bc577bc5`. wick
host, `runs/c447/blinds1`, `slot-trace` with `conjunction-probe-v99` of
`rf1.uorrdr` (`820a4e1d8e2f`), jq tallies. No source change, no build,
no train, no GPU read, no bar.

Negatives first.

- One of three expectations failed: (3) class A is 348 of 484 on blind
  s (72 in 100) and 279 of 330 on third s (85 in 100); I guessed the
  share higher on blind s.
- The trace says what the trained reader holds, not why. Why TRAIN
  wrote a reply-anchored pointer only on token 435 and never on 315 was
  not read; no TRAIN trace exists. My reading below is a guess.
- Row 129's 199 for blind s was a count over both roles. I did not
  split it by role then, and I have not re-run it split now.
- My class C test in the planned jq matched strings the trace does not
  use; the trace's only values for a held pointer are "nothing" and
  "the id the reply named". Class C is 0 by those values. The planned
  file is kept as run; the split below is an added read.
- The 120 and 83 job rows of class A (a row answers that holds no
  reply-anchored pointer) were not read further. Nor were the 32 third
  s replies departing at the third id, the four lost rows of
  m2-reply512, `rf3`, q and qs, or a second seed.
- Development panels read many times; no count here is a milestone
  number. Same-lab work.

Counts. Replies departing at the fourth id: 484 of 512 (blind s), 330
of 512 (third s; 32 more depart at the third id, 150 exact).

| class at the fourth id | blind s | third s |
|---|---|---|
| A: answering row holds no reply-anchored pointer | 348 | 279 |
| B: holds one, names nothing or another id | 136 | 51 |
| C: holds one naming the wanted id, departs anyway | 0 | 0 |

Every reply-anchored pointer the reader holds, in any row, is back 128
at 1 ahead anchored on token 435 (3504 and 1164 listings; none on 315).
In class B the anchor 435 stands nowhere in the prompt on all 136 and
51 rows (17 and 8 of them also hold a narrow one that names the id the
reply said). What answered at those places: the ladder on 260 and 196,
the row's own token slot on 199 and 121, its own pointer on 25 and 13.

Added read, not in the plan: the same rows split by the reply's third
id (435 job, 315 home; replies of `rf1` from row 130).

| reply's third id | blind s | third s |
|---|---|---|
| 315: exact / A | 28 / 228 | 28 / 196 |
| 435: exact / A / B / departs at the third id | 0 / 120 / 136 / 0 | 122 / 83 / 51 / 32 |

Expectations: (1) held, 348 is more than 300. (2) held, class C is 0 on
both. (3) failed.

What this says and does not: `rf1`'s gain on third s is all on job rows
(122 exact; the 28 home rows are the candidate's). TRAIN wrote the
reply-anchored pointer for 435 only. Home rows hold none, on either
panel. On blind s the job statements do not say 435 before the value,
so the pointer it wrote names nothing there. My guess, not read: in
TRAIN the home turns raised no error that a 315-anchored pointer was
tried for, since a pointer is written only on an error. Nothing here
changes the draft card's ask.

## Why TRAIN wrote no reply-anchored pointer on 315: plan and expectations (2026-11-25, before any read)

After the owner's "Trace TRAIN on 315". Row 131: `rf1` holds a
reply-anchored pointer only on token 435 (job), never on 315 (home).

Code read first (`HeldRow::take`, `pointer_source`, no change). A row
gains pointers only when no slot of it names the target, and then only
the first three tried that read the target right. A reply-anchored
pointer at 1 ahead reads the token after the latest earlier stand of
the reply's last id. So TRAIN writes one on 315 only where the token
after the latest earlier 315 is the wanted value.

Plan, wick host, no source change, no build, no train, no GPU read, no
bar. No TRAIN trace exists and I add none: a jq count over panels in
TRAIN's wording (m2-reply512, blind same, third same) and over the two s
panels, split by the reply's third id (435 job, 315 home). Per row, at
the fourth id: does the token after the latest earlier stand of the
reply's third id equal the wanted id; if not, which token stands there
and how far that stand is from the prompt's end.

Expectations, written before the read:

1. On m2-reply512 the count is more than 9 in 10 of the job rows and
   fewer than half of the home rows (six in ten).
2. On the home rows where it fails, the latest 315 stands within the
   last 20 tokens of the prompt on more than half: the question says
   315 again after the statement (five in ten).
3. On blind s more than 150 of the 256 home rows have it right: row
   129's 199 was mostly home rows, which `rf1` could read had TRAIN
   written the pointer (five in ten).

Not covered: TRAIN's own tokens (the count is over development panels
in the same wording, not the 60000 TRAIN replies); the reader compares
stand codes and the word before the value where my count compares
tokens (row 129's rebuild agreed 450 of 450 with this simplification,
for question anchors); the place's floor is taken as the prompt's
start; wide pointers; whether the row already named the target; q and
qs; a second seed. Development panels read many times; no count here is
a milestone number.

## Why TRAIN wrote no reply-anchored pointer on 315: result (2026-11-25)

Plan and expectations: `9417c49a0c9089b25ca08a638733313b2b3b4a3b`. wick
host, `runs/c447/train315`, jq `train315.jq` (`912db1f0e08a`), then
`slot-trace` with `conjunction-probe-v99`. No source change, no build,
no train, no GPU read, no bar.

Negatives first.

- The question was wrong, and row 131 with it. TRAIN did write a
  reply-anchored pointer on 315. Row 131 said `rf1` holds none on 315
  and the draft card's note repeated it; that was read from the s
  panels only, where no held row is read at all for a home reply. It is
  corrected here and in a new note on the card; row 131 is not edited.
- Two of three expectations failed. (1): on m2-reply512 the token after
  the latest earlier stand of the reply's third id is the wanted id on
  238 of 256 home rows and 162 of 256 job rows; I guessed home under
  half and job over nine in ten. (2): on the failing home rows the
  latest 315 is never within the last 20 tokens of the prompt (0 of 18).
- The planned count did not answer the question. The answer came from
  an added read, not in the plan: `slot-trace` of `rf1` and of `base`
  on m2-reply512 and blind same, with the control place at the fourth
  id.
- Not read: why no held row is read for a home reply on the s panels
  (228 and 196 replies answered by the ladder with 0 rows read); I take
  it the reworded statement changes what the row is keyed on, and did
  not check. Why 76 home rows' reply pointer names nothing in TRAIN's
  wording. `rf3`, q and qs, a second seed.
- The count compares tokens where the reader compares stand codes; the
  floor is taken as the prompt's start.
- Development panels read many times; no count here is a milestone
  number. Same-lab work.

Planned count: rows of 256 per role where the token after the latest
earlier stand of the reply's third id is the wanted fourth id.

| panel | home (315) | job (435) |
|---|---|---|
| m2-reply512 | 238 | 162 |
| blind same | 256 | 162 |
| third same | 238 | 162 |
| blind s | 199 | 0 |
| third s | 185 | 147 |

Where it fails: home, a second home statement stands later (18 rows on
m2-reply512 and third same, 19 on third s) or 315 stands nowhere (57 on
blind s, 52 on third s). Job, on every panel 84 rows have a later 435
within 13 tokens of the prompt's end followed by token 627, and 10 have
no 435 (m2-reply512 and the same panels); on blind s 135 have no 435.
Row 129's 199 on blind s is all home rows.

Added read, not in the plan: what answers the fourth id in TRAIN's
wording, `rf1` on m2-reply512 (blind same in brackets where it differs).

| | home (315) | job (435) |
|---|---|---|
| answering row holds a reply-anchored pointer | 256 (254) of 256 | 250 of 256 |
| a pointer answers | 180 | 98 (100) |
| next answers | 76 | 0 |
| copy answers | 0 | 158 (156) |

On the 180 home rows the reply-anchored pointer is first in rank and
names the wanted id; on the 76 it names nothing and next answers. The
candidate (`base`) answers the home value by next on 256 of 256 and
holds no reply-anchored pointer.

On the s panels, `rf1`, replies departing at the fourth id: home 228
(blind s) and 196 (third s), every one answered by the ladder with 0
held rows read; job 256 and 134, a held row read on every one.

The four lost rows of m2-reply512 (row 130), also from the added read:
all four are home rows that are right at the fourth id and depart at
the tenth or eleventh id (places 9 and 10), where a shared row's
reply-anchored pointer, first in rank, names another id (3797 for 770
and 770 for 3797).

Expectations: (1) failed. (2) failed. (3) held: 199 of 256 home rows on
blind s.

What this says and does not: on home rows the pointer is written and
used in TRAIN's wording. On s it cannot act, because the reader reads no
held row at that place for a home reply. The gap on s home rows is in
reaching the row, not in the pointer. Nothing here changes the draft
card's ask.

## Why no held row is read for a home reply on s: source, plan and expectations (2026-11-25, before any run on wick)

After the owner's "Trace home rows". Row 132: on the s panels `rf1`
reads 0 held rows at the fourth id of a home reply (228 and 196
replies) and the ladder answers.

Code read first (`Asked::answer`, `History::tails`). A held row is
addressed by four parts: a form the prompt is read under, the reply so
far, a tail (at start, after a copy, or the token a copy would read
next) and whether the reply's first read came up empty. A place with no
row misses at least one of them.

Source, trace only, no reader, TRAIN or read path change: `slot-trace`
gains `rows_elsewhere` at the first wrong place: how many forms the
prompt is read under, the place's tail kind, and the held rows that
share the reply so far, then also the tail, then also a form the prompt
is read under. No unit test is added; `slot-trace` has none. On the
laptop the 95 conjunction tests pass and rustfmt is clean on the file.

Plan, wick host, no train, no GPU read, no bar. Build v100, the
conjunction tests, then `slot-trace` of `rf1.uorrdr` (`820a4e1d8e2f`)
on blind s and third s, and a jq tally by the reply's third id over the
replies departing at the fourth id.

Check first: v100's trace must give the same outcome, place and named
id on every row as v99's trace of row 131.

Expectations, written before the run:

1. On every home reply departing at the fourth id, held rows keyed by
   the reply so far exist under some form (eight in ten).
2. On more than half of them the tail is what misses: rows share the
   reply so far and none shares the tail too (five in ten). In TRAIN's
   wording the value is read by next after a copied 315; on s the reply
   reaches its third id another way, so the tail differs.
3. On fewer than a quarter the form is what misses: rows share the
   reply so far and the tail, none under a form the prompt is read
   under (five in ten).

Not covered: which form or which tail the rows are held under (counts
only); the empty-read part of the address is not split out; why the
reply reaches its third id differently; job rows beyond the same
tally; `rf3`, q and qs, a second seed. Development panels read many
times; no count here is a milestone number.

## Why no held row is read for a home reply on s: result (2026-11-25)

Source, plan and expectations: `87453889828da874563944f770abe6d2f1a8d8e5`.
wick host, `runs/c447/homerows1`, `conjunction-probe-v100`
(`00aaeb2cff41`), `slot-trace` of `rf1.uorrdr` (`820a4e1d8e2f`). No
train, no GPU read, no bar. The 95 conjunction tests pass on wick.

Negatives first.

- All three expectations failed. (1): held rows keyed by the reply so
  far exist on 70 of 228 home replies on blind s and 56 of 196 on third
  s, not on every one. (2): the tail is what misses on 0, not on more
  than half. (3): the form is what misses on 70 of 228 and 56 of 196,
  about three in ten, not fewer than a quarter.
- My tally stops at the first part that misses, so the tail is not
  measured where the reply so far already misses (158 and 140 replies).
- Why the reply so far has another address on s was not measured. From
  the code (`History::address`, read after the run): the address also
  marks which of the reply's ids were copied from the prompt. The same
  three ids reached with another copy pattern give another address.
  The trace does not report which ids were copied; this is my reading,
  not a count.
- Counts only: which forms the 18 rows are held under was not read.
  Every one of these replies was read on the empty-read pass; that part
  of the address is not split out.
- No unit test covers `rows_elsewhere`. `rf3`, q and qs, a second seed
  are not covered.
- Development panels read many times; no count here is a milestone
  number. Same-lab work.

Check passed: v100's trace gives the same outcome, place and named id
as v99's on 512 of 512 rows of each panel.

Replies of `rf1` departing at the fourth id, by the reply's third id,
and the first part of a held row's address that misses:

| | blind s home (315) | third s home | blind s job (435) | third s job |
|---|---|---|---|---|
| replies | 228 | 196 | 256 | 134 |
| no row keyed by the reply so far | 158 | 140 | 0 | 0 |
| rows share the reply so far and tail (18 each), none under a form read | 70 | 56 | 0 | 0 |
| the tail misses | 0 | 0 | 0 | 0 |
| a row is read | 0 | 0 | 256 | 134 |

Each prompt is read under 6 forms. The home replies' tail is "at
start" on every one. On job rows 12 or 24 rows are read.

Expectations: (1) failed. (2) failed. (3) failed.

What this says and does not: on s a home reply's first three ids are
the reference's, but on about seven in ten the reader holds no row at
all for the reply so far as it is addressed there, and on the rest it
holds 18 under forms the reworded prompt is not read under. The home
gap on s is therefore upstream of the reply-anchored pointer: in how
the reply so far is addressed, and for three in ten in the form.
Nothing here changes the draft card's ask.

## Which reply ids were copied, same wording against s: source, plan and expectations (2026-11-25, before any run on wick)

After the owner's "Trace copied ids". Row 133: on s a home reply's
fourth id finds no held row keyed by the reply so far on 158 of 228
(blind s) and 140 of 196 (third s). My reading from the code, not
measured: the reply so far is addressed also by which of its ids were
copied from the prompt.

Source, trace only, no reader, TRAIN or read path change: `slot-trace`
gains `copied` (per reply id before the first wrong place, 1 where the
reader read it from a place in the prompt, 0 where a slot or the ladder
named it) and `control_copied` (the same before the control place). No
unit test is added. On the laptop the 95 conjunction tests pass and
rustfmt is clean on the file.

Plan, wick host, no train, no GPU read, no bar. Build v101, the
conjunction tests, then `slot-trace` of `rf1.uorrdr` (`820a4e1d8e2f`),
control place 3, on blind same, m2-reply512, blind s and third s. A jq
tally of the pattern over the first three ids, by the reply's third id
and, on s, by row 133's class (no row for the reply so far; rows under
another form).

Check first: v101's trace must give the same outcome, place and named
id as v100's on every row of the two s panels.

Expectations, written before the run:

1. In TRAIN's wording (blind same) one pattern covers more than 240 of
   the 256 home replies, and it has the third id copied (seven in ten):
   the candidate reads the value by next, which needs it.
2. On blind s, more than 140 of the 158 home replies with no row for
   the reply so far show another pattern than that one (seven in ten).
3. On blind s, more than 60 of the 70 home replies whose rows stand
   under another form show the same pattern as TRAIN's wording (six in
   ten).

Not covered: where each id was copied from; why a reworded statement
changes the pattern; whether a reader addressed without the copy mark
would read these rows (no such reader is built); `rf3`, q and qs, a
second seed. Development panels read many times; no count here is a
milestone number.

## Which reply ids were copied, same wording against s: result (2026-11-25)

Source, plan and expectations: `bd0b1936c69ab3061371da4e259e2e954f883c3e`.
wick host, `runs/c447/copied1`, `conjunction-probe-v101`
(`268ca1f4cfdf`), `slot-trace` of `rf1.uorrdr` (`820a4e1d8e2f`), control
place 3. No train, no GPU read, no bar. The 95 conjunction tests pass
on wick.

Negatives first.

- One of three expectations failed. (3): of the 70 blind s home replies
  whose rows stand under another form, none shows the pattern of TRAIN's
  wording; all 70 have no id copied. So for them the form is not the
  only part that differs from the rows TRAIN wrote, and row 133's "the
  form misses" names the first miss my tally reached, not the cause.
- This shows the pattern differs wherever a row is missed. It does not
  show that a reader addressed without the copy mark would read the
  value: no such reader is built, and the tail and the pointer's anchor
  also depend on what was copied.
- Not read: where each id was copied from, and why a reworded home
  statement leaves the third id uncopied.
- The tally groups by the reference's third id; row 133 grouped by the
  reply's. On third s 32 replies depart before the fourth id and fall
  under home here. The class I named "right at the fourth id" also
  holds replies that depart later.
- No unit test covers the new fields. `rf3`, q and qs, a second seed
  are not covered.
- Development panels read many times; no count here is a milestone
  number. Same-lab work.

Check passed: v101's trace gives the same outcome, place and named id
as v100's on 512 of 512 rows of each s panel.

Pattern over the reply's first three ids (1 copied from the prompt, 0
named), replies of 256 per role:

| panel | home 011 | home 001 | home 010 | home 000 | job 011 | job 010 |
|---|---|---|---|---|---|---|
| m2-reply512 | 252 | 4 | 0 | 0 | 166 | 90 |
| blind same | 252 | 4 | 0 | 0 | 168 | 88 |
| blind s | 18 | 10 | 158 | 70 | 84 | 172 |
| third s | 18 | 10 | 140 | 56 | 89 | 167 |

(On third s 32 more home replies depart before the fourth id.)

Home on s by row 133's class: no row for the reply so far, 158 and 140,
every one 010; rows under another form, 70 and 56, every one 000; right
at the fourth id, 28 and 28, 011 on 18 and 001 on 10. In TRAIN's wording
no home reply is 010 or 000. Job replies are 010 or 011 in both
wordings, and a row is read on every one.

Expectations: (1) held, 252 of 256 with the third id copied. (2) held,
158 of 158. (3) failed, 0 of 70.

What this says and does not: in TRAIN's wording the reader copies a
home reply's third id from the prompt on every row; on s it names that
id without copying it on 228 of 256 (blind s) and 196 (third s), and
those are exactly the replies that find no held row. The 28 that copy
it are the 28 exact. The home gap on s follows the copy of the third
id. Nothing here changes the draft card's ask.

## Why the reworded home statement leaves the third id uncopied: plan and expectations (2026-11-25, before any read)

After the owner's "Trace third id". Row 134: in TRAIN's wording the
reader copies a home reply's third id (315) from the prompt on 256 of
256; on s it names it uncopied on 228 (blind s) and 196 (third s).

Plan, wick host, no source change, no build, no train, no GPU read, no
bar. Two reads of `rf1.uorrdr` (`820a4e1d8e2f`) with
`conjunction-probe-v101` on blind same, blind s and third s:

- `slot-trace` with the control place at the third id (place 2) and at
  the second id (place 1): which kind of slot names each id (token,
  pointer, next, copy, ladder), tallied by role and by row 134's
  pattern.
- A jq count over the prompts: on home rows, does the reply's second
  id stand in the prompt with 315 right after it (the place a next
  after a copied second id would read).

Expectations, written before the read:

1. On blind same next names the home reply's third id on more than 240
   of 256 (six in ten).
2. On blind s a token slot names it on more than 200 of the 228
   uncopied replies (six in ten).
3. The second id with 315 right after it stands in the prompt on 256
   of 256 home rows of blind same and on fewer than 40 of 256 on blind
   s (seven in ten): the rewording moves 315 away from the token the
   reply copies before it.

Not covered: what the tokens are as text; a reader or arm that reads
315 another way (none is built); `rf3`, q and qs, a second seed. The
trace names the slot that answered, not every slot that could have.
Development panels read many times; no count here is a milestone
number.

## Why the reworded home statement leaves the third id uncopied: result (2026-11-25)

Plan and expectations: `5ce4d68edf868e8b0f0a8bdc151cbcced89ad6c3`. wick
host, `runs/c447/thirdid1`, `conjunction-probe-v101`, `slot-trace` of
`rf1.uorrdr` (`820a4e1d8e2f`) with the control place at the third and
at the second id, and a jq count over the prompts. No source change, no
build, no train, no GPU read, no bar.

Negatives first.

- One of three expectations failed. (1): on blind same next names the
  home reply's third id on 76 of 256, not more than 240; a pointer
  names it on 180.
- The trace names the slot that answered, not every slot that could
  have. Which pointer (its back and ahead) names the third id was not
  tallied.
- On 76 home rows of blind same the second id is named by a token slot
  and still counted copied in row 134's pattern. I take it the `agree`
  read gives a token-named id the place another row read it from; I did
  not check that.
- What the tokens are as text was not read. No reader or arm that reads
  315 another way is built. `rf3`, q and qs, a second seed are not
  covered.
- Development panels read many times; no count here is a milestone
  number. Same-lab work.

The home reply's first three ids are 617, 2097, 315 on every row; the
job reply's are 2997, 1541, 435. The first id stands in no prompt.

Prompts where the reply's second id stands with the third right after
it, of 256 per role:

| panel | home (2097 then 315) | job (1541 then 435) |
|---|---|---|
| blind same | 256 | 240 |
| blind s | 28 | 0 |
| third s | 28 | 29 |

On blind s, 2097 stands in 186 home prompts and 315 in 199.

Which slot names the home reply's third id (place 2):

| panel | pointer | next | token | not reached |
|---|---|---|---|---|
| blind same | 180 | 76 | 0 | 0 |
| blind s | 28 | 0 | 228 | 0 |
| third s | 28 | 0 | 196 | 32 |

By row 134's pattern on blind s: the 228 token-named are the 158 of
010 and the 70 of 000; the 28 pointer-named are the 18 of 011 and the
10 of 001. The second id (place 1) is named by a pointer on 176 and a
token slot on 80, on all three panels; on s the 70 and 56 of pattern
000 are token-named there.

Job, third id: a token slot on 172 and a pointer on 84 on every panel.

Expectations: (1) failed. (2) held, 228 of 228. (3) held, 256 and 28.

What this says and does not: in TRAIN's wording the home statement
says 2097 then 315, and the reader reads 315 from there. The reworded
statement keeps that pair in 28 of 256 prompts, and those 28 are the
replies that copy 315 and are exact. Elsewhere a token slot names 315,
the id is right, and the reply so far then has an address TRAIN never
wrote. The job reply's third id is named by a token slot on 172 rows
in TRAIN's wording too, so job rows for that address exist. Nothing
here changes the draft card's ask.

## An arm whose row address ignores whether a fixed reply id was copied: source, plan and expectations (2026-11-25, before any run on wick)

After the owner's "Build address arm". Rows 133 to 135: on the s
panels a home reply reads no held row at the fourth id because the
reworded statement no longer holds the reply's second and third id
side by side, so the third id (315) is named by a token slot and not
read from the prompt, and the reply so far then has an address TRAIN
never wrote (TRAIN's has the id as part of a copied run).

Source (this commit), `crates/uor-r4-discrete`:

- A read choice `named` (`Reads::named`, saved as bit 64, probe choice
  `named`; off by default, so every saved reader reads as before). A
  reply id read from a place stands in the reply so far as its own
  token, not as a copied run, where a row the place reads under its own
  tail holds a token slot for that id that was right at least as often
  as any read of that row that names it (`HeldRow::token_leads`,
  `Asked::named_here`). The place it was read from is still carried to
  the next read. The rule is a comparison of two counts the row already
  holds: a fresh row takes the token and its reads together, so an id
  the reply says every time keeps pace with the read; a value's token
  slots split their counts and fall behind it, so a value still stands
  as a copied run and its rows stay free of the name.
- Applied at the five places the reply so far is extended (TRAIN's
  write, the greedy reply, the two traced replies, the free trainer).
- No change to what a row takes or how slots rank. Flat tables refuse
  the choice as they refuse every read choice but `precise,across`.
- One unit test (`a_named_id_is_addressed_as_its_token`). Laptop: 96
  conjunction tests pass; rustfmt clean on the changed files.

Plan, wick host, `runs/c447/named1`, binary `conjunction-probe-v102`
built from this commit's source (changed files kept aside first as
`.before-named1`), no GPU train, no GPU read, no bar. Three readers
trained as row 130's arms were (`reader-save … 4096 192 48 0 1 8 - 1 -
pair open CHOICES frame+frame/hwarq:KEY`):

- `base`: `precise,across` (must be the bytes `d00b5e4a1965`).
- `n`: `precise,across,named`.
- `nrf1`: `precise,across,named,replyfirst1`.

Each read with `reader-replies` on the thirteen development panels and
the two stated-value swapped panels, exact of 512, and split by role
(home where the reference's third id is 315) with jq where the split
sums to the reader's own count.

Expectations, written before the run:

1. `base` is byte-identical to `d00b5e4a1965` (nine in ten).
2. `n` reads at least 500 of 512 on m2-reply512 and on blind same and
   third same (six in ten).
3. `n` reads more than 60 of 512 on blind s, where base reads 19 (five
   in ten); the gain is on home rows.
4. `nrf1` reads more than 150 on third s, where `rf1` reads 150 (five
   in ten).
5. Swapped and untold stay at 0 exact on both arms, and the stated
   swapped panels at 512 on `n` (six in ten).
6. q and qs move by fewer than 6 on either set (six in ten).

Not covered and known limits: the rule is read while TRAIN is still
writing, so a row's first reply is addressed by counts of one and a
value's first sight is addressed as its token (its later rows are
written under an address nothing reads); in the free trainer this can
make the rows depend on the order of the replies, which no test
checks with the choice on; the saved bit has no round-trip test; a
held address matching does not mean the fourth id's read finds the
value in the reworded statement; no GPU train or read (flat tables
refuse the choice), so no count here can be a headline; `rf3`, a
second seed and the sealed panels are not covered. Development panels
read many times; no count here is a milestone number.

## An arm whose row address ignores whether a fixed reply id was copied: result (2026-11-25)

Source, plan and expectations:
`1e5e18ff0494f018dfbd5ebd29fa5b5dc854d6fa`. wick host,
`runs/c447/named1`, `conjunction-probe-v102` (`7145f0358394`) built
from that source (the six changed files equal the commit's byte for
byte; the old ones are kept as `runs/c447/aside/*.before-named1`); 96
conjunction tests pass on wick. Three readers trained on the host and
read with `reader-replies`. No GPU train, no GPU read, no bar.

Negatives first.

- Three of six guesses failed (2, 3 and 5 below).
- The choice costs replies in TRAIN's own wording: blind same falls
  from 512 to 470 and third same from 512 to 502 on both arms, and the
  stated-value swapped panels fall by the same counts. Which rows are
  lost and why was not traced. m2-reply512 stays at 512.
- Without reply-anchored pointers the choice does little: `n` reads 27
  on blind s (base 19) and 55 on third s (base 41).
- Job rows on blind s stay at 0 on every arm.
- That a home reply now reads a held row at the fourth id is inferred
  from the counts; no slot-trace of `nrf1` was run.
- Host only: flat tables refuse the choice, so nothing was trained or
  read on the GPU and no count here can be a headline. The rule is
  read while TRAIN is still writing (first replies are addressed by
  counts of one); the free trainer's order independence is untested
  with the choice on; the saved bit has no round-trip test. `rf3`, a
  second seed and the sealed panels are not covered. Development
  panels read many times; no count here is a milestone number.
  Same-lab work.

Readers: `base` `d00b5e4a1965` (the bytes of `hwarq` and of row 130's
`base`), `n` `c634d16dff4e` (`precise,across,named`), `nrf1`
`a0b7aa10889d` (`precise,across,named,replyfirst1`). Row 130's `rf1`
(`820a4e1d8e2f`) is given beside them.

Exact of 512 (home / job of 256 each where it is not all or none):

| panel | base | n | rf1 (row 130) | nrf1 |
|---|---|---|---|---|
| m2-reply512 | 512 | 512 | 508 | 512 |
| blind same | 512 | 470 (238 / 232) | 512 | 470 (238 / 232) |
| blind s | 19 (19 / 0) | 27 (27 / 0) | 28 | 160 (160 / 0) |
| blind q | 76 | 76 | 76 | 76 |
| blind qs | 11 | 11 | 11 | 11 |
| blind swapped, untold | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| blind stated swapped | 512 | 470 (238 / 232) | 512 | 470 (238 / 232) |
| third same | 512 | 502 (252 / 250) | 512 | 502 (252 / 250) |
| third s | 41 (18 / 23) | 55 (27 / 28) | 150 | 320 (161 / 159) |
| third q | 16 | 16 | 16 | 16 |
| third qs | 1 | 1 | 1 | 1 |
| third swapped, untold | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| third stated swapped | 512 | 502 (252 / 250) | 512 | 502 (252 / 250) |

Expectations:

1. Held: `base` is `d00b5e4a1965`.
2. Failed: `n` reads 512 on m2-reply512 and 502 on third same, but 470
   on blind same, not at least 500.
3. Failed: `n` reads 27 on blind s, not more than 60. The gain (8) is
   on home rows.
4. Held: `nrf1` reads 320 on third s against `rf1`'s 150.
5. Failed: swapped and untold stay at 0 on both arms, but the stated
   swapped panels read 470 and 502 on `n`, not 512.
6. Held: q and qs do not move on either set.

What the counts say: the address choice and the reply-anchored
pointer each do little alone on blind s (27 and 28 of 512) and
together read 160, all home rows; on third s together 320 against 55
and 150, home 161 and job 159. So with the address made the same in
both wordings, a reply-anchored pointer finds the value on about 160
home rows of each s panel. Not shown: why the other 96 home rows miss,
why blind s job rows stay at 0, and what the lost same-wording rows
have in common.

## Why the address arm loses replies in TRAIN's wording: plan and expectations (2026-11-25, before any read)

After the owner's "Trace lost replies". Row 136: with the read choice
`named` blind same falls from 512 to 470 and third same from 512 to
502 on `n` and on `nrf1`; the stated-value swapped panels fall by the
same counts; m2-reply512 stays at 512.

Plan, wick host, `runs/c447/lost1`, no source change, no build, no
train, no GPU read, no bar. `slot-trace` with `conjunction-probe-v102`
of `nrf1` (`a0b7aa10889d`) and, beside it, of row 130's `rf1`
(`820a4e1d8e2f`), on blind same and third same, control place 3. For
the replies `nrf1` loses: the role, the place the reply departs, the
id wanted and the id named there, the kind of slot that named it, the
rows read, which part of a held row's address is missed, and the
pattern of copied ids up to that place; and a jq comparison of which
rows are lost by `n`, by `nrf1` and on the stated swapped panels.

Expectations, written before the read:

1. More than half of the 42 replies lost on blind same depart after
   the fourth id (place 4 or later), not at it (six in ten).
2. At the departing place no held row is read on more than half of
   the 42 (six in ten).
3. `n` and `nrf1` lose the same 42 rows of blind same, and the blind
   stated swapped panel loses rows with the same 42 indexes (seven in
   ten).

Not covered: a fix; why the rule addressed an id one way in TRAIN and
another at the read is read from the trace of the read only (TRAIN's
writes are not traced); the tokens as text; `rf3`, a second seed. The
trace names the slot that answered, not every slot that could have.
Development panels read many times; no count here is a milestone
number.

## Why the address arm loses replies in TRAIN's wording: result (2026-11-25)

Plan and expectations: `3fa2f43c9ec9b3360e02eac6587df02d4e589395`. wick
host, `runs/c447/lost1`, `conjunction-probe-v102` (`7145f0358394`),
`slot-trace` of `nrf1` (`a0b7aa10889d`) and `rf1` (`820a4e1d8e2f`) on
blind same and third same, control place 3, and a jq comparison of the
replies. No source change, no build, no train, no GPU read, no bar.

Negatives first.

- Two of three guesses failed (2, and the second half of 3).
- Why the shared row's next slot now outranks the stop is not
  measured. My reading of the code, not checked: with the choice on,
  TRAIN addresses some copied ids as tokens, so those places are no
  longer "after a copied token" and their stops are written to other
  rows; the shared after-copy row then holds fewer stops against its
  next slot. TRAIN's writes are not traced and the row's slot counts
  were not dumped.
- The stated-value swapped panels lose the same number of replies but
  not the same rows (4 of 42 shared on blind, 0 of 10 on third); those
  were not traced.
- The trace names the slot that answered, not every slot that could
  have. The tokens as text were not read. No fix is built. `rf3`, a
  second seed not covered. Development panels read many times; no
  count here is a milestone number. Same-lab work.

Every lost reply, 42 on blind same (home 18, job 24) and 10 on third
same (home 4, job 6), has every id right up to the last and departs at
the reference's last id: the end id (1) is wanted and id 201 is named,
by a next slot of the row every copied token shares, tail "a token".
A held row is read on every one (6 rows on 50, 12 on 2); no part of
the address is missed. The ids up to that place are one copied run
from the second or third id on. `rf1` reads all 52 exactly. The
wanted end id stands in the prompt and a pointer names it on all 52.

Reference lengths of the lost replies run from 8 to 19 ids (blind
same) and 8 to 10 (third same).

`n` and `nrf1` lose the same rows on each panel (42 of 42, 10 of 10),
and the trace's lost rows are those rows.

Expectations:

1. Held: all 42 depart after the fourth id (at the last id).
2. Failed: a held row is read at the departing place on all 42.
3. Half: `n` and `nrf1` lose the same 42 rows (held); the stated
   swapped panel loses 42 rows but shares only 4 indexes (failed).

So the cost is not a wrong value or a missed row: the reply is read
whole and then reads one id on instead of stopping.

## The address arm that still stops: source, plan and expectations (2026-11-25, before any run on wick)

After the owner's "Build stop fix". Row 137: every reply the address
arm loses in TRAIN's wording has every id right and then reads one id
on instead of stopping.

A change from the fix as I worded it to the owner ("keep the stop row
keyed by the copy"): read against the code, that would undo row 136's
gain. On the s panels the reply's third id is not read from the
prompt, so a row keyed by whether the id before was copied would again
differ from the row TRAIN wrote. What is built instead aims at the
same defect, my unmeasured reading of it: the rule called a value's
token "named" where the row it was read in had met it once (a count of
one against a read of one), so some TRAIN replies had value ids
addressed as tokens and their stops were written where no read of an
unseen value looks.

Source (this commit), `crates/uor-r4-discrete/src/conjunction.rs`,
the read choice `named` only (off by default; every reader saved
without it reads as before):

- A token that carries a copied run on (read from the place after the
  last, while the reply so far ends in a copied run) is part of the
  run whatever the rule says (`History::push`). So inside a value of
  several ids, and at the place it stops, the reply so far is the one
  TRAIN writes without the choice.
- The rule counts over every row the place reads, not any one of them
  (`Asked::named_here`, `HeldRow::said`): the token's slot counts
  summed against the reads' counts summed. A row met once no longer
  speaks against the rows that have met many values.
- The unit test is extended. Laptop: 96 conjunction tests pass;
  rustfmt clean.

The readers `n` and `nrf1` of row 136 were trained under the earlier
rule; a later binary reads them under this one. They are not read
again here.

Plan, wick host, `runs/c447/stop1`, binary `conjunction-probe-v103`
built from this commit's source (`conjunction.rs` kept aside first as
`.before-stop1`), no GPU train, no GPU read, no bar. Readers `base`
(`precise,across`), `n2` (`precise,across,named`) and `n2rf1`
(`precise,across,named,replyfirst1`), trained and read as row 136's
were, on the thirteen development panels and the two stated-value
swapped panels, split by role.

Expectations, written before the run:

1. `base` is byte-identical to `d00b5e4a1965` (nine in ten).
2. `n2rf1` reads at least 505 of 512 on blind same and at least 508
   on third same, where `nrf1` read 470 and 502 (five in ten).
3. `n2rf1` keeps the gain: at least 150 on blind s and at least 300
   on third s (six in ten).
4. `n2rf1` reads 512 on both stated swapped panels (five in ten).
5. m2-reply512 512, swapped and untold 0, q and qs unmoved on `n2rf1`
   (seven in ten).

Not covered and known limits: my reading of the defect is still not
measured (no dump of the shared row's counts, TRAIN's writes not
traced), so a pass shows the fix works, not that the reading is
right; the pooled rule has no unit test of its own (the test covers
the run rule and one row's counts); the rule is still read while
TRAIN is writing; the free trainer's order independence and the saved
bit are untested with the choice on; host only, flat tables refuse
the choice, so no count can be a headline; `rf3`, a second seed and
the sealed panels are not covered. Development panels read many
times; no count here is a milestone number.

## The address arm that still stops: result (2026-11-25)

Source, plan and expectations:
`74508e86674c2c50f4ef2bf29d08f5431d4edf52`. wick host,
`runs/c447/stop1`, `conjunction-probe-v103` (`8d9f901a8ecb`) built
from that source (`conjunction.rs` equals the commit's, `104a45abb0be`;
the old one is kept as `runs/c447/aside/conjunction.rs.before-stop1`);
96 conjunction tests pass on wick. No GPU train, no GPU read, no bar.

Negatives first.

- Host only: flat tables refuse the choice, so nothing was trained or
  read on the GPU and no count here can be a headline.
- Two changes went in together (the run rule and the pooled count);
  which of them restores the stop was not separated, and my reading of
  the defect is still not measured.
- Blind s job rows stay at 0 of 256 on every arm; q and qs do not
  move (76, 11, 16, 1); 57 home rows of blind s and 70 home and 60 job
  rows of third s still miss, untraced.
- No slot-trace of `n2rf1` was run. The pooled rule has no unit test
  of its own. The rule is still read while TRAIN is writing; the free
  trainer's order independence and the saved bit are untested with the
  choice on. One seed; `rf3` and the sealed panels are not covered.
  Development panels read many times; no count here is a milestone
  number. Same-lab work.

Readers: `base` `d00b5e4a1965`, `n2` `71436bc8004c`
(`precise,across,named`), `n2rf1` `813187f374b3`
(`precise,across,named,replyfirst1`).

Exact of 512 (home / job of 256 each where it is not all or none):

| panel | base | rf1 (row 130) | nrf1 (row 136) | n2 | n2rf1 |
|---|---|---|---|---|---|
| m2-reply512 | 512 | 508 | 512 | 512 | 512 |
| blind same | 512 | 512 | 470 | 512 | 512 |
| blind s | 19 (19 / 0) | 28 | 160 (160 / 0) | 28 (28 / 0) | 199 (199 / 0) |
| blind q | 76 | 76 | 76 | 76 | 76 |
| blind qs | 11 | 11 | 11 | 11 | 11 |
| blind swapped, untold | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| blind stated swapped | 512 | 512 | 470 | 512 | 512 |
| third same | 512 | 512 | 502 | 512 | 512 |
| third s | 41 (18 / 23) | 150 | 320 (161 / 159) | 57 (28 / 29) | 382 (186 / 196) |
| third q | 16 | 16 | 16 | 16 | 16 |
| third qs | 1 | 1 | 1 | 1 | 1 |
| third swapped, untold | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| third stated swapped | 512 | 512 | 502 | 512 | 512 |

Expectations: all five held. (1) `base` is `d00b5e4a1965`. (2) `n2rf1`
reads 512 on blind same and on third same. (3) 199 on blind s and 382
on third s. (4) 512 on both stated swapped panels. (5) m2-reply512
512, swapped and untold 0, q and qs unmoved.

So with the fix the choice costs nothing on any same-wording panel
read here, and the s panels read more than under row 136's rule.

## Why blind s job rows stay at 0: plan and expectations (2026-11-25, before any read)

After the owner's "Trace blind s job". Row 138: `n2rf1` reads 199 of
256 home rows on blind s and 0 of 256 job rows; on third s it reads
196 of 256 job rows.

Plan, wick host, `runs/c447/job1`, no source change, no build, no
train, no GPU read, no bar. `slot-trace` with `conjunction-probe-v103`
of `n2rf1` (`813187f374b3`) on blind s and third s, control place 3.
For job rows (reference's third id 435): the outcome, the place the
reply departs, the id wanted and named there, the kind of slot and row
that named it, the rows read, which part of a held row's address is
missed, the pattern of copied ids, whether the wanted id stands in the
prompt and whether a pointer, the copy or next names it; blind s
beside third s, and third s's exact job rows beside its departing
ones.

Expectations, written before the read:

1. More than 200 of the 256 blind s job replies depart at the fourth
   id (place 3) (six in ten).
2. At the departing place a held row is read on more than 200 of them
   (six in ten): the miss is a wrong read, not a missing row.
3. The wanted id stands in the prompt on more than 250 and no pointer
   names it on more than 200 (five in ten).

Not covered: a fix; the tokens as text; what the blind and third job
statements say differently is read only through ids and counts; `rf3`,
a second seed. The trace names the slot that answered, not every slot
that could have. Development panels read many times; no count here is
a milestone number.

## Why blind s job rows stay at 0: result (2026-11-25)

Plan and expectations: `85347cba961f0397c61937259937242515c4711c`. wick
host, `runs/c447/job1`, `conjunction-probe-v103` (`8d9f901a8ecb`),
`slot-trace` of `n2rf1` (`813187f374b3`) on blind s and third s,
control place 3, tallied for job rows with jq. No source change, no
build, no train, no GPU read, no bar.

Negatives first.

- One of three guesses failed, by two rows (3 below).
- Two jq passes beyond the planned tally were run on the same trace
  (what the held pointers anchor on); the first of them compared a
  field of the wrong type and its "names the wanted id" line is void.
  Only its count of anchors that stand is used, and the second pass
  agrees with it (45 and 211).
- The trace lists the pointers of the rows read, not every pointer
  TRAIN could have written; which place in the reworded statement a
  working pointer would need was not read. The tokens as text were not
  read, so what the blind job statement says in place of the reply's
  words is not known here.
- No fix is built. `rf3`, a second seed not covered. Development
  panels read many times; no count here is a milestone number.
  Same-lab work.

Blind s, job rows (256): every reply departs at the fourth id, the
value. A held row is read on all 256 (12 rows on 220, 6 on 36) and no
part of the address is missed. The wrong id is named by a token slot
on 144, by the ladder on 67 and by a pointer on 45. The wanted value
stands in the prompt on all 256. The pointers the rows hold anchor on
the reply's own ids (1541 and 435, on some rows 349 too); none of
those ids stands in the prompt on 211 of 256, and there the held
pointers name nothing. On the other 45 a pointer names an id and it is
the wrong one. The reply's second and third id stand side by side in
0 of 256 prompts.

Third s, job rows: 196 exact, answered by a pointer on 167 and by the
copy read on 29; an anchor id stands in the prompt on 196 of 196. 60
depart at the fourth id; an anchor stands on 28 of them and the held
pointers name something on 22.

Expectations:

1. Held: 256 of 256 depart at the fourth id.
2. Held: a held row is read on all 256.
3. Failed by two: the wanted id stands in the prompt on 256, and no
   searched pointer names it on 198, not more than 200.

So the blind s job gap is past the address: the row is found, and its
reads look for the value beside the reply's own words, which the blind
rewording of the job statement does not contain.

## The GPU read of the named reader: source, plan and expectations (2026-11-26, before any build or read on wick)

After the owner's "Build GPU path". This step is the read half only:
the reader `n2rf1` (read choices `precise,across,named,replyfirst1`),
trained on the host in row 138, is laid out as flat tables and read by
the CUDA read kernel on wick's 4090, each step compared with the host
replay by `reader-gpu`.

Negatives first.

- Nothing is measured yet. The GPU train of this reader is not built:
  `reader_train.cu` knows neither the named choice nor a pointer
  anchored on the reply, so the reader read here is host-trained and
  no count from it can be a headline (GPU-first, owner 21 Nov).
- The kernel's naming rule has no test of its own off the GPU; the
  comparison with the host replay on wick is its test. The laptop
  cannot compile the `cuda` feature, so the edits to `reader-gpu`
  compile first on wick.
- `reader_common.cuh` is shared with the train kernel, so its cubin
  changes. A pointer with `back` below 128 is read as before and the
  GPU trainer writes no other, but the trainer is not re-run here to
  show its output unchanged.
- `reader-gpu-train` given a host reader of the named choice is not
  guarded in this step; it would train without the choice.
- One seed; `rf3`, a second seed and the sealed panels are not
  covered. Development panels read many times; no count is a
  milestone number. Same-lab work.

Source (five files):

- `conjunction/flat.rs`: `Flat::of` lays out a reader of the named
  choice (`Flat.named`) and keeps a pointer anchored on the reply as
  it is held (`back` from 128 up) where it refused both before.
- `reader_common.cuh`, `name`: a pointer whose `back` is 128 or more
  anchors on the reply's id `back - 128` places before its end, never
  on the question (host `anchor_place`); the search below the anchor
  is the same loop.
- `reader_read.cu`: `named_here` (host `Asked::named_here` over
  `HeldRow::said`), counted over every row the place reads under its
  own tail, the rows kept for an empty read too in a pass that reads
  them; the reply so far takes the id itself where the rule holds and
  the id does not carry a copied run on (host `History::push`). One
  new parameter word, the last.
- `reader_read_device.rs`: sends that word.
- `bin/conjunction-probe.rs`, `reader-gpu`: two controls the
  comparison must fail on where they apply, the named mark off and
  each reply anchor counted from the question's end, and the count of
  slots anchored on the reply.

Laptop: 97 conjunction tests pass (96 and one new: the named choice is
laid out with its mark); rustfmt clean on the three Rust files.

Plan: wick `runs/c447/gpu1`, binary `conjunction-probe-v104`, the
conjunction suite with the `cuda` feature, then `reader-gpu` with
limit 48 on the readers of `runs/c447/stop1` (`base` d00b5e4a1965,
`n2` 71436bc8004c, `n2rf1` 813187f374b3) over the thirteen development
panels and the two stated-value swapped panels. The GPU is read first
and the run waits while more than 6 GB is in use.

Expectations, written before the build:

1. `base` is equal to the host on all fifteen panels, its counts those
   of row 138 (eight in ten).
2. `n2` is equal to the host on all fifteen (six in ten).
3. `n2rf1` is equal to the host on all fifteen, GPU counts those of
   row 138: 512 on m2-reply512, blind same, third same and both stated
   swapped; blind s 199; third s 382 (five in ten).
4. On `n2rf1` each control differs from the host on at least one
   prompt of blind s (seven in ten).
5. The conjunction suite passes on wick (eight in ten).

## The GPU read of the named reader: result (2026-11-26)

Source and plan `f0ac472fc391bc74bbadfbaea1ea0cc30bb6774a`, report fix
`9ae02bef84c3f127a2a0c037b3d24cac866e4366`. wick's 4090 (4 MiB in use
before and after), `conjunction-probe-v104` bcb3481c880e, wick
`runs/c447/gpun2`. No train, no bar.

Negatives first.

- This is the read half only. `n2rf1` is still trained on the host;
  the GPU trainer knows neither the named choice nor a pointer
  anchored on the reply. By the owner's GPU-first rule no count here
  is a headline, and none is a milestone number.
- The first build on wick failed to compile (`runs/c447/gpun1`, kept):
  the report macro passed its recursion limit with four fields added.
  The laptop cannot see that error. The fields now sit under one key,
  `named_read`, set after the report is built.
- The run folder is not the one the plan named: `gpu1` was taken on
  wick, so `gpun1` (failed build) and `gpun2`.
- On the q and qs panels both new controls differ on 0 prompts, on
  every reader: there the named rule and the reply anchors decide
  nothing, so equality on those four panels does not test the new
  kernel code.
- The kernel is slower on `n2rf1` than on `base`: 21,298 against 3,142
  microseconds for the 512 prompts of m2-reply512, one timing each,
  not repeated and not profiled.
- The train kernel's cubin changed with the shared header and the
  trainer was not re-run. `reader-gpu-train` given a named host reader
  is still not guarded.
- One seed; `rf3`, a second seed and the sealed panels not covered.
  Development panels read many times. Same-lab work.

Check passed: 97 conjunction tests pass on wick with the `cuda`
feature; the five changed files on wick equal the commit's.

The GPU read equals the host replay, every step word and every reply
id, on all 45 readings (three readers, fifteen panels); 0 prompts
differ. Exact of 512, GPU and host alike:

| panel | base | n2 | n2rf1 |
|---|---|---|---|
| m2-reply512 | 512 | 512 | 512 |
| blind same | 512 | 512 | 512 |
| blind s | 19 | 28 | 199 |
| blind swapped, untold | 0, 0 | 0, 0 | 0, 0 |
| blind q, qs | 76, 11 | 76, 11 | 76, 11 |
| blind stated swapped | 512 | 512 | 512 |
| third same | 512 | 512 | 512 |
| third s | 41 | 57 | 382 |
| third swapped, untold | 0, 0 | 0, 0 | 0, 0 |
| third q, qs | 16, 1 | 16, 1 | 16, 1 |
| third stated swapped | 512 | 512 | 512 |

These are row 138's host counts. `n2rf1`'s tables hold 13,702 slots
anchored on the reply; `base` and `n2` hold none.

Controls on `n2rf1`, prompts whose words differ from the host: with
the named mark off, 512 on m2-reply512, the same, swapped and stated
panels, 442 on blind s and third s, 432 on the untold panels, 0 on q
and qs; with each reply anchor counted from the question's end, 86 on
m2-reply512, 84 on blind same, 275 on blind s, 80 on third same, 372
on third s, 256 on the untold panels, 0 on q and qs. On `n2` the named
mark off differs on 508 (same wording), 432 (s and untold), 0 (q, qs).

Speed, kernel only, without context and table load: `n2rf1` wrote
6,664 reply ids for the 512 prompts of m2-reply512 in 21,298
microseconds, about 313 thousand ids a second; the host replay of the
same prompts took 38 ms.

Expectations:

1. Held: `base` equal on all fifteen, counts those of row 138.
2. Held: `n2` equal on all fifteen.
3. Held: `n2rf1` equal on all fifteen, counts those of row 138.
4. Held: on blind s the controls differ on 442 and 275 prompts.
5. Held: the suite passes on wick.

So the best host reader is now read on the GPU with the same replies.
What stands between it and a headline count is the GPU train.

## The GPU train of the named reader: source, plan and expectations (2026-11-26)

After the owner's "Build GPU train". Written and committed before any
build, train or read on wick.

Negatives first:

- Nothing is measured. The train kernel's new code has no test off the
  GPU: the laptop cannot compile the `cuda` feature, so the kernel, its
  Rust side and the `reader-gpu-train` edits compile first on wick, and
  the comparison with the host-trained files is the kernel's test.
- Only the in-order GPU train takes the named choice and reply
  anchors. The order-free paths (`free`, `free2`, `free3`) refuse both
  on the Rust side; inside the kernel the free walk sets the reply
  reach to nothing.
- The kernel's `named_here` reads the rows after they took the target,
  as the host's `write_forms` does. If the order differs anywhere the
  bytes will differ; I have not proved the order equal by reading
  alone.
- Time unknown: the named read was about seven times slower than the
  base read (row 140); the train may slow likewise. One short train is
  timed first; no run past a few minutes starts unprofiled.
- One seed; `rf3` and the sealed panels are not covered; development
  panels have been read many times; same-lab work. The card stays a
  draft. No count here is a milestone number until a decision card
  and a fresh-context review say so.

Source:

- `reader_train.cu`: three new configuration words (named, reply reach,
  reply first). `hist_push` holds the run rule of `History::push`: a
  copied token joins the history as itself when named and not inside a
  run. `named_here` pools, over the held rows under the place's own
  tail, how often the token was said against how often it was read
  from a pointer. `pointer_to` counts a pointer of back 128 or more
  from the reply's own ids. `pointers_at` offers reply anchors after,
  or before, the question's.
- `reader_train_device.rs`: `train` takes `named`, `reply`,
  `reply_first`; refuses them off the in-order update.
- `trained.rs`: `reader_named` builds the reader with the named choice
  from GPU tables; `reader_rest` delegates to it. New test
  `tables_of_a_named_reader_make_it_when_told_of_the_choice`.
- `conjunction-probe.rs`, `reader-gpu-train`: the choice word takes
  `,named` and `,replyN` or `,replyfirstN`; the host control is trained
  with the same choices; the report gains `named_train`.

Laptop: 98 conjunction tests pass; rustfmt clean on my lines.

Plan, wick 4090, folder `runs/c447/gput1`, binary
`conjunction-probe-v105`:

1. Build with the `cuda` feature; run the conjunction suite.
2. `reader-gpu-train` against each host file of `runs/c447/stop1`, same
   tokens, mask, trunk key and sizes as the host train (4096, 192, 48,
   0, 1, 8, `frame+frame/hwarq`): `base` with `inorder`, `n2` with
   `inorder,named`, `n2rf1` with `inorder,named,replyfirst1`.
3. `reader-gpu` of the GPU-trained `n2rf1` over the thirteen
   development panels and the two stated swapped panels.

Expectations, my guesses:

1. `base` GPU-trained bytes equal the host file (9 in 10: the old path
   with three unread words).
2. `n2` equal (6 in 10).
3. `n2rf1` equal (5 in 10).
4. The second GPU train equals the first on each (9 in 10).
5. The suite passes on wick (8 in 10).
6. If 3 holds, the GPU read of the GPU-trained `n2rf1` gives row 138's
   counts: blind s 199, third s 382 (follows from equal bytes).

If 2 or 3 fails, the report's first differing row and slot are read
and the kernel is fixed in a new commit before any count is quoted.

## The GPU train of the named reader: result (2026-11-26)

Source and plan commit `8de6b6a1edc4`. wick 4090, `runs/c447/gput1`,
`conjunction-probe-v105` ced37a95f89b, train kernel 728397e908f3. No
bar.

Negatives first:

- The GPU train is slower than the host train, on every reader: the
  kernel took 81,950 ms on `base`, 86,025 ms on `n2` and 140,667 ms on
  `n2rf1`, against 6,748, 6,790 and 8,465 ms on the host; about twelve
  to seventeen times slower. The in-order train is one launch a reply
  step (about 10,400 launches) and is not profiled. It meets the
  GPU-first rule; it buys no speed.
- Only the in-order GPU train takes the named choice and reply
  anchors; the order-free paths refuse both and were not run.
- The reader trained is the 60,000-reply development reader of
  `m2fmt`, one seed. `rf3`, a second seed and the sealed panels are not
  covered. The development panels have been read many times.
- On the q and qs panels the named rule and reply anchors decide
  nothing (row 140), so those four equal readings do not test the new
  code; the train's byte equality does.
- The counts are row 138's unchanged: blind s 199 of 512 and the blind
  q, qs and job gaps stand as they were.
- Same-lab work; the card stays a draft and no count is a milestone
  number until a decision card and a fresh-context review say so.

Check passed: the build compiled first time; 98 conjunction tests pass
on wick with the `cuda` feature; the four changed files on wick equal
the commit's.

The GPU-trained reader equals the host-trained file, byte for byte,
on all three:

| reader | choice | host file | GPU file | rows and slots that differ | second GPU run | kernel ms | host ms |
|---|---|---|---|---|---|---|---|
| base | `inorder` | d00b5e4a1965 | d00b5e4a1965 | 0 | same | 81,950 | 6,748 |
| n2 | `inorder,named` | 71436bc8004c | 71436bc8004c | 0 | same | 86,025 | 6,790 |
| n2rf1 | `inorder,named,replyfirst1` | 813187f374b3 | 813187f374b3 | 0 | same | 140,667 | 8,465 |

On each, the control trained with replies written last first differs
from the file. Held rows: 494,733, 413,727 and 503,597; forms kept
23,419.

The GPU-trained `n2rf1` file read by the GPU read kernel equals the
host replay on all fifteen panels, 0 prompts differ. Exact of 512:
m2-reply512 512; blind same 512; blind s 199; third same 512; third s
382; both stated swapped 512; swapped and untold 0; blind q 76, third
q 16, blind qs 11, third qs 1. 13,702 slots anchored on the reply.

Expectations: all six held (base, n2 and n2rf1 equal; second run the
same; suite passes; the read gives row 138's counts).

So `n2rf1` is now trained on the 4090 and read on the 4090, with the
replies the host gave. The counts are development counts.

## A profile of the GPU train: source, plan and expectations (2026-11-26)

After the owner's "Profile GPU train". Written and committed before
any build or run on wick.

Negatives first:

- Nothing is measured. This is a measurement of where the time goes;
  it makes nothing faster and changes no reader.
- The new code compiles only with the `cuda` feature, so it compiles
  first on wick; the laptop's 98 tests do not cover it, and the
  counting helper `level_counts` has no test of its own.
- The per-level times come from a second run that waits for the device
  after every level, which adds its own cost; the unprofiled first run
  gives the true total and the two are reported side by side.
- Times inside a kernel (walk of the prompt, row probes, `named_here`)
  are not split; this profile stops at the launch. One timing each,
  shared GPU, one seed, the development reader.

What is already known, from row 141's reports: the in-order train
writes 115,415 jobs in 8,679 levels in its second pass (about 13 jobs
a launch, widest 161) and 1,003 to 1,720 levels in its third.

Source: `reader_train_device.rs` splits `kernel_micros` into forms,
second pass, the read for empty reads, third pass (always), and under
a new `profile` argument waits after each level and counts levels,
jobs and microseconds by level width and, for the second pass, by
eighths of its depth. `reader-gpu-train` runs its second GPU train
profiled and reports it as `second_run_waited_for_after_every_level`.

Plan, wick 4090, folder `runs/c447/gprof1`, `conjunction-probe-v106`:
`reader-gpu-train` on `base` (`inorder`) and `n2rf1`
(`inorder,named,replyfirst1`) as in row 141.

Expectations, my guesses:

1. Both still equal the host file, and the profiled run's bytes are
   the first run's (9 in 10).
2. The second pass is at least eight tenths of the kernel time on both
   (7 in 10).
3. Levels of fewer than 16 jobs hold more than half of the level time
   (6 in 10).
4. Microseconds a level grow by less than four times from the
   narrowest bucket to the widest: the cost is by launch, not by job
   (5 in 10).
5. The profiled total is within two tenths of the unprofiled one (7 in
   10).

## A profile of the GPU train: result (2026-11-26)

Source and plan commit `95d20f1fed87`. wick 4090, `runs/c447/gprof1`,
`conjunction-probe-v106` 5676c369c6e2, train kernel 728397e908f3
(unchanged from row 141). No read, no bar.

Negatives first:

- Three of my five guesses failed (2, 3 and 4 below). I expected the
  cost to be by launch; it is by job, up to about one warp.
- Why a level's time stops growing near 32 jobs is not measured. The
  shape fits a warp of 32 threads running its jobs one after another
  because they branch apart; that reading is mine and unproved. Times
  inside a kernel are not split.
- Nothing is faster. The profile says the in-order GPU train cannot
  pass the host by packing alone (see the floor below).
- One timing each on a shared GPU: `base` took 74,307 ms here and
  81,950 ms in row 141, a tenth apart; the host control took 10,327
  and 12,570 ms here against 6,748 and 8,465 ms there.
- `level_counts` has no test. One seed, the development reader. `n2`
  not profiled. Same-lab work.

Check passed: built first time; 98 conjunction tests pass on wick;
both readers still equal the host file (d00b5e4a1965, 813187f374b3)
and the profiled second run writes the same bytes.

Where the kernel time goes, first (unprofiled) run, milliseconds:

| part | base | n2rf1 |
|---|---|---|
| forms (5 launches) | 120 | 120 |
| second pass | 65,050 (8,679 levels) | 94,257 (8,679 levels) |
| read for empty reads (1 launch, all 115,415 jobs) | 4 | 16 |
| third pass | 9,133 (1,003 levels, 4,400 jobs) | 46,290 (1,720 levels, 10,612 jobs) |
| all | 74,307 | 140,683 |

Waiting after every level cost under one hundredth (74,673 and 141,077
ms profiled).

Levels of the second and third pass by job count, profiled run:

| jobs in the level | base levels | base ms a level | n2rf1 levels | n2rf1 ms a level |
|---|---|---|---|---|
| 1 | 697 | 1.3 | 1,074 | 2.6 |
| 2-3 | 3,598 | 3.1 | 3,796 | 5.4 |
| 4-7 | 3,392 | 6.3 | 2,609 | 7.5 |
| 8-15 | 313 | 6.9 | 1,027 | 26.3 |
| 16-31 | 870 | 18.4 | 1,081 | 37.5 |
| 32-63 | 376 | 26.1 | 376 | 35.8 |
| 64-127 | 79 | 28.2 | 79 | 38.1 |
| 128 and more | 357 | 30.0 | 357 | 39.0 |

Second pass by eighths of its levels (1,085 levels each): the first
eighth holds 77,861 of the 115,415 jobs and 28,655 ms (`base`) or
38,747 ms (`n2rf1`); the last eighth holds 2,862 jobs and 2,612 or
4,677 ms.

What it says:

- A level of one job takes 1.3 ms (`base`) or 2.6 ms (`n2rf1`). The
  host writes a job in about 60 to 90 microseconds.
- A level's time rises with its jobs up to 16-31, then stays near 30
  ms (`base`) or 38 ms (`n2rf1`) however wide the level.
- The floor: at the one-job price for every level, `base` would take
  about 13 seconds (9,682 levels) and `n2rf1` about 27 seconds (10,399
  levels), both above the host's train. The count of levels, which
  the in-order rule fixes, is the floor.
- One launch over all 115,415 jobs (the read for empty reads) takes 4
  to 16 ms: the device is fast where jobs do not wait on each other.
- On `n2rf1` the third pass is a third of the time: 27 ms a level
  over 1,720 levels.

Expectations:

1. Held: both equal the host file; the profiled bytes are the first
   run's.
2. Failed: the second pass is 88 hundredths on `base` and 67 on
   `n2rf1`.
3. Failed, narrowly: levels of fewer than 16 jobs hold 48 hundredths
   of the level time on `base` and 50 on `n2rf1`.
4. Failed: a level's time grows 22 times (`base`) and 15 times
   (`n2rf1`) from the narrowest bucket to the widest.
5. Held: profiled within one hundredth of unprofiled.

## A second TRAIN seed for the named reader: plan and expectations (2026-11-26)

After the owner's "Second seed". Written and committed before any
train or read on wick. No source change; `conjunction-probe-v106`.

Negatives first:

- Nothing is measured.
- The second seed is the seed of the TRAIN stream alone: `data/m2fmt-s2`
  (tokens c5ecf61ce3f4, mask 225bd338e019), made on 21 November by
  `m2-format` with seed 2 from the same grammar and inputs. The panels,
  the tokenizer and the trunk key (`seed1-trunk-key.json`) are the
  same, so this does not test a second trunk or second panels.
- The development panels have been read many times and the reader's
  choices were picked on seed 1 against them; a seed-2 count is still
  a development count and no milestone number.
- The GPU train is slow (row 142): about 4 to 7 minutes a reader with
  its two controls. Another session's job holds the 4090 as I write
  (17 GB in use); the run waits for it and disturbs nothing.
- `rf3` and the sealed panels not covered. Same-lab work.

Plan, wick 4090, folder `runs/c447/seed2`: for `base`
(`precise,across`), `n2` (`…,named`) and `n2rf1`
(`…,named,replyfirst1`), sizes as seed 1: host `reader-save` on the
seed-2 stream; `reader-gpu-train` against that file; `reader-gpu` of
the GPU-written file on the thirteen development panels and the two
stated swapped panels.

Expectations, my guesses, seed 1's count in brackets:

1. GPU-trained bytes equal the host file on all three (8 in 10).
2. The GPU read equals the host replay on all 45 readings (9 in 10).
3. `n2rf1`: 512 on m2-reply512, blind same, third same and both
   stated swapped panels (7 in 10).
4. `n2rf1` blind s between 150 and 250 [199] (6 in 10); third s
   between 330 and 430 [382] (6 in 10).
5. On blind s and third s, `n2rf1` is above `n2` and `n2` is not below
   `base` (8 in 10).
6. Swapped and untold 0 on every reader (9 in 10).

If 3 or 4 fails, seed 1's gain is partly a property of its stream and
the report says so first.

## A second TRAIN seed for the named reader: result (2026-11-26)

Plan commit `ded15bc5f030`. wick 4090, `runs/c447/seed2`,
`conjunction-probe-v106` 5676c369c6e2, TRAIN stream `data/m2fmt-s2`
(tokens c5ecf61ce3f4, mask 225bd338e019). No source change, no bar.

Negatives first:

- The gaps do not move with the seed: `n2rf1` is 199 of 512 on blind
  s again, 0 on swapped and untold, and the q and qs panels stay low
  (blind q 60, qs 9; third q 16, qs 1). A new stream does not close
  them.
- Seed 2's `n2rf1` gives exactly seed 1's exact counts on blind s and
  third s, and the same count of right leading ids (3,395 and 3,857),
  while the reply ids written differ (6,621 against 5,969; 5,312
  against 5,516). I did not check prompt by prompt that the same
  prompts are right; the reports hold counts and hashes only.
- Only the TRAIN stream's seed changed. Panels, tokenizer and trunk
  key are seed 1's; the reader's choices were picked on seed 1 against
  these panels, read many times. Development counts, no milestone
  number.
- The GPU train was slower than in row 141 (kernel 109,027, 119,669
  and 197,806 ms), on a GPU another session's job used before and
  perhaps during the run; not looked into.
- `rf3` and the sealed panels not covered. Same-lab work.

Train: the GPU-written file equals the host file on all three (base
1f9617120e99, n2 56ee0537a617, n2rf1 87d0f929e5ec); a second GPU run
gives the same bytes; the control written last first differs. 22,296
forms, 115,367 jobs.

The GPU read of the GPU-trained file equals the host replay on all 45
readings. Exact of 512, seed 1 then seed 2:

| panel | base | n2 | n2rf1 |
|---|---|---|---|
| m2-reply512 | 512, 512 | 512, 512 | 512, 512 |
| blind same | 512, 512 | 512, 512 | 512, 512 |
| blind s | 19, 20 | 28, 28 | 199, 199 |
| blind swapped and untold | 0, 0 | 0, 0 | 0, 0 |
| blind q | 76, 60 | 76, 60 | 76, 60 |
| blind qs | 11, 9 | 11, 9 | 11, 9 |
| blind stated swapped | 512, 512 | 512, 512 | 512, 512 |
| third same | 512, 512 | 512, 512 | 512, 512 |
| third s | 41, 79 | 57, 89 | 382, 382 |
| third swapped and untold | 0, 0 | 0, 0 | 0, 0 |
| third q | 16, 16 | 16, 16 | 16, 16 |
| third qs | 1, 1 | 1, 1 | 1, 1 |
| third stated swapped | 512, 512 | 512, 512 | 512, 512 |

Seed 2's `n2rf1` holds 13,777 slots anchored on the reply (seed 1:
13,702).

Expectations: all six held (bytes equal; 45 readings equal; 512 on the
five panels; blind s 199 and third s 382 inside their ranges; `n2rf1`
above `n2`, `n2` not below `base`; swapped and untold 0).

So the gain of the named, reply-anchored reader on the s panels is the
same on a second TRAIN stream, trained and read on the 4090. `base`
moves with the seed (third s 41, 79; blind q 76, 60); `n2rf1`'s s
counts do not.

## The order-free GPU train of the named reader: source, plan and expectations (2026-11-26)

After the owner's "Order-free named train". Written and committed
before any build, train or read on wick.

Negatives first:

- Nothing is measured.
- The order-free train writes other rows than the in-order train, so
  it makes another reader. Its counts are unknown; `n2rf1`'s 199 and
  382 belong to the in-order reader and may not carry over.
- The host's order-free train already holds the named choice and reply
  anchors (`free.rs`, `walk_free`); no host run of it with them exists.
  The named choice reads the rows of the pass before, and the first
  pass has none, so one pass names nothing; two and three passes are
  run.
- The kernel change has no test off the GPU. The comparison with the
  host files on wick is its test. The offer code changed (one more
  bit, reply backs placed after the question's), which touches every
  order-free reader, so `base` is re-run order-free as the check that
  old readers come out the same.
- Another session's job holds the 4090 as I write; the run waits.
- One seed, development panels read many times, same-lab work.

Source: `reader_train.cu`: `free_walk` offers pointers anchored on the
reply and pushes a copied token as itself when `named_here` says so by
the old rows; `entry_code` orders a reply back after the sixteen
question backs inside 23 bits. `reader_train_device.rs` no longer
refuses the two choices off the in-order update.

Laptop: 98 conjunction tests pass (none covers the kernel).

Plan, wick 4090, folder `runs/c447/free1`, `conjunction-probe-v107`,
seed-1 stream. Three arms: `base` with `free2`; `n2rf1` choices with
`free2`; `n2rf1` choices with `free3`. Each: host `reader-save`,
`reader-gpu-train` against that file, `reader-gpu` of the GPU-written
file on the fifteen panels.

Expectations, my guesses:

1. `base` order-free: GPU bytes equal the host file (8 in 10).
2. Named, two passes: GPU bytes equal the host file (5 in 10); three
   passes (5 in 10).
3. The order-free GPU train's kernel time for the named reader is
   under a tenth of the in-order one's 140,683 ms (8 in 10) and under
   the host's own order-free train time (5 in 10).
4. The named order-free reader keeps 512 on m2-reply512 (6 in 10).
5. It reaches at least 150 on blind s (4 in 10) and 300 on third s (4
   in 10).

If 2 fails, the first differing row is read and the kernel fixed in a
new commit before any count from the GPU file is quoted.

## The order-free GPU train of the named reader: result (2026-11-26)

Source and plan commit `db6d5fc44546`. wick 4090, `runs/c447/free1`,
`conjunction-probe-v107` 56f7f59d90c1, train kernel e9815b661d3d,
seed-1 stream. No bar.

Negatives first:

- The order-free named reader is a worse reader than the in-order
  one. Exact of 512 at two passes: m2-reply512 209, blind same 260,
  blind s 11, third same 188, third s 145. At three passes: 414, 452,
  153, 422, 238. The in-order `n2rf1` has 512, 512, 199, 512, 382.
  The fast train does not yet train the reader the counts belong to.
- Order-free `base` is below in-order `base` too: m2-reply512 510 and
  blind same 498 against 512 and 512.
- Two and three passes only. The counts rise from two passes to three;
  whether more passes reach the in-order counts is not measured (the
  probe takes at most `free3`).
- The GPU equals the host on every arm, so this is the order-free rule
  with the named choice, not the kernel. Why it falls short is not
  traced; my reading (the named choice is decided from the rows of the
  pass before, which were keyed without it) is unproved.
- One seed, development panels read many times, same-lab work. The
  swapped, untold, q and qs counts are as before.

Check passed: built first time; 98 conjunction tests pass on wick.

Train, the GPU-written file against the host file:

| arm | host and GPU file | rows that differ | passes, launches | GPU kernel ms | host train ms |
|---|---|---|---|---|---|
| `base`, `free2` | 919c50a042c7 | 0 | 2, 48 | 1,320 | 8,465 |
| `n2rf1` choices, `free2` | a0e10f5aa035 | 0 | 2, 48 | 1,733 | 12,890 |
| `n2rf1` choices, `free3` | 0323073940bd | 0 | 3, 62 | 2,314 | 16,553 |

A second GPU run gives the same bytes, and the control with replies
written last first gives the same bytes too, as order-free must. The
in-order GPU train of `n2rf1` took 140,683 ms of kernel time (row
142): the order-free one is about eighty times faster, and about seven
times faster than the host's.

The GPU read of each GPU-written file equals the host replay on all
45 readings. Exact of 512:

| panel | base free2 | named free2 | named free3 | in-order n2rf1 |
|---|---|---|---|---|
| m2-reply512 | 510 | 209 | 414 | 512 |
| blind same | 498 | 260 | 452 | 512 |
| blind s | 21 | 11 | 153 | 199 |
| blind stated swapped | 498 | 262 | 452 | 512 |
| third same | 512 | 188 | 422 | 512 |
| third s | 41 | 145 | 238 | 382 |
| third stated swapped | 512 | 188 | 422 | 512 |
| swapped and untold | 0 | 0 | 0 | 0 |
| blind q, qs | 76, 11 | 76, 11 | 76, 11 | 76, 11 |
| third q, qs | 16, 1 | 16, 1 | 16, 1 | 16, 1 |

Slots anchored on the reply: 90,286 at two passes, 32,695 at three
(in-order: 13,702).

Expectations:

1. Held: `base` order-free equals the host file.
2. Held: the named reader equals the host file at two and at three
   passes.
3. Held: 1,733 ms is under a tenth of 140,683 ms and under the host's
   12,890 ms.
4. Failed: m2-reply512 is 209 and 414, not 512.
5. Failed at two passes (11 and 145). At three passes blind s 153
   holds and third s 238 fails.

So the order-free GPU train of the named reader is built, equal to
the host and fast, and the reader it trains at two or three passes is
not the reader of rows 138 to 143. This closes two and three passes,
not the order-free train.

## More order-free passes for the named reader: source, plan and expectations (2026-11-26)

After the owner's "Run more passes". Written and committed before any
build, train or read on wick.

Negatives first:

- Nothing is measured.
- Two points (two and three passes) are all there is. They rise, and a
  rise over two points says nothing about where it stops. The counts
  may stall below the in-order reader's, pass it, or fall again.
- An order-free reader that reaches the in-order counts is still
  another reader with other rows: equal counts would not make the two
  the same file.
- The change is to the probe's reading of its argument only; the
  kernel and the host train are untouched, so the train kernel should
  still be e9815b661d3d. No test covers the new parsing; the run is
  its test (a wrong pass count shows in the report's `passes`).
- One seed, development panels read many times, same-lab work.

Source: `conjunction-probe.rs`: `free_passes` reads `free` as one pass
and `freeN` as N passes (1 to 64), for `reader-save` and for
`reader-gpu-train`. `free2` and `free3` read as before.

Laptop: the probe builds; rustfmt is clean on the file. The library is
unchanged, so its tests were not run again here; wick runs them.

Plan, wick 4090, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v108`, seed-1 stream. Six arms: `n2rf1`
choices with `free4`, `free5`, `free6`, `free8` and `free12`; `base`
with `free8`. Each: host `reader-save`, `reader-gpu-train` against
that file, `reader-gpu` of the GPU-written file on the fifteen panels.

Expectations, my guesses:

1. The GPU bytes equal the host file on all six arms (8 in 10).
2. The named reader reaches 512 on m2-reply512 and on blind same at
   some pass count of the five (5 in 10).
3. At twelve passes blind s is at least 199 and third s at least 382,
   the in-order counts (3 in 10).
4. The counts stop changing between eight and twelve passes: the five
   main counts are the same at both (4 in 10).
5. `base` at eight passes has 512 on m2-reply512 and blind same (6 in
   10).
6. GPU kernel time stays under 10,000 ms at twelve passes (8 in 10).

If 1 fails on an arm, no count from that arm's GPU file is quoted
before the first differing row is read.

## More order-free passes for the named reader: result (2026-11-26)

Source and plan commit `b6619b5549ef`. wick 4090, `runs/c447/passes1`,
`conjunction-probe-v108` 8df5509f6999, train kernel e9815b661d3d
(unchanged), seed-1 stream. No bar.

Negatives first:

- More passes do not reach the in-order reader. The named order-free
  reader is the same file, 7bd64339a330, at four, five, six, eight and
  twelve passes: the train stops changing by the fourth pass. That
  file has, exact of 512, m2-reply512 492, third same 506 and third s
  304, against the in-order reader's 512, 512 and 382.
- So the order-free train as it stands cannot train the reader the
  counts of rows 138 to 143 belong to, at any pass count. The fast
  GPU train and the best reader are still two different things.
- Order-free `base` at eight passes has the counts it had at two
  (m2-reply512 510, blind same 498), though it is another file
  (57db771f81f1, not 919c50a042c7). Whether `base` has stopped
  changing at eight is not measured: one pass count only.
- Why the settled reader loses 20 prompts on m2-reply512, 6 on third
  same and 78 on third s is not traced. No prompt was read.
- One seed, development panels read many times, same-lab work. The
  swapped, untold, q and qs counts are as before.

Check passed: built first time; 98 conjunction tests pass on wick. My
first copy of the run script was empty (a `sed` form the laptop's
`sed` refuses) and ran nothing; the folder was still empty when the
real script started.

Train, the GPU-written file against the host file:

| arm | host and GPU file | rows that differ | passes, launches | GPU kernel ms | host train ms |
|---|---|---|---|---|---|
| `n2rf1` choices, `free4` | 7bd64339a330 | 0 | 4, 76 | 2,820 | 21,335 |
| `n2rf1` choices, `free5` | 7bd64339a330 | 0 | 5, 90 | 3,415 | 25,131 |
| `n2rf1` choices, `free6` | 7bd64339a330 | 0 | 6, 104 | 4,103 | 28,205 |
| `n2rf1` choices, `free8` | 7bd64339a330 | 0 | 8, 132 | 5,271 | 36,077 |
| `n2rf1` choices, `free12` | 7bd64339a330 | 0 | 12, 188 | 7,750 | 51,946 |
| `base`, `free8` | 57db771f81f1 | 0 | 8, 132 | 5,419 | 24,113 |

Each GPU file is the same on a second run and with replies written
last first. A pass costs about 600 ms of kernel time; four passes
(2,820 ms) are a fiftieth of the in-order GPU train's 140,683 ms and a
third of the host's in-order 8,465 ms.

The GPU read of each GPU-written file equals the host replay on all
90 readings. Exact of 512, with the two rows of row 144 beside them:

| panel | named free2 | named free3 | named free4 to free12 | in-order n2rf1 | base free8 |
|---|---|---|---|---|---|
| m2-reply512 | 209 | 414 | 492 | 512 | 510 |
| blind same | 260 | 452 | 512 | 512 | 498 |
| blind s | 11 | 153 | 199 | 199 | 21 |
| blind stated swapped | 262 | 452 | 512 | 512 | 498 |
| third same | 188 | 422 | 506 | 512 | 512 |
| third s | 145 | 238 | 304 | 382 | 41 |
| third stated swapped | 188 | 422 | 506 | 512 | 512 |
| swapped and untold | 0 | 0 | 0 | 0 | 0 |
| blind q, qs | 76, 11 | 76, 11 | 76, 11 | 76, 11 | 76, 11 |
| third q, qs | 16, 1 | 16, 1 | 16, 1 | 16, 1 | 16, 1 |

Slots anchored on the reply in the settled reader: 32,671 (three
passes 32,695; in-order 13,702).

Expectations:

1. Held: the GPU bytes equal the host file on all six arms.
2. Failed: blind same reaches 512, m2-reply512 stops at 492.
3. Failed: blind s is 199, third s is 304, not 382.
4. Held, and more: eight and twelve passes are the same file, as are
   four, five and six.
5. Failed: `base` at eight passes has 510 and 498.
6. Held: 7,750 ms at twelve passes.

So the pass count is closed as the cause: the order-free rule with
the named choice settles in four passes on a reader that matches the
in-order one on the blind panels (512, 199) and falls short on
m2-reply512 and the third set. This closes pass counts from two to
twelve for this rule, not the order-free train: another start (the
passes begun from the in-order reader's rows, say) is not tried.

## Which prompts the settled order-free reader loses: plan and expectations (2026-11-26)

After the owner's "Trace lost prompts". Written and committed before
any read on wick. No source change, no build, no train, no GPU.

Negatives first:

- Nothing is measured.
- A trace says where a reply first leaves the reference and which slot
  named the wrong id there. It does not say why the order-free train
  left that slot with that row; that needs the train's counts, which
  this does not read.
- `slot-trace` has not been run on a named reader with reply anchors
  before in this unit. Its exact counts are checked against the GPU
  read's before anything else is quoted.
- One seed, development panels read many times, same-lab work. Ids and
  counts only; no prompt text leaves wick.

Plan, wick host, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v108` 8df5509f6999 as built. Two readers: the
in-order `n2rf1` (`stop1/n2rf1.uorrdr`, 813187f374b3) and the settled
order-free one (`passes1/n2rf1-free4.uorrdr`, 7bd64339a330). Five
panels: m2-reply512, blind same, blind s, third same, third s.

1. `slot-trace` of each reader on each panel.
2. By prompt: exact in both, lost (in-order exact, order-free not),
   gained (the reverse), exact in neither. For the lost: the place the
   reply departs, the slot and the row that named the wrong id, whether
   the wanted id stands in the prompt, and whether a pointer, the copy
   or the next slot names it.
3. For each panel with lost prompts, the in-order reader is traced
   again with the control place set to the place most lost replies
   depart at, to read which slot names the right id there.

Expectations, my guesses:

1. The trace's exact counts equal the GPU read's on all ten: in-order
   512, 512, 199, 512, 382; order-free 492, 512, 199, 506, 304 (8 in
   10).
2. Third s: no prompt is gained; 78 are lost (4 in 10).
3. Blind s: the same 199 prompts are exact in both readers (6 in 10).
4. On third s at least seven in ten of the lost replies depart at one
   place (6 in 10).
5. On third s the wrong id is named by the pointer or the token slot,
   not the ladder, in most lost replies (5 in 10).
6. The 20 lost on m2-reply512 all depart by one slot (4 in 10).

If 1 fails for a reader on a panel, nothing from that trace is quoted.

## Which prompts the settled order-free reader loses: result (2026-11-26)

Plan commit `482b36c10796`. wick host, `runs/c447/settled1`,
`conjunction-probe-v108` 8df5509f6999 as built; in-order `n2rf1`
813187f374b3 against the settled order-free reader 7bd64339a330. No
build, no train, no GPU. No bar.

Negatives first:

- This says where and by which slot, not why. At the fourth id of the
  reply the settled order-free reader names another id than the
  in-order reader does, from a different slot. Why the order-free
  train leaves that slot ahead in those rows is not traced: the
  train's counts were not read.
- Nothing is gained anywhere. On no panel is a prompt exact for the
  order-free reader and not for the in-order one. The order-free
  reader's exact prompts are a subset of the in-order reader's on all
  five panels.
- Equal counts on blind s (199 and 199) do not mean equal readers: of
  the 313 prompts neither gets exact, only 28 leave the reference at
  the same place with the same id. On third s it is 58 of 130.
- Which question forms or values the lost prompts share is not read;
  their indexes fall in runs of every second prompt, which points at
  the panel's groups, and no group was looked up.
- One seed, development panels read many times, same-lab work. Ids and
  counts only.

Check first: the trace's exact count equals the GPU read's on all ten
(in-order 512, 512, 199, 512, 382; order-free 492, 512, 199, 506,
304).

By prompt, of 512:

| panel | exact in both | lost | gained | exact in neither |
|---|---|---|---|---|
| m2-reply512 | 492 | 20 | 0 | 0 |
| blind same | 512 | 0 | 0 | 0 |
| blind s | 199 | 0 | 0 | 313 |
| third same | 506 | 6 | 0 | 0 |
| third s | 304 | 78 | 0 | 130 |

The lost, where the order-free reply departs and what named the wrong
id there, with the slot of the in-order reader that names the right id
at that place (from a second trace of it with that control place):

| panel | lost | depart at the fourth id | order-free names the wrong id by | in-order names the right id by |
|---|---|---|---|---|
| m2-reply512 | 20 | 18 | pointer 18 (own row); ladder 2, at the seventh and sixteenth id, no row read | next 18 |
| third same | 6 | 6 | pointer 6 (own row) | next 6 |
| third s | 78 | 77 | token 76, pointer 1; next 1 at the fifth id (shared row) | pointer 67, copy 10 |

In all 104 lost replies the wanted id stands in the prompt. On
m2-reply512 and third same the wanted id is held in the answering row
(24 of 24 at the fourth id) and a pointer, the copy and the next slot
all name it; the order-free reader reads a pointer slot of that row
that names another id. On third s the wanted id is in another row than
the one that answers (77 of 78), a pointer names it in 28 and the copy
in 10, and the order-free reader names a token instead. Every third s
loss is in the pass for an empty read.

Expectations:

1. Held: the trace's exact counts equal the GPU read's on all ten.
2. Held: third s loses 78 and gains none.
3. Held: the same 199 prompts are exact on blind s in both.
4. Held: 77 of 78 on third s depart at one place, the fourth id.
5. Held: token 76 and pointer 1 on third s, ladder none.
6. Failed: on m2-reply512 a pointer names 18 and the ladder 2.

So the gap is one place and two patterns: on told-as-trained prompts
(m2-reply512, third same) a pointer slot stands ahead of the next slot
in the row that answers the fourth id; on third s a named token stands
where the in-order reader holds a pointer or a copy. Both are the
settled rows of the order-free rule; the pass count and the kernel are
closed as causes (rows 144 and 145).

## The train's counts in the rows that answer the fourth id: source, plan and expectations (2026-11-26)

After the owner's "Read train counts". Written and committed before
any build or read on wick. Host only; no train, no GPU.

Negatives first:

- Nothing is measured.
- The counts in a saved reader are where the train ended: how often
  each slot of a row was right and wrong over the replies counted
  against it. They do not say which replies wrote them, nor what the
  counts were at an earlier pass. So this can show that two rows differ
  and how, not the step of the order-free rule that made them differ.
- The two readers can answer the same place from rows under different
  keys (row 146: the in-order reader reads the second id another way
  on 9 of the 18 m2-reply512 losses). Where the keys differ the two
  rows are not the same row trained two ways, and are compared as
  such.
- One seed, development panels read many times, same-lab work. Ids and
  counts only.

Source: `conjunction.rs`, `slot_trace`: two new lists, every slot of
the row that answers the first wrong place and of the row that answers
the control place, best first, with its kind, right and wrong counts,
whether it is read, what it names there, and a pointer's shape or a
token's id (`row_slots`, `RowSlotSeen`). Nothing a reader, a train or
a read uses is changed.

Laptop: 98 conjunction tests pass; rustfmt clean on the file.

Plan, wick host, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v109`. The two readers of row 146 on
m2-reply512, third same and third s: the order-free reader traced as
before, the in-order one with control place 3 (the fourth id). For the
101 lost replies that depart there, the slots of the order-free
reader's answering row beside the slots of the in-order reader's.

Expectations, my guesses:

1. The new traces have the same outcome, place and named id by prompt
   as row 146's (9 in 10).
2. On m2-reply512 and third same (24 replies) the slot of the
   order-free row that names the wanted id is a `next` slot (6 in 10).
3. For those 24 the in-order reader's row does not hold the pointer
   the order-free row answers with (5 in 10).
4. For those 24 the winning pointer has more rights than the slot that
   names the wanted id in most (5 in 10).
5. On third s (77 replies) the order-free row's winning token slot has
   no wrong count in most (5 in 10).
6. On third s the in-order reader's row holds that same token slot,
   below its pointer or copy, in most (4 in 10).

If 1 fails on a trace, nothing from that trace is quoted.

## The train's counts in the rows that answer the fourth id: result (2026-11-26)

Source and plan commit `460f70e5c109`. wick host, `runs/c447/counts1`,
`conjunction-probe-v109` aefb8169d641; in-order `n2rf1` 813187f374b3 (control place
3) against the settled order-free reader 7bd64339a330. No train, no
GPU. No bar.

Negatives first:

- Five of my six guesses failed. I expected count differences; the
  first pattern has none.
- The first pattern's cause is read from the counts and the source
  together, not tested: no train was run with the tie order changed.
- The second pattern is described, not explained. The order-free row
  does not hold the pointer the in-order reader answers with, and
  whether it was never offered there, offered too rarely, or cut by
  the cap on pointers offered is not read.
- The two readers answer these places from rows under different keys
  in part (the reply so far is read another way on 12 of 24 in the
  first pattern; the rows' sizes differ throughout), so "the same row
  trained two ways" holds only loosely.
- One seed, development panels read many times, same-lab work. Ids and
  counts only.

Check first: built first time, 98 conjunction tests pass on wick, and
all six new traces have the same outcome, place and named id by prompt
as row 146's.

First pattern, m2-reply512 (18) and third same (6): a tie. In all 24
the order-free row and the in-order row hold the same four slots, each
with the same right count as the others in its row and no wrong count:

| reader | rank 0 | rank 1 | rank 2 | rank 3 | rights each, wrongs |
|---|---|---|---|---|---|
| order-free | pointer on the reply, narrow: names another id | the same pointer, wide: the wanted id | next: the wanted id | copy: the wanted id | 1,626 to 1,655 (m2-reply512), 227 to 238 (third same); 0 |
| in-order | next: the wanted id | copy: the wanted id | the wide pointer: the wanted id | the narrow pointer: another id | 224 to 236; 0 |

With every count tied, a row reads its lower slot first. The
order-free train orders equally offered slots pointers, next, copy,
tokens (`free.rs`, `rank`); the in-order train adds next, copy, then
pointers. In TRAIN the four always agreed (no wrong count), so the
order cost nothing there. On these 24 prompts the narrow pointer names
another id than the other three.

Second pattern, third s (76 of 77; the other one is the first pattern
again, by a pointer at rank 2): a full row of tokens. The order-free
row holds eight slots: two pointers on the question, right about 811 times
and never wrong, that name nothing at this place, then six token
slots, each right 3 times and wrong about 808. The reader names the first
token (id 429 on 39 prompts, 1390 on 37). The wanted id is in no slot
of the row. The in-order row holds five to seven slots and no token
among those read on 75 of 77: a copy and pointers, and answers by the
narrow pointer on the reply (67, right 106 to 126 times, never wrong)
or the copy (10). The order-free row does not hold that pointer (76 of
76), and the in-order row does not hold the token (76 of 76). The
order-free row counts about 811 replies, the in-order one about 126:
they are not one row.

Expectations:

1. Held: same outcome, place and named id by prompt on all six.
2. Failed: the best slot that names the wanted id is the wide pointer
   at rank 1; next names it too, at rank 2.
3. Failed: the in-order row holds the order-free row's winning
   pointer, at rank 3, in all 24.
4. Failed: equal rights in all 24.
5. Failed: the winning token is wrong about 808 times of 811.
6. Failed: the in-order row does not hold that token in 76 of 76.

So 24 of the 104 losses are a tie order and nothing else in the
counts, and 76 are a row whose eight slots went to two pointers and
six tokens that are almost never right. Neither is a pass count or a
kernel fault.

## The order-free train with the reads first on a tie: source, plan and expectations (2026-11-26)

After the owner's "Test tie order". Written and committed before any
build, train or read on wick.

Negatives first:

- Nothing is measured.
- This tests one reading of row 147's pattern A (24 lost replies: the
  order-free row and the in-order row hold the same four slots with
  equal counts, in a different order). It does not address pattern B
  (76 lost replies on third s, a full row of tokens with no reply
  pointer), which stays unexplained.
- The new order is not only the last sort. The same rank breaks ties
  when the train keeps the 8 most-offered slots of a row, so a row
  whose eighth place is tied can keep a different slot. A change in a
  count below can come from either step, and this run does not
  separate them.
- The new order is next, copy, pointers, tokens. The in-order train
  adds next, copy, then pointers in the order replies bring them; the
  order-free train has no such order, so its pointers stay ordered by
  shape (narrow before wide). The two are the same only where one
  pointer is tied, or where the read never reaches the pointers.
- One seed, development panels read many times, same-lab work. Ids and
  counts only. No bar.

Source, `crates/uor-r4-discrete`: a new train choice `readfreeN`
beside `freeN` (`Update::FreeReadsFirst`). `free.rs`: `rank` takes
whether the reads go first; with it, next is 0, copy 1 and a pointer
its old code plus 2; tokens are unchanged. `count_free` and
`write_free` pass it on; `saved.rs` calls `write_free` with it.
`reader_train.cu`: `entry_code` and `standing` take the same choice,
and `free_best`, `free_keep`, `free_sort` receive it as one more
argument; `reader_train_device.rs` passes it. `conjunction-probe`
parses `readfree` and `readfreeN`. `freeN` gives the old order in
every one of these, so every earlier order-free reader should come
out byte for byte as before.

Laptop: 99 conjunction tests pass (one new: the two orders, and which
choice asks for which); the probe builds; rustfmt clean on my lines.
The CUDA kernel is not built or run on the laptop.

Plan, wick, a new folder under `runs/c447` (named after listing it),
`conjunction-probe-v110`, the cuda tests of the crate first. Seed 1,
the settings of row 145. Three arms, each a host save, a GPU train and
the fifteen panel reads of the GPU file:

- `n2rf1-free4`: host `precise,across,named,replyfirst1,free4`, GPU
  `free4,named,replyfirst1`. The old order, to check nothing moved.
- `n2rf1-readfree4`: the same with `readfree4`.
- `n2rf1-readfree6`: the same with `readfree6`, to see whether it has
  settled by pass 4.

Expectations, my guesses:

1. `free4` gives 7bd64339a330 on host and GPU, as in row 145
   (9 in 10).
2. The GPU file equals the host file on both `readfree` arms
   (8 in 10).
3. `readfree4` and `readfree6` are the same file (7 in 10).
4. m2-reply512: 510 or more of 512, from 492 (6 in 10).
5. third same: 512 of 512, from 506 (6 in 10).
6. blind same stays 512 and blind s stays 199 (7 in 10).
7. third s moves by no more than 5 from 304, since its losses are
   pattern B (5 in 10).

If 1 fails, the build is not the one earlier rows used and nothing
from this run is compared with them. If 2 fails, the host file is the
reference and the GPU difference is reported as a kernel fault.

## The order-free train with the reads first on a tie: result (2026-11-26)

Source and plan commit `6e1209836bb5`. wick 4090, `runs/c447/tie1`,
`conjunction-probe-v110` a132be6e7909, train kernel 75cdaaf309c7, read
kernel a0adec6f1874; crate cuda tests 99 pass. Seed 1. No bar.

Negatives first:

- Guess 7 failed, and with it row 147's split into two patterns: third
  s moved from 304 to 382, by 78, where I expected 5 or fewer. The 76
  losses I called a second, unexplained pattern (a full row of tokens
  with no reply pointer) go away with the same change. This run does
  not say by which step: the new rank also breaks ties when a row
  keeps its 8 most-offered slots, and that step is not separated from
  the last sort.
- Two m2-reply512 replies are still lost against the in-order reader
  (510 of 512 against 512). They are not traced.
- The counts equal the in-order reader's on 14 of the 15 panels. That
  is counts. Whether the same prompts are answered, and with the same
  ids where both are wrong, is not checked: the in-order reader's
  panel files (`runs/c447/stop1`) are of an older form with no reply
  hash to set beside these.
- The reader changed in more than order: held rows 484,456 to 417,665
  and replies with an empty read 6,378 to 4,067. Neither is explained.
- On blind s the count is 199 under both orders but the hash of the
  reply ids differs, so replies there changed without the count
  moving.
- Kernel times are single timings (4 passes 3,531 ms, 6 passes
  2,813 ms) and are not a measure of the change.
- One seed, development panels read many times, same-lab work. No
  count is a milestone number.

What was run: three arms, each a host save, a GPU train against it and
the fifteen panel reads of the GPU file. Every GPU file equals its
host file, is the same on a second run, and every panel read is equal
on GPU and host with 0 prompts that differ.

| arm | reader | held rows | empty reads | kernel ms | host ms |
|---|---|---|---|---|---|
| `free4` (old order) | 7bd64339a330 | 484,456 | 6,378 | 3,583 | 24,736 |
| `readfree4` | 1bb90b8679fc | 417,665 | 4,067 | 3,531 | 24,328 |
| `readfree6` | 1bb90b8679fc | 417,665 | 4,067 | 2,813 | 33,259 |

Exact replies of 512 (in-order from `runs/c447/stop1`, reader
813187f374b3):

| panel | in-order | order-free, old order | order-free, reads first |
|---|---|---|---|
| m2-reply512 | 512 | 492 | 510 |
| blind same | 512 | 512 | 512 |
| blind s | 199 | 199 | 199 |
| blind swapped | 0 | 0 | 0 |
| blind untold | 0 | 0 | 0 |
| blind q | 76 | 76 | 76 |
| blind qs | 11 | 11 | 11 |
| blind stated | 512 | 512 | 512 |
| third same | 512 | 506 | 512 |
| third s | 382 | 304 | 382 |
| third swapped | 0 | 0 | 0 |
| third untold | 0 | 0 | 0 |
| third q | 16 | 16 | 16 |
| third qs | 1 | 1 | 1 |
| third stated | 512 | 506 | 512 |

The seven guesses: 1 held (`free4` is 7bd64339a330 on host and GPU);
2 held (GPU equals host on both new arms); 3 held (the same file at 4
and 6 passes); 4 held (510); 5 held (512); 6 held (512 and 199);
7 failed (382, moved by 78).

Reading: of the 104 replies the order-free reader lost against the
in-order one (row 146), 102 come back when tied slots are ordered
next, copy, pointers, tokens, and none of the panels that were equal
moves. The order-free train then differs from the in-order train by 2
replies on these fifteen panels, at about a seventh of the host time
on the GPU. Not shown: which step of the train the order acts through
for third s, why 2 replies are still lost, and whether the result
holds on a second seed.

## The two replies the reads-first order-free reader still loses: plan and expectations (2026-11-26)

After the owner's "Trace the two". Written and committed before any
read on wick. Host only; no build, no train, no GPU; no source change.

Negatives first:

- Nothing is measured.
- Two replies are two replies. Whatever they show is a description of
  those two rows, not a rate.
- As in row 147, a saved reader's counts are where the train ended.
  They can show how two rows differ, not which step of the train made
  them differ; whether the order acts through the keep of the 8
  most-offered slots or the last sort stays open after this.
- One seed, development panels read many times, same-lab work. Ids and
  counts only. No bar.

Plan, wick host, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v110` as built. The reads-first reader
1bb90b8679fc (`runs/c447/tie1/n2rf1-readfree4.uorrdr`) traced with
`slot-trace` on m2-reply512, blind same, blind s, third same and third
s, and set by prompt against the in-order reader's traces of row 146
(`runs/c447/settled1`), with row 146's table. Then the in-order reader
813187f374b3 traced on m2-reply512 with the control place set to the
place where the two lost replies depart, and the slots of the two
answering rows set side by side as in row 147.

Expectations, my guesses:

1. The traces count 510, 512, 199, 512 and 382 exact, as the GPU reads
   of row 148 did (9 in 10).
2. Blind same, third same and third s have 0 lost and 0 gained by
   prompt (7 in 10).
3. Where neither reader is exact, the two name the same id at the same
   place more often than under the old order (blind s 28 of 313, third
   s 58 of 130 in row 146) (6 in 10).
4. Both lost replies depart at place 3, the fourth id (6 in 10).
5. Both are a tie between pointers: the two rows hold the same slots
   with equal counts, next and copy do not answer there, and the
   order-free row has the narrow pointer before the wide one where the
   in-order row has the wide one first (4 in 10).

If 1 fails on a panel, nothing from that panel's trace is quoted.

## The two replies the reads-first order-free reader still loses: result (2026-11-26)

Plan commit `583ec95811a7`. wick host, `runs/c447/two1`,
`conjunction-probe-v110` a132be6e7909 as built; reads-first reader
1bb90b8679fc against in-order `n2rf1` 813187f374b3. No build, no
train, no GPU. No bar.

Negatives first:

- Two of my five guesses failed, the two about the losses themselves.
  They are not at the fourth id (places 6 and 15) and they are not a
  tie between pointers: the reads-first reader reads no row at all
  there.
- Why it holds no row there is not read. The in-order reader answers
  both from one row; this trace shows that the reads-first reader
  finds none (0 rows read, an empty pass, the wanted id in no other
  row), not which step of the order-free train left it out. Row 148's
  fall in held rows (484,456 to 417,665) is the same kind of fact and
  is not explained either.
- The plan named one in-order trace at "the place where the two
  depart". They depart at two places, so I ran two (control places 6
  and 15); the second is outside the script, by hand, with the same
  binary and reader.
- Two replies are a description, not a rate. One seed, development
  panels read many times, same-lab work. Ids and counts only.

By prompt, reads-first reader against the in-order reader, of 512:

| panel | in-order exact | reads-first exact | lost | gained | neither | neither, same place and id |
|---|---|---|---|---|---|---|
| m2-reply512 | 512 | 510 | 2 | 0 | 0 | 0 |
| blind same | 512 | 512 | 0 | 0 | 0 | 0 |
| blind s | 199 | 199 | 0 | 0 | 313 | 45 |
| third same | 512 | 512 | 0 | 0 | 0 | 0 |
| third s | 382 | 382 | 0 | 0 | 130 | 66 |

So on these five panels the two readers are exact on the same
prompts, but for the two. Where neither is exact they still mostly
name different ids or depart at different places (45 of 313, 66 of
130 agree; 28 and 58 under the old order).

The two lost replies, prompts 275 and 283 of m2-reply512. One wants id
3814 and is given 3797 at place 6; the other wants 3797 and is given
3814 at place 15. In both the reads-first reader reads 0 rows at that
place, the pass is empty, the ladder answers, and the wanted id stands
in the prompt. The in-order reader, traced with the control place set
to 6 and to 15, has read the reply so far the same way and answers
from the same seven-slot row both times:

| rank | slot | right | wrong | names there |
|---|---|---|---|---|
| 0 | pointer [128,1,1,103] | 10 | 0 | nothing |
| 1 | pointer [128,1,0,103] | 10 | 0 | nothing |
| 2 | next | 2,051 | 236 | the wanted id |
| 3 | copy | 2,051 | 236 | another id |
| 4 | pointer [0,1,1,260] | 236 | 2,042 | another id |
| 5 | pointer [1,2,0,260] | 236 | 2,042 | another id |
| 6 | token 1 | 236 | 2,042 | another id |

The new in-order trace (control place 6) equals row 146's by prompt.

The five guesses: 1 held (510, 512, 199, 512, 382); 2 held (0 lost
and 0 gained on blind same, third same, third s); 3 held (45 and 66
against 28 and 58); 4 failed (places 6 and 15); 5 failed (no row, not
a tie).

Reading: what is left between the two trains on these panels is one
missing row, hit twice, by two prompts whose wanted ids are each
other's wrong answer. It is a row the in-order train holds with a
`next` slot right 2,051 times of 2,287. Not shown: why the order-free
train does not hold it.

## Why the order-free train holds no row there: source, plan and expectations (2026-11-26)

After the owner's "Find missing row". Written and committed before any
build, train or read on wick.

Negatives first:

- Nothing is measured.
- The cause below is read from the source and from row 149's trace,
  and is a guess until the run. The run tests it by its effect (do the
  two replies come back), not by reading the address the train wrote
  under, so a pass supports the reading and does not prove it is the
  only cause.
- The new choice is host only. The kernel counts the rows for an empty
  read once and refuses the choice. A reader written this way is not a
  GPU-trained reader and no count from it can stand for a headline.
- One seed, development panels read many times, same-lab work. Ids and
  counts only. No bar.

What row 149's trace adds, read again: both readers read these two
replies in the pass for an empty read. The in-order reader's answering
row is one of the rows written for an empty read; the reads-first
reader holds no row, ordinary or for an empty read, under the address
of the reply so far at that place (`rows_elsewhere`: 6 forms read, 0
rows with the same history).

Reading of the source (`free.rs`, `write_free`): the ordinary rows are
counted `passes` times, each against the rows of the count before, and
settle. The rows for an empty read are counted once, and that count
reads rows that hold none of them: where the walk looks for a row for
an empty read it finds none and falls to the ordinary row. The reader
later reads the rows for an empty read first. Where the two name a
reply id by different slots (copied from the prompt or not), the reply
so far is addressed differently at serve than it was in the count, and
the place has no row. The in-order train writes these rows reply by
reply, each reading the ones before.

Source, `crates/uor-r4-discrete`: a train choice `readfreeNemptyM`
(`Update::FreeEmptyAgain`): the reads-first order with the rows for an
empty read counted M times, each count reading the rows of the one
before and replacing them. The replies counted (those whose own reply
met an empty read under the ordinary rows) are the same every time.
M = 1 is `readfreeN`. `reader_train_device.rs` refuses M other than 1.

Laptop: 99 conjunction tests pass; the probe builds; rustfmt clean on
my lines.

Plan, wick, a new folder under `runs/c447` (named after listing it),
`conjunction-probe-v111`, the cuda tests first. Seed 1, row 148's
settings, host `reader-save` with
`precise,across,named,replyfirst1,readfree4emptyM` for M = 1, 2, 3, 4.
For each file: the fifteen panel reads (`reader-gpu`, GPU and host
counts of the host-written file), and the by-prompt table of row 149
against the in-order reader on the five panels.

Expectations, my guesses:

1. M = 1 gives 1bb90b8679fc (9 in 10).
2. At M = 2, m2-reply512 is 512 of 512 (5 in 10).
3. At M = 2, none of the other fourteen counts moves from row 148's
   reads-first column (5 in 10).
4. M = 2, 3 and 4 are the same file (4 in 10).
5. At M = 2, 0 lost and 0 gained by prompt against the in-order reader
   on all five panels (4 in 10).

If 1 fails, the build is not row 148's and nothing is compared with
it. If 2 fails, the reading above is not the cause, or not the whole
of it, and is reported as such.

## Why the order-free train holds no row there: result (2026-11-26)

Source and plan commit `64c5c709031b`. wick host, `runs/c447/again1`,
`conjunction-probe-v111` 9a09ff7a355d; crate cuda tests 99 pass. Seed
1, host train only. No bar.

Negatives first:

- The cause is not found. Guess 2 failed: counting the rows for an
  empty read again changes the reader file and brings neither reply
  back. The reading I committed (those rows are counted once, against
  rows that hold none of them) is a true description of the source and
  is not why these two rows are missing, or not the whole of it.
- The run was not the one planned. Another session's jobs held wick's
  GPU (10.5 GB in use) for the whole run, so my script waited before
  its first GPU read. I stopped it by its own pid, with no GPU work
  started, and ran the rest on the host (`again1b-run.sh`): the saves
  for M = 2, 3, 4 and `slot-trace` in place of `reader-gpu`. No file
  from this run was read on the GPU.
- `slot-trace` is not a stand-in for the four q and qs panels: it
  counts 0 exact on them for M = 1, where row 148's GPU and host reads
  of the same file count 76, 11, 16 and 1. Those four are not reported
  here. The other eleven counts for M = 1 equal row 148's.
- The new choice is host only; the kernel refuses it. It did nothing
  for the counts and is kept as a tested negative, not as a train to
  use.
- One seed, development panels read many times, same-lab work.

Host train, `readfree4emptyM`:

| M | reader | held rows | replies with an empty read | host save ms |
|---|---|---|---|---|
| 1 | 1bb90b8679fc | 417,665 | 4,067 | 25,018 |
| 2 | 7eda25be72ab | 417,665 | 4,067 | 21,714 |
| 3 | 7eda25be72ab | 417,665 | 4,067 | 23,822 |
| 4 | 7eda25be72ab | 417,665 | 4,067 | 24,125 |

Exact of 512 by host `slot-trace`, the same for M = 1, 2, 3 and 4:
m2-reply512 510, blind same 512, blind s 199, blind swapped 0, blind
untold 0, blind stated 512, third same 512, third s 382, third swapped
0, third untold 0, third stated 512.

By prompt against the in-order reader, the same for every M:
m2-reply512 2 lost (prompts 275 and 283, places 6 and 15, by the
ladder) and 0 gained; blind same, blind s, third same and third s
0 lost and 0 gained; where neither is exact, 45 of 313 (blind s) and
66 of 130 (third s) name the same id at the same place. At M = 2 the
lost place still reads 0 rows and no row is held under the address of
the reply so far.

The five guesses: 1 held (M = 1 is 1bb90b8679fc); 2 failed (510, not
512); 3 held for the ten other counts read, not read for the four q
and qs panels; 4 held (M = 2, 3, 4 are one file); 5 failed (2 lost on
m2-reply512).

What is known after this, from rows 149 and 150 together: at both
lost places the reads-first reader holds no row at all under the
address of the reply so far, ordinary or for an empty read, under any
of the 6 forms it reads. The in-order reader holds one there, among
its rows for an empty read, and used it 2,287 times in its train. So
no reply the order-free train counted ever stood at that address,
however often the rows for an empty read are counted. Not shown: what
address the order-free train gives those replies instead. That needs
a trace of the train's own walk (the address each place is written
under) beside the reader's, which no instrument here prints yet.

## The order-free train's own walk at the two lost places: source, plan and expectations (2026-11-27)

After the owner's "Trace train walk". Written and committed before any
build or read on wick. Host only; no train change, no GPU.

Negatives first:

- Nothing is measured.
- The instrument walks the panel's prompt and reference as a TRAIN
  reply. Whether these two panel rows stand in TRAIN, and with what
  text before them, is not checked. The walk reads the same window the
  reader does, which TRAIN's walk of a corpus reply need not.
- Both walks read the saved reader's ordinary rows. The last order-free
  pass read the rows of the pass before; rows 145 and 148 found the
  file the same at 4 and 6 passes, so I take those rows to be the same.
  The count of the rows for an empty read read the same ordinary rows
  (M = 1). This is the reading the trace rests on, not a check of it.
- Two replies and two controls are a description, not a rate. One
  seed, development panels read many times, same-lab work. Ids and
  counts only. No bar.

Source, `crates/uor-r4-discrete`:

- `free.rs`: the order-free walk's callback also gets the history it
  keys each place by. Both callers in the train ignore it, so the rows
  it writes are unchanged.
- `free.rs`: `Asked::walk_traces` (`WalkTrace`, `WalkJob`, `WalkPlace`,
  `WalkSeen`). For each reply it records:
  - the reader fed the reference, up to the first place it names
    another id: what it names, by which slot, whether from a place in
    the prompt, and the history symbols it reads under;
  - for each kind of form TRAIN writes the reply under (token, class,
    open) and each count (ordinary, empty read): the history symbols
    the walk writes the place under, whether they are the reader's,
    and how many of its keys hold a row;
  - per job kind, whether TRAIN's generated reply met an empty read,
    so that the count of the rows for an empty read walks it.

  Writes nothing.
- `conjunction-probe walk-trace READER TRUNK_KEY PANEL OUT LIMIT
  INDEXES`.

Laptop: 100 conjunction tests pass (one new: on a trained reply of the
fixture the trace's ordinary walk finds a row under every key, and the
reader's rows are unchanged); the probe builds; rustfmt clean on my
lines.

Plan, wick host, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v112`:

- The crate cuda tests.
- A host save of `readfree4`, to check the train is unchanged.
- `walk-trace` on m2-reply512 rows 275 and 283 (lost) and 274 and 276
  (exact controls). It runs twice, on the reads-first reader
  1bb90b8679fc and on the in-order reader 813187f374b3. The second run
  is the order-free walk over the in-order train's rows.

Expectations, my guesses:

1. The host save is 1bb90b8679fc (9 in 10).
2. At the lost place, the history the reads-first reader reads under
   differs from the history every empty-read walk writes it under
   (7 in 10).
3. The two first part at an earlier place where one side read the id
   from a place in the prompt and the other did not, so one holds a
   copied run where the other holds the id (5 in 10).
4. Over the in-order reader's rows, the order-free walk's history at
   the lost place equals that reader's (5 in 10).
5. On the two controls, every walk has the reader's history at every
   place (6 in 10).

If 1 fails, the source change moved the train and nothing else here
is read.

## The order-free train's own walk at the two lost places: result (2026-11-27)

Source and plan commit `d9017c605737`. wick host, `runs/c447/walk1`,
`conjunction-probe-v112` 33d12300dc54; crate cuda tests 100 pass.
Reads-first reader 1bb90b8679fc, in-order `n2rf1` 813187f374b3,
m2-reply512 rows 275 and 283 (lost) and 274 and 276 (controls). No
train, no GPU read. No bar.

Negatives first:

- Guess 3 failed as written. I expected one side to read the id from
  the prompt and the other not. Both read it from the prompt; they
  read it from different places in it.
- What I have is the place and the mechanism, not a fix. Which read
  the train's walk takes the id by at that place is not recorded: the
  instrument prints the walk's history, not its slot.
- Why counting the rows for an empty read again (row 150, M = 2) did
  not open this address is not read. This instrument always walks the
  ordinary rows, as one count does, so it cannot replay a second
  count.
- The panel rows are walked as TRAIN replies. Whether they stand in
  TRAIN is not checked.
- Unexplained beside the finding: the open-form job's empty-read walk
  finds a row under 1 of its 6 or 12 keys, where the token-form job
  finds 6.
- Two replies and two controls are a description, not a rate. One
  seed, development panels read many times, same-lab work.

The train is unchanged: a host save of `readfree4` with this build is
1bb90b8679fc again.

Reply 275 (lost at place 6). The reader and every walk share the same
history through place 5:

| place | target | reads-first reader: by, from the prompt | history read under | rows under it |
|---|---|---|---|---|
| 0 | 617 | token, no | [] | 9,794 |
| 1 | 2097 | token, yes | [617] | 96 |
| 2 | 315 | next, yes | [617, 2097] | 96 |
| 3 | 265 | next, yes | [617, 2097, 315] | 96 |
| 4 | 3585 | next, yes | [617, 2097, 315, 4096] | 142,618 |
| 5 | 322 | **pointer**, yes | [617, 2097, 315, 4096] | 142,618 |
| 6 | 3814 | ladder names 3797 | **[617, 2097, 315, 4096, 4096]** | **0** |

At place 6, the four train walks (token and open jobs, ordinary and
empty-read counts) all write the place under [617, 2097, 315, 4096],
where 142,618 rows stand.

Reply 283 is the same at places 14 and 15: id 322 read by a pointer,
then a history with a second copied run that no row holds.

The in-order reader reads 322 by `next` at place 5 of reply 275 and at
place 14 of reply 283. Its run of copied ids goes on, its history at
the next place is [617, 2097, 315, 4096], and it answers there (147,790
rows under it).

Controls: for both readers, on both control rows and on the in-order
reader's reading of the two lost rows, every walk has the reader's
history at every place (0 places differ).

The five guesses:

1. Held: the save is 1bb90b8679fc.
2. Held: at the lost place every walk's history differs from the
   reader's.
3. Failed: both sides read the id from the prompt, from different
   places.
4. Held: over the in-order rows the walk's history equals the reader's
   at every place.
5. Held: 0 places differ on the controls.

Reading: the reads-first reader loses these two replies on the source
of an id it gets right, not on the id. At place 5 its row's best slot
is a pointer. The pointer reads 322 from a place that does not follow
the last copied place, so the reply so far gains a new copied run. The
train's walk carries the run on at the same place, so no reply the
train counted ever stood under the reader's next history, and no row
is there.

The in-order reader reads 322 by `next` and stays on the train's
address. So the 2 replies left between the two trains come from the
order-free train ranking a pointer first at a place where the in-order
train's row has `next` first, which is the same kind of rank question
as row 148. Not tested here.

## A read that goes on with the copied run: source, plan and expectations (2026-11-27)

After the owner's "Test the rank". Written and committed before any
build, train or read on wick.

Negatives first:

- Nothing is measured.
- The rule is wider than "next before a pointer in a row's rank". It
  does not need the row to hold a next-token slot. Wherever a row reads
  an id from a place, and the place after the last copied one holds the
  same id, the id is read from there. I chose the wider form because
  row 151 did not record whether the reads-first reader's row at place
  5 holds a next-token slot at all. The narrow form is not tested.
- It is a new read choice, `carry`, so it changes serving as well as
  the train. The reader, the train's walk, the in-order train's
  `written` place and both kernels read it from one place
  (`HeldRow::source_of`, `row_answer`, `row_source`).
- The panels are development panels read many times. One seed, same-lab
  work, ids and counts only. No bar.

Source, `crates/uor-r4-discrete`:

- `conjunction.rs`: `Reads::carry`; `HeldRow::source_of` takes the
  next-token read's place, where that read names the same token, over
  the first ranked copying slot's place. Only when some copying slot
  names the token, so a token read by a token slot alone stays a token.
- `saved.rs`: the choice is bit 7 of the saved read choices.
- `flat.rs`, `trained.rs`, `reader_read_device.rs`,
  `reader_train_device.rs`: the choice is carried to the kernels.
- `reader_common.cuh` (`Place::carry`, `row_answer`), `reader_read.cu`
  (parameter 24), `reader_train.cu` (`CFG_CARRY` 25, `row_source`).
- `conjunction-probe`: `carry` in `reader-save` read choices and in
  `reader-gpu-train` choices.

Laptop: 101 conjunction tests pass. The new one checks a copy read that
names 8 from place 7: under `carry` it is read from place 3, after the
last copied place 2, which also holds 8; off, or where that place holds
another id, or with no copied place, the place stays 7; a token slot
alone stays a token. With the rule's line set aside the test fails. The
CUDA code is not built on the laptop. rustfmt is clean on my lines.

Plan, wick 4090, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v113`, the steps of row 148's run:

- The crate cuda tests.
- Three arms, each a host `reader-save`, `reader-gpu-train` against it,
  and `reader-gpu` of the GPU-written file on the fifteen panels:
  - `n2rf1-readfree4`, carry off, a check that the source is unchanged;
  - `n2rf1-readfree4-carry`;
  - `n2rf1-carry`, the in-order train with carry, to see what the
    choice does where row 151 found no break.
- `walk-trace` of the `readfree4-carry` reader on m2-reply512 rows 275,
  283, 274 and 276.

Expectations, my guesses:

1. The `readfree4` host save is 1bb90b8679fc (9 in 10).
2. For both carry arms the GPU-written reader is the host file and the
   GPU read equals the host read on every panel (7 in 10).
3. `readfree4-carry` is exact on 512 of m2-reply512 (5 in 10).
4. No panel count of `readfree4-carry` falls by more than 5 below
   `readfree4`'s (5 in 10).
5. `n2rf1-carry` stays exact on 512 of m2-reply512 (6 in 10).

If 1 fails, the source change moved the reader with the choice off and
nothing else here is read.

## A read that goes on with the copied run: result (2026-11-27)

Source and plan commit `f2f680e7c143`. wick 4090, `runs/c447/carry1`,
`conjunction-probe-v113` dad50bcc14f1; crate cuda tests 101 pass. Seed
1, the `n2rf1` choices (`precise,across,named,replyfirst1`). No bar.

Negatives first:

- Only the wider rule is tested. The narrow one, a next-token slot the
  row holds ranked before a pointer, is not.
- The gain is the two replies row 151 traced, on the panel where they
  were found. The other fourteen panels do not move for either arm: no
  gain and no loss there.
- The choice changes what the train writes as well as how it is read.
  Beyond the saved choice bit, 184 bytes of the order-free reader and
  72 of the in-order reader differ from the files without it; the held
  row counts are the same. Which rows changed is not read.
- At place 5 of reply 275 the reader still names 322 by the pointer.
  The slot is unchanged; only the place the id is read from moved.
- One seed, development panels read many times, same-lab work. No
  milestone number is changed.

All five guesses held. With carry off the host save is 1bb90b8679fc
again, so the source change does not move the existing reader.

GPU: for all three arms the GPU-written reader is the host file, is the
same on a second run, and the GPU read equals the host read on every
panel (0 prompts differ). For both order-free arms the reversed control
writes the same file.

| arm | reader | m2-reply512 | blind s | third s | blind q | blind qs | third q | third qs |
|---|---|---|---|---|---|---|---|---|
| `readfree4` | 1bb90b8679fc | 510 | 199 | 382 | 76 | 11 | 16 | 1 |
| `readfree4,carry` | a9a7a8102a08 | **512** | 199 | 382 | 76 | 11 | 16 | 1 |
| in-order (`runs/c447/gpun2`) | 813187f374b3 | 512 | 199 | 382 | 76 | 11 | 16 | 1 |
| in-order, carry | f53a9ff16d1a | 512 | 199 | 382 | 76 | 11 | 16 | 1 |

On every arm: blind and third same and stated 512, swapped and untold
0. The order-free reader with carry now gives the in-order reader's
count on all fifteen panels.

Train time on the 4090: kernel 1,998 ms (`readfree4`), 2,012 ms
(`readfree4,carry`), 141,386 ms (in-order, carry); host 24.6 s, 19.3 s
and 8.2 s.

Walk trace of the `readfree4,carry` reader on m2-reply512 rows 275,
283, 274 and 276: the reader departs from the reference nowhere, and
every train walk has the reader's history at every place. At place 5
of reply 275 and place 14 of reply 283 the reader still reads 322 by a
pointer, but from the place after the last copied one, so the next
place stands under [617, 2097, 315, 4096] (142,618 rows) and is
answered.

## The narrow carry rule, only where the row holds a next-token slot: source, plan and expectations (2026-11-27)

After the owner's "Test narrow rule". Written and committed before any
build, train or read on wick.

Negatives first:

- Nothing is measured.
- "Next before a pointer in the row's rank" is read here as: where the
  row holds a next-token slot right at least the read's least count,
  the next-token read's place goes first over a higher-ranked pointer
  or copy read naming the same id. The slot that names the id does not
  change; only the place it is read from. Moving the next-token slot up
  the rank itself, so that it names the id, is not tested.
- A new read choice, `carryheld`, beside `carry` (row 152); like it, it
  changes serving as well as the train.
- Development panels read many times, one seed, same-lab work. No bar.

Source, `crates/uor-r4-discrete`:

- `conjunction.rs`: `Reads::carry_held`; in `HeldRow::source_of` the
  `carry` rule applies under `carry_held` only where a slot of the row
  is the next-token read, right at least `least` times.
- `saved.rs`: bit 8 of the saved read choices.
- `flat.rs`, `trained.rs`, `reader_read_device.rs` (parameter 25),
  `reader_train_device.rs` (`CFG_CARRY_HELD` 26).
- `reader_common.cuh`: `Place::carry_held`, `holds_next`, in
  `row_answer` (least `ROW_RIGHT`); `reader_train.cu` `row_source`
  (least 1).
- `conjunction-probe`: `carryheld` in both choice lists.

Laptop: 101 conjunction tests pass. The carry test now also checks
that under `carryheld` a copy read naming 8 from place 7 moves to place
3 only when the row holds a next-token slot, and stays at 7 when the
row has none or when place 3 holds another id. With the `carry_held`
term set aside the test fails. rustfmt is clean on my lines.

Plan, wick 4090, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v114`:

- The crate cuda tests.
- Host saves of `readfree4` (choice off) and `readfree4,carry`, to
  check that neither reader moves.
- Two arms, as row 152's: `n2rf1-readfree4-carryheld` and the in-order
  `n2rf1-carryheld`. Each is a host save, `reader-gpu-train` against
  it, and `reader-gpu` on the fifteen panels.
- `walk-trace` of the `readfree4-carryheld` reader on m2-reply512 rows
  275, 283, 274 and 276.

Expectations, my guesses:

1. The two host saves are 1bb90b8679fc and a9a7a8102a08 (9 in 10).
2. For both arms the GPU-written reader is the host file and the GPU
   read equals the host read on every panel (8 in 10).
3. `readfree4,carryheld` is exact on 512 of m2-reply512 (4 in 10): it
   does only if the rows that read 322 by the pointer at the two lost
   places also hold a next-token slot.
4. No panel count of `readfree4,carryheld` falls more than 5 below
   `readfree4`'s (7 in 10).
5. `n2rf1-carryheld` keeps every count of the in-order reader (7 in 10).

If 1 fails, the change moved readers it should not, and nothing else
here is read.

## The narrow carry rule, only where the row holds a next-token slot: result (2026-11-27)

Source and plan commit `3cfc99de325f`. wick 4090, `runs/c447/held1`,
`conjunction-probe-v114` 952923480247; crate cuda tests 101 pass.
Seed 1, the `n2rf1` choices. No bar.

Negatives first:

- The narrow and wide rules give the same count on every panel, so
  these panels cannot tell them apart. Their trained rows differ: 32
  bytes beyond the choice word in the order-free files and 72 in the
  in-order files. Which rows is not read.
- As with the wide rule, the gain is the two replies row 151 traced, on
  the panel they were found on; the other fourteen panels do not move.
- The rule moves the place, not the slot: the reader still names 322
  by the pointer at place 5 of reply 275 and place 14 of reply 283.
  Moving the next-token slot up the rank itself is not tested.
- One seed, development panels read many times, same-lab work. No
  milestone number is changed.

All five guesses held. The host saves of `readfree4` and
`readfree4,carry` are 1bb90b8679fc and a9a7a8102a08 again.

| arm | reader | m2-reply512 | blind s | third s | blind q | blind qs | third q | third qs |
|---|---|---|---|---|---|---|---|---|
| `readfree4` (row 152) | 1bb90b8679fc | 510 | 199 | 382 | 76 | 11 | 16 | 1 |
| `readfree4,carry` (row 152) | a9a7a8102a08 | 512 | 199 | 382 | 76 | 11 | 16 | 1 |
| `readfree4,carryheld` | 858296c2d599 | **512** | 199 | 382 | 76 | 11 | 16 | 1 |
| in-order (`runs/c447/gpun2`) | 813187f374b3 | 512 | 199 | 382 | 76 | 11 | 16 | 1 |
| in-order, carryheld | 7067f5785a41 | 512 | 199 | 382 | 76 | 11 | 16 | 1 |

On every arm: blind and third same and stated 512, swapped and untold
0. For both new arms the GPU-written reader is the host file, is the
same on a second run, and the GPU read equals the host read on every
panel (0 prompts differ); the order-free reversed control writes the
same file. Train kernel 2,002 ms (order-free) and 141,046 ms
(in-order); host 19.2 s and 9.4 s.

So the rows that read 322 by the pointer at the two lost places do hold
a next-token slot: the narrow rule is enough for them.

Bytes that differ, beyond the saved choice word:

| files | bytes |
|---|---|
| order-free: off against carryheld | 184 |
| order-free: carry against carryheld | 32 |
| in-order: off against carryheld | 32 |
| in-order: carry against carryheld | 72 |

Walk trace of the `readfree4,carryheld` reader on rows 275, 283, 274
and 276: no departure from the reference, and every train walk has the
reader's history at every place. The places read by a pointer or the
copy read are the same as under `carry`: places 5 and 19 of 275, 14
and 17 of 283.

## The carry rules on the second TRAIN seed: plan and expectations (2026-11-27)

After the owner's "Run seed 2". Written and committed before any save,
train or read on wick. No source change, no build.

Negatives first:

- Nothing is measured.
- Only the TRAIN stream's seed changes (`data/m2fmt-s2`, as row 145's
  seed-2 run). Panels, tokenizer and trunk key are seed 1's, and the
  read choices were picked on seed 1 against these panels, read many
  times.
- The byte counts between readers include the saved choice word; which
  rows differ is not read.
- Development panels, same-lab work. No bar.

Plan, wick 4090, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v114` 952923480247 as built, TRAIN stream
`data/m2fmt-s2`, trunk key `data/seed1-trunk-key.json`:

- A host save of the in-order `n2rf1` reader on seed 2, to check it is
  still `87d0f929e5ec` (row 145, built by v106).
- Four arms: `n2rf1-readfree4`, `n2rf1-readfree4-carry`,
  `n2rf1-readfree4-carryheld` and the in-order `n2rf1-carryheld`. Each
  is a host save, `reader-gpu-train` against it, and `reader-gpu` of
  the GPU-written file on the fifteen panels.
- `cmp -l` byte counts between the three order-free files, and between
  the in-order file and `n2rf1-carryheld`.
- Host `slot-trace` of the `readfree4` reader on m2-reply512, to name
  by number the prompts it loses, if any.

Expectations, my guesses:

1. The in-order host save is `87d0f929e5ec` (9 in 10).
2. For all four arms the GPU-written reader is the host file, the same
   on a second run, and the GPU read equals the host read on all sixty
   readings (8 in 10).
3. `readfree4` is below 512 on m2-reply512 on seed 2 (6 in 10).
4. `readfree4,carry` and `readfree4,carryheld` give the same count on
   every panel (7 in 10).
5. `readfree4,carryheld` gives seed 2's in-order counts on every panel:
   512 on m2-reply512 and the same and stated panels, blind s 199,
   third s 382, blind q 60, blind qs 9, third q 16, third qs 1, and 0
   on swapped and untold (5 in 10).
6. `n2rf1-carryheld` keeps every in-order count of seed 2 (8 in 10).

If 1 fails, v114 moved a seed-2 reader it should not have, and nothing
else here is read.

## The carry rules on the second TRAIN seed: result (2026-11-27)

Plan commit `4def1ba98558`. wick 4090, `runs/c447/s2carry1`,
`conjunction-probe-v114` 952923480247, TRAIN stream `data/m2fmt-s2`
(tokens c5ecf61ce3f4, mask 225bd338e019), trunk key 05df76adf882. No
source change, no build, no bar.

Negatives first:

- On seed 2 the order-free reader does not lose the two m2-reply512
  replies seed 1 lost; it is 512 there. It loses 2 elsewhere instead:
  blind same 510, blind s 197, blind stated 510, against the in-order
  reader's 512, 199 and 512.
- Neither carry rule moves a single count on seed 2. The gain of rows
  152 and 153 is the two seed-1 replies those rules were built from,
  not a fix of the order-free train.
- Which prompts are lost, and whether blind same and blind stated lose
  the same two, is not read. The planned slot trace ran on
  m2-reply512, where nothing is lost (512 exact), so it locates
  nothing.
- Only the TRAIN stream's seed changed; panels, tokenizer, trunk key
  and choices are seed 1's. Development panels read many times,
  same-lab work.

Check: the in-order `n2rf1` host save on seed 2 is `87d0f929e5ec`, row
145's file built by v106.

Train: for all four arms the GPU-written reader is the host file, the
same on a second run, and the GPU found every row and slot the host
holds. Order-free kernels 1,990, 1,980 and 2,010 ms; in-order 136,928
ms.

Exact of 512, GPU read of the GPU-written file, equal to the host read
on all sixty readings:

| panel | readfree4 | readfree4,carry | readfree4,carryheld | in-order (row 145) | in-order, carryheld |
|---|---|---|---|---|---|
| reader | 41f976f155a7 | 7debaa6c95f3 | f80b1e151888 | 87d0f929e5ec | 845666867fb4 |
| m2-reply512 | 512 | 512 | 512 | 512 | 512 |
| blind same | **510** | **510** | **510** | 512 | 512 |
| blind s | **197** | **197** | **197** | 199 | 199 |
| blind swapped, untold | 0 | 0 | 0 | 0 | 0 |
| blind q | 60 | 60 | 60 | 60 | 60 |
| blind qs | 9 | 9 | 9 | 9 | 9 |
| blind stated swapped | **510** | **510** | **510** | 512 | 512 |
| third same | 512 | 512 | 512 | 512 | 512 |
| third s | 382 | 382 | 382 | 382 | 382 |
| third swapped, untold | 0 | 0 | 0 | 0 | 0 |
| third q | 16 | 16 | 16 | 16 | 16 |
| third qs | 1 | 1 | 1 | 1 | 1 |
| third stated swapped | 512 | 512 | 512 | 512 | 512 |

Held rows 416,532 order-free and 497,115 in-order; 22,296 forms;
30,021 slots anchored on the reply order-free, 13,777 in-order.

Bytes differing (`cmp -l`, choice word included): off against carry
125, off against carryheld 125, carry against carryheld 34, in-order
against in-order carryheld 32.

Expectations: 1 held, 2 held, 3 failed (`readfree4` is 512 on
m2-reply512), 4 held, 5 failed (blind same, s and stated stay 2
short), 6 held.

So the order-free train's few losses depend on the stream, and the
carry rules, which change only the place an id is read from, recover
the seed-1 pair and nothing on seed 2. Closing the order-free gap on
both seeds needs the lost places read on seed 2 first.

## Which prompts the seed-2 order-free reader loses: plan and expectations (2026-11-27)

After the owner's "Trace lost prompts". Written and committed before
any trace on wick. No source change, no build, no train, no GPU.

Negatives first:

- Nothing is measured.
- A trace says where a reply first leaves the reference and which slot
  named the wrong id there, not why the order-free train left that
  slot ahead; the train's counts are not read.
- One seed (seed 2 only), development panels read many times,
  same-lab work. Ids and counts only; no prompt text leaves wick.

Plan, wick host, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v114` 952923480247 as built. Two seed-2
readers: in-order `n2rf1` (`seed2/n2rf1.uorrdr`, 87d0f929e5ec) and
order-free `readfree4` (`s2carry1/n2rf1-readfree4.uorrdr`,
41f976f155a7). Three panels: blind same, blind s, blind stated
swapped. The method is row 146's, with its two jq programs copied
unchanged from `runs/c447/settled1`:

1. `slot-trace` of each reader on each panel.
2. By prompt: exact in both, lost, gained, exact in neither; for the
   lost, the place the reply departs, the slot and row that named the
   wrong id, and whether the wanted id stands in the prompt and which
   slots name it.
3. The in-order reader traced again with the control place set to the
   place most lost replies depart at, to read which slot names the
   right id there.
4. The lost prompt indexes compared across the three panels.

Expectations, my guesses:

1. The trace's exact counts equal the GPU read's: in-order 512, 199,
   512; order-free 510, 197, 510 (9 in 10).
2. No prompt is gained on any of the three (8 in 10).
3. Blind same and blind stated lose the same two prompt indexes (6 in
   10).
4. Every lost reply departs at the fourth id, place 3 (6 in 10).
5. The order-free reader names the wrong id by a pointer slot in every
   lost reply (5 in 10).
6. Blind s loses the same two indexes as blind same (4 in 10).

If 1 fails for a reader on a panel, nothing from that trace is quoted.

## Which prompts the seed-2 order-free reader loses: result (2026-11-27)

Plan commit `02f9937dc3d0`. wick host, `runs/c447/s2lost1`,
`conjunction-probe-v114` 952923480247 as built; in-order `n2rf1`
87d0f929e5ec against order-free `readfree4` 41f976f155a7, both trained
on seed 2. Row 146's jq programs copied unchanged (d1dd6d518937,
86c1f31aea52). No build, no train, no GPU. No bar.

Negatives first:

- This says where and by which slot, not why. The order-free train
  leaves a pointer slot of a shared row ahead of the next-token slot at
  two places; the train's counts there were not read.
- The pointer names a wrong id, not the right id from a wrong place.
  That is why neither carry rule (rows 152, 153) helps on seed 2: both
  move only the place of an id the pointer already names correctly.
- Which question form or value prompts 453 and 461 share is not read.
- Seed 2 only, development panels read many times, same-lab work. Ids
  and counts only.

Check first: the trace's exact counts equal the GPU read's on all six
(in-order 512, 199, 512; order-free 510, 197, 510).

By prompt, of 512:

| panel | exact in both | lost | gained | exact in neither |
|---|---|---|---|---|
| blind same | 510 | 2 | 0 | 0 |
| blind s | 197 | 2 | 0 | 313 |
| blind stated swapped | 510 | 2 | 0 | 0 |

The same two prompts, 453 and 461, are lost on all three panels. Each
lost reply:

| panel | prompt | departs at place | order-free names | wanted | by | row |
|---|---|---|---|---|---|---|
| blind same | 453 | 8 | 273 | 841 | pointer | shared, 12 read |
| blind same | 461 | 9 | 841 | 273 | pointer | shared, 12 read |
| blind s | 453 | 8 | 273 | 841 | pointer | shared, 12 read |
| blind s | 461 | 9 | 841 | 273 | pointer | shared, 12 read |
| blind stated | 453 | 9 | 841 | 273 | pointer | shared, 12 read |
| blind stated | 461 | 8 | 273 | 841 | pointer | shared, 12 read |

- In all six the wanted id stands in the prompt and is held both in the
  answering row and in another row. The copy and the next-token slot
  name it; no pointer does. Every loss is in the pass for an empty read.
- The two prompts cross: where one wants 841 the reader writes 273, and
  where the other wants 273 it writes 841. On the stated panel, whose
  values are swapped, the two prompts trade places and ids.
- With the control place set to place 8, the in-order reader names the
  right id by the next-token slot (3 of 3), over the same copied run.

Expectations:

1. Held: the trace's exact counts equal the GPU read's on all six.
2. Held: no prompt is gained.
3. Held: blind same and blind stated lose the same two indexes.
4. Failed: the lost replies depart at places 8 and 9, not 3.
5. Held: a pointer slot names the wrong id in every lost reply.
6. Held: blind s loses the same two indexes as blind same.

So on seed 2 the order-free gap is one pair of prompts and one pattern,
late in the reply: a pointer slot of a shared row, holding another
prompt's value, stands ahead of the next-token slot. On seed 1 (row
146) the settled order-free reader's pointer also stood ahead of the
next slot, at the fourth id in the reader's own row. A rule that puts
the next-token slot ahead of a pointer naming a different id, where the
row holds a next slot, is the open test; the carry rules do not reach
it.

## The next-token read before a pointer naming another id: source, plan and expectations (2026-11-27)

After the owner's "Test next-first rule". Written and committed before
any build, train or read on wick.

Negatives first:

- Nothing is measured.
- The rule is read from rows 146 and 155: in every traced loss of the
  order-free reader a pointer slot named a wrong id where the row also
  held a next-token slot that named the wanted one. That is 104 losses on
  seed 1 and 2 prompts on seed 2. The rule is made to fit them, on
  development panels read many times. Where a pointer is right and the
  next-token read names something else, the rule can lose replies.
- The rule changes which slot answers, not its rank in the row. It
  applies to pointers only; a copy read ranked first is left as it is.
  Like `carry`, it changes the train's walk as well as serving.
- Two seeds, same-lab work. No bar.

Source, `crates/uor-r4-discrete`:

- `conjunction.rs`: `Reads::next_first`. In `HeldRow::read`, where the
  first ranked slot that names a token here is a pointer, the row holds
  a next-token slot right at least `least` times, and that read names
  another token, the next-token read answers. Its place and record follow
  from that slot.
- `saved.rs`: bit 9 of the saved read choices (values up to 1023).
- `flat.rs`, `trained.rs` (`reader_named` gains `next_first`),
  `reader_read_device.rs` (parameter 26), `reader_train_device.rs`
  (`CFG_NEXT_FIRST` 27, cfg of 28 words).
- `reader_common.cuh`: `Place::next_first`; in `row_answer` after the
  ranked pick, the same rule at least `ROW_RIGHT`. `reader_train.cu` sets
  it at its three places; `reader_read.cu` from parameter 26.
- `conjunction-probe`: `nextfirst` in both choice lists; the gpu-train
  report gains `next_token_read_before_a_pointer_naming_another`.

Laptop: 102 conjunction tests pass. The new test reads a row whose
pointer, ranked above its next-token slot, names 5 from place 5. Under
`nextfirst`, after a copied run ending at place 2, the next-token read
answers 8 from place 3. Without the choice, without a next-token slot,
or where the next-token read also names 5, the pointer answers. A copy
read ranked first is unchanged. With the rule set aside, the test fails.
The driver-source pin is unchanged.

Plan, wick 4090, a new folder under `runs/c447` (named after listing
it), `conjunction-probe-v115` built from this commit:

- The crate cuda tests.
- Host saves of seed 1 `readfree4` and seed 2 `readfree4` without the
  choice, to check that they are still 1bb90b8679fc and 41f976f155a7.
- On each seed (`data/m2fmt`, `data/m2fmt-s2`), two arms:
  `n2rf1-readfree4-nextfirst` and the in-order `n2rf1-nextfirst`. Each is
  a host save, `reader-gpu-train` against it, and `reader-gpu` of the
  GPU-written file on the fifteen panels.

Expectations, my guesses:

1. The two check saves are unchanged (9 in 10).
2. For all four arms the GPU-written reader is the host file, the same
   on a second run, and the GPU read equals the host on all sixty
   readings (8 in 10).
3. Seed 2: `readfree4,nextfirst` gets blind same 512, blind s 199 and
   blind stated 512 (5 in 10).
4. Seed 1: `readfree4,nextfirst` gets 512 on m2-reply512 (5 in 10).
5. `readfree4,nextfirst` gives the in-order counts on all fifteen panels
   on both seeds (3 in 10).
6. The in-order reader with `nextfirst` keeps every count on both seeds
   (5 in 10).
7. No panel count of an order-free `nextfirst` arm falls more than 5
   below `readfree4`'s on its seed (6 in 10).

If 1 fails, the change moved readers it should not have, and nothing
else here is read.

### Result (2026-11-27)

wick 4090, `conjunction-probe-v115` built from c89c65a5eea0, `runs/c447/nf1`.

Negatives first:

- **The next-first read loses most replies on both seeds.** It loses them
  with the order-free and with the in-order reader alike. On m2-reply512,
  blind same and blind stated, seed 1 falls from 510–512 to 132 and seed 2
  to 88. Blind s falls to 37 and 33, and third s from 382 to 114 and 72.
- It recovers neither of row 155's two seed-2 prompts as a gain: blind
  same is 88, not 512.
- The rule also moves the train. On seed 1 the order-free train holds
  491885 rows instead of 417665, and its replies with an empty read rise
  from 4067 to 12506. Seed 2 moves the same way: 491745 rows, 12960 empty.
- I have not traced which replies the rule loses or at which place. So
  this says that the rule as worded loses, not whether the loss comes from
  the read or the train walk it changes.
- Two seeds, development panels read many times, same-lab work. No bar.

Checks. The crate's 102 conjunction tests pass in the cuda build. Plain
`readfree4` saves are unchanged on both seeds: 1bb90b8679fc and
41f976f155a7. On all four arms the GPU-written reader is the host file,
the same on a second run, and the GPU read equals the host on all sixty
readings (differ 0). The report key
`next_token_read_before_a_pointer_naming_another` is true on all four.

| seed | reader | file | held rows | empty reads |
|---|---|---|---|---|
| 1 | readfree4,nextfirst | acaf8923f085 | 491885 | 12506 |
| 1 | in-order nextfirst | 4728cb49e721 | 564264 | 15202 |
| 2 | readfree4,nextfirst | 12f3bd59e22c | 491745 | 12960 |
| 2 | in-order nextfirst | bd8aafb30813 | 574774 | 18241 |

Exact replies, GPU read of the GPU-written reader. Both `nextfirst`
readers give the same count on every panel of their seed. The columns
before them are row 152 for seed 1 `readfree4` and row 154 for seed 2.

| panel | s1 readfree4 | s1 nextfirst (both) | s2 readfree4 | s2 nextfirst (both) |
|---|---|---|---|---|
| m2-reply512 | 510 | 132 | 512 | 88 |
| blind same | 512 | 132 | 510 | 88 |
| blind s | 199 | 37 | 197 | 33 |
| blind q | 76 | 76 | 60 | 60 |
| blind qs | 11 | 11 | 9 | 9 |
| blind stated | 512 | 132 | 510 | 88 |
| third same | 512 | 132 | 512 | 88 |
| third s | 382 | 114 | 382 | 72 |
| third q | 16 | 16 | 16 | 16 |
| third qs | 1 | 1 | 1 | 1 |
| third stated | 512 | 132 | 512 | 88 |
| swapped, untold (both sets) | 0 | 0 | 0 | 0 |

The q and qs panels are the same with and without the rule.

Guesses:

1. Checks unchanged: held.
2. GPU equals host everywhere: held.
3. Seed-2 recovery to 512, 199, 512: failed (88, 33, 88).
4. Seed-1 512 on m2-reply512: failed (132).
5. In-order counts on all panels: failed.
6. In-order with `nextfirst` keeps every count: failed.
7. No panel falls more than 5 below: failed.

Reading. Row 155 traced only the replies the pointer got wrong. Where the
pointer is right, the row's next-token read evidently often names another
id, so giving way to it everywhere costs far more replies than the two it
was written for. The rule stays a saved, off-by-default choice. A next
step that would say why is a slot trace of the seed-1 `nextfirst` reader
on m2-reply512 against `readfree4`, row 146's method: it would show where
the lost replies depart, and whether the next-token slot or the changed
train named the wrong id.

## Where the next-first reader loses replies: plan and expectations (2026-11-27)

After the owner's "Trace next-first losses". Written and committed before
any trace on wick.

Negatives first:

- This is a trace, not a fix, and nothing is trained.
- It reads seed 1 only, on m2-reply512 and blind s.
- The host slot trace walks the reader's own read (`Asked::answer`, which
  applies `next_first` from the saved choices). So its `by_slot` shows the
  slot that named the departing id under the rule.
- It can split the losses two ways. Where `by_slot` is `next` and a read
  pointer in the same row names the wanted id, the read rule threw a right
  pointer away. Where the departing slot is anything else, the rows
  themselves differ, which is the changed train walk. It cannot say why the
  train walk wrote different rows.
- Development panels read many times, same-lab work, no bar.

Plan, wick host, a new folder `runs/c447/nflost1`, `conjunction-probe-v115`
as built (no build):

- Host `slot-trace` of seed 1 `readfree4` (`runs/c447/carry1/n2rf1-readfree4.uorrdr`,
  1bb90b8679fc) and seed 1 `readfree4,nextfirst`
  (`runs/c447/nf1/s1-n2rf1-readfree4-nextfirst.uorrdr`, acaf8923f085) on
  m2-reply512 and blind s.
- Row 146's cross-table (`settled1.jq`, unchanged) with `readfree4` as the
  reference.
- A new tally `nflost1.jq` (below) over the replies `readfree4` gets exact
  and `nextfirst` does not.
- `readfree4` traced again at the place most losses depart, with
  `settled1-ctl.jq` (unchanged).

```jq
# claude-447: by which slot the next-first reader (input) loses the replies the readfree4 reader ($a) gets exact.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
def top(n): to_entries | sort_by(-.value) | .[0:n] | from_entries;
def first_naming: [.answering_row_slots[]? | select(.read and .names != "nothing")] | sort_by(.rank) | .[0];
[range(0; (.trace|length)) as $i | select($a[0].trace[$i].outcome=="exact" and .trace[$i].outcome!="exact") | .trace[$i]] as $lost
| ($lost | map(select(.by_slot=="next"))) as $next
| {lost: ($lost|length), by_slot: ($lost|tally(.by_slot)), by_row: ($lost|tally(.by_row)),
   next_where_a_read_pointer_names_the_wanted_id: ($next|map(select(any(.answering_row_slots[]?; .kind=="pointer" and .read and .names=="the wanted id")))|length),
   next_where_the_first_ranked_naming_slot_is_a_pointer_naming_it: ($next|map(select(first_naming | (.kind=="pointer" and .names=="the wanted id")))|length),
   next_row_read_slots: ($next|tally([.answering_row_slots[]? | select(.read) | "\(.kind):\(.names)"] | sort | join(","))|top(8)),
   not_next_row_read_slots: ($lost|map(select(.by_slot!="next"))|tally("\(.by_slot) <- " + ([.answering_row_slots[]? | select(.read) | "\(.kind):\(.names)"] | sort | join(",")))|top(8)),
   place: ($lost|tally(.place)), place_slot: ($lost|tally("\(.place) \(.by_slot)")|top(10)),
   copied: ($lost|tally(.copied|map(tostring)|join(""))|top(6)),
   empty_pass: ($lost|tally(.empty_pass)), rows_read: ($lost|tally(.rows_read)|top(6))}
```

Expectations, my guesses:

1. The trace's exact counts equal the GPU read's: 510 and 132 on
   m2-reply512, 199 and 37 on blind s (9 in 10).
2. `nextfirst` gains no reply `readfree4` misses (7 in 10).
3. More than half the lost replies depart by the next-token slot (6 in 10).
4. In most of those, the first ranked naming slot of the row is a pointer
   naming the wanted id: the read threw away a right pointer (5 in 10).
5. The place most losses depart at is 3, the first value (4 in 10).

### Result (2026-11-27)

wick host, `conjunction-probe-v115` as built, `runs/c447/nflost1`. No build,
no train, no GPU.

Negatives first:

- **Every lost reply is a missed stop.** On both panels the id each lost
  reply wants at its departure is the end of the reply (id 1). A pointer
  ranked first in the reply's own row names that end. The next-token slot
  names a further id, and the rule takes it, so the reply runs on.
- The rule never takes the right id where the pointer is wrong. No reply is
  gained, and the two seed-2 prompts of row 155 are not on these panels'
  seed.
- It is not shown here whether the changed train walk (row 156: more held
  rows, three times the empty reads) has the same cause. Up to the departing
  place both readers copy the same way on every lost reply at the modal
  place. The losses are at the read.
- Seed 1 only, two panels, development panels read many times, same-lab
  work. No bar.

| | m2-reply512 | blind s |
|---|---|---|
| trace exact, `readfree4` / `nextfirst` | 510 / 132 | 199 / 37 |
| lost / gained / neither | 378 / 0 / 2 | 162 / 0 / 313 |
| lost by the next-token slot | 378 | 162 |
| ... where a read pointer, ranked first, names the wanted id | 378 | 162 |
| the wanted id is the end (id 1) | 378 | 162 |
| answering row | own, 378 | own, 162 |
| place most depart at | 10 (86) | 14 (40) |
| empty-read pass | 294 | 158 |

On both panels every lost reply's row reads the same kinds of slot:
- three pointers, each naming the wanted id;
- a token slot naming the wanted id, and one naming another id;
- the copy and the next-token slot, both naming the id the reply went on
  with.

Retraced at the place most depart at, `readfree4` names the end there by a
pointer in all 86 (m2-reply512) and all 40 (blind s). Its copied runs up to
that place equal the `nextfirst` reader's.

Guesses:

1. The trace equals the GPU read: held.
2. Nothing is gained: held.
3. Over half the losses depart by the next-token slot: held (all).
4. A first-ranked pointer naming the wanted id in most of them: held (all).
5. Modal place 3: failed (10 and 14, the reply's end).

Reading. The next-token slot, read in the middle of a copied value, names
the id that follows in the source. At the end of a reply the right answer
is to stop, and a pointer names that stop. Row 155's two seed-2 losses were
the other way round: a pointer named a wrong *value*, not the end. So a
narrower rule could give way to the next-token read only where the pointer
names an id other than the end. That is untested.

## The next-token read except where the pointer names the end: source, plan and expectations (2026-11-27)

After the owner's "Test the narrow rule". Written and committed before any
build, train or read on wick.

Negatives first:

- Nothing is measured.
- The rule is fitted to two traces on development panels read many times.
  Row 157 found every `nextfirst` loss to be a missed stop. Row 155 found
  two seed-2 losses where a pointer named a wrong value.
- Keeping the end does not say the next-token read is right where a pointer
  names a value. Row 157 traced only the first place each reply departs, so
  later places where the rule takes a wrong next id were not seen.
- Like `nextfirst`, it changes the train walk as well as serving.
- Two seeds, same-lab work, no bar.

Source, `crates/uor-r4-discrete`:

- `conjunction.rs`: `Reads::next_keeps_end`; host `Place` carries the
  reader's end id. In `HeldRow::read`, under `next_first`, a pointer that
  names the end keeps its answer.
- `saved.rs`: bit 10, values up to 2047.
- `flat.rs`: `Flat::next_keeps_end`.
- `reader_read_device.rs`: parameter 26 carries bit 0 `next_first` and bit 1
  `next_keeps_end`.
- `reader_train_device.rs` and `trained.rs`: `train(..)` and
  `reader_named(..)` take `next_keeps_end`, packed into `CFG_NEXT_FIRST` the
  same way.
- `reader_common.cuh`: `Place::eos`; `row_answer` keeps a pointer naming
  the end under bit 1. `reader_train.cu` sets `at.eos` at its three places
  and `reader_read.cu` sets it once.
- `conjunction-probe`: the choice `nextvalue` sets both bits; the gpu-train
  report gains `pointer_naming_the_end_kept`.

Laptop: 103 conjunction tests pass. The new test reads a row whose pointer,
ranked first, names 5 and whose next-token read names 8. Under `nextvalue`
it answers 5 where 5 is the end, and 8 where the end is another id; under
`nextfirst` alone it answers 8. With the rule set aside, the test fails
(8 for 5). The driver-source pin test passes.

Plan, wick 4090, a new folder `runs/c447/nv1`, `conjunction-probe-v116` built
from this commit:

- The crate cuda tests.
- Host check saves on seed 1 of `readfree4` (expect 1bb90b8679fc) and
  `readfree4,nextfirst` (expect acaf8923f085), and on seed 2 of `readfree4`
  (expect 41f976f155a7).
- On each seed two arms: `n2rf1-readfree4-nextvalue` and the in-order
  `n2rf1-nextvalue`. Each is a host save, `reader-gpu-train` against it, and
  `reader-gpu` of the GPU-written file on the fifteen panels.

Expectations, my guesses:

1. The three check saves are unchanged (9 in 10).
2. GPU equals host on all four arms and sixty readings (8 in 10).
3. Seed 2 `readfree4,nextvalue` gets blind same 512, blind s 199 and blind
   stated 512, recovering row 155's two prompts (4 in 10).
4. Seed 1 `readfree4,nextvalue` gets at least 510 on m2-reply512 (5 in 10).
5. No panel count of an order-free `nextvalue` arm falls more than 5 below
   `readfree4` on its seed (5 in 10).
6. The in-order `nextvalue` reader keeps the in-order counts of row 153
   (seed 1) and row 154 (seed 2) on every panel (5 in 10).

If guess 1 fails, the change moved readers it should not have, and nothing
else here is read.

### Result (2026-11-27)

wick 4090, `conjunction-probe-v116` built from 0448677636db,
`runs/c447/nv1`. A power cut stopped the first attempt while the build was
copying the binary; nothing had been trained or read. The cut folder and
the empty binary are kept as `runs/c447/nv1-cut1` and
`conjunction-probe-v116.cut1-empty`. The ten changed sources were touched
so the crate rebuilt in full. All inputs were checked against their hashes
before the rerun.

Negatives first:

- **The in-order reader with `nextvalue` loses replies on both seeds.**
  m2-reply512, blind same, blind stated and third same/stated fall from
  512 to 468. Blind s falls to 196 (seed 1) and 193 (seed 2), and third s
  to 379 and 376. These losses are not traced.
- On seed 1 the order-free `nextvalue` reader moves no count. Its two
  m2-reply512 losses (510, row 149) remain.
- The order-free gain is two prompts on three panels of one seed, on
  development panels read many times. It is the case the rule was fitted
  to (row 155), so it is not evidence the rule generalizes.
- Same-lab work, no bar.

Checks:

- The 103 conjunction tests pass in the cuda build.
- The check saves are unchanged: seed 1 `readfree4` 1bb90b8679fc, seed 1
  `readfree4,nextfirst` acaf8923f085, seed 2 `readfree4` 41f976f155a7.
- On all four arms the GPU-written reader is the host file and the same on
  a second run, and the GPU read equals the host on all sixty readings.

**The order-free train is unmoved.** The `readfree4,nextvalue` readers
(seed 1 e99852bdeb13, seed 2 defd3f90e22b) hold the same rows and the same
empty-read replies as `readfree4`: 417665 and 4067, 416532 and 4201. Each
differs from the `readfree4` file in 33 bytes, which are the saved choice
byte (bit 9 and 10) and the 32-byte digest. So on the order-free reader,
`nextvalue` changes serving only, on tables byte-identical to `readfree4`.
Row 156's train-walk change under `nextfirst` came from the missed stops.

| panel | s1 readfree4 | s1 readfree4,nextvalue | s1 in-order nextvalue | s2 readfree4 | s2 readfree4,nextvalue | s2 in-order nextvalue |
|---|---|---|---|---|---|---|
| m2-reply512 | 510 | 510 | 468 | 512 | 512 | 468 |
| blind same | 512 | 512 | 468 | 510 | **512** | 468 |
| blind s | 199 | 199 | 196 | 197 | **199** | 193 |
| blind q / qs | 76 / 11 | 76 / 11 | 76 / 11 | 60 / 9 | 60 / 9 | 60 / 9 |
| blind stated | 512 | 512 | 468 | 510 | **512** | 468 |
| third same | 512 | 512 | 468 | 512 | 512 | 468 |
| third s | 382 | 382 | 379 | 382 | 382 | 376 |
| third q / qs | 16 / 1 | 16 / 1 | 16 / 1 | 16 / 1 | 16 / 1 | 16 / 1 |
| third stated | 512 | 512 | 468 | 512 | 512 | 468 |
| swapped, untold | 0 | 0 | 0 | 0 | 0 | 0 |

The in-order `nextvalue` readers hold 495101 rows (seed 1, files
338a8449a788) and 489417 (seed 2, 6d01a5193dfa).

On seed 2 the order-free `nextvalue` reader now gives the in-order
counts of row 154 on every panel: 512, 512, 199, 512.

Guesses:

1. Checks unchanged: held.
2. GPU equals host: held.
3. Seed 2 recovers 512, 199, 512: held.
4. Seed 1 at least 510 on m2-reply512: held (510).
5. No order-free fall over 5: held (no fall).
6. The in-order reader keeps its counts: failed (468).

Reading. On the order-free reader the rule does what row 155 asked:
where a shared row's pointer names the other prompt's value, the
next-token read names the right one, and nowhere else does the read
change. The in-order reader is a different case: its train walk changes.
Seed 2 holds 489417 rows against in-order `n2rf1`'s 497115. Seed 1 holds
495101 against row 153's in-order `carryheld` 503597, which on seed 2
equals `n2rf1`'s count. And it loses 44 replies on the same-wording panels. Why it loses them is not known; a
trace of the seed-1 in-order `nextvalue` reader on m2-reply512 against
in-order `n2rf1` would show where.

## Where the in-order next-value reader loses replies: plan and expectations (2026-11-27)

After the owner's "Trace in-order losses". Written and committed before
any trace on wick.

Negatives first:

- This is a trace, not a fix. Nothing is trained.
- Seed 1 only, on m2-reply512 (512 to 468) and blind s (199 to 196).
- The in-order train walk changed under `nextvalue` (row 158: about 8500
  fewer held rows), so the two readers' tables differ. The trace can split
  the losses two ways:
  - The departing slot is `next` and a read pointer in the same row names
    the wanted id: the read rule threw away a right pointer.
  - The departing slot is anything else: the rows differ.
- It cannot say why the walk wrote different rows.
- Development panels read many times, same-lab work, no bar.

Plan, wick host, a new folder `runs/c447/nvlost1`, `conjunction-probe-v116`
as built (no build). This is row 157's method and programs unchanged
(`settled1.jq`, `settled1-ctl.jq`, `nflost1.jq`), with the in-order
`n2rf1` reader (`runs/c447/stop1/n2rf1.uorrdr`, 813187f374b3) as the
reference:

- Host `slot-trace` of the reference and of the in-order `nextvalue`
  reader (`runs/c447/nv1/s1-n2rf1-nextvalue.uorrdr`, 338a8449a788).
- The cross-table and by-slot tally.
- The reference traced again at the place most losses depart.
- The first twelve lost replies a panel, listed by prompt.

Expectations, my guesses:

1. The trace's exact counts equal the GPU read: 512 and 468, 199 and 196
   (9 in 10).
2. Nothing is gained (6 in 10).
3. Over half the losses depart by the next-token slot over a read pointer
   naming the wanted id: the read, not the rows (5 in 10).
4. Those losses are values, not ends: the wanted id is not the end (8 in
   10, since the end is kept).
5. The losses on m2-reply512 are the 44 replies of one shape: the same
   place and copied run for most of them (4 in 10).

### Result (2026-11-27)

wick host, `conjunction-probe-v116` as built, `runs/c447/nvlost1`. No
build, no train, no GPU.

Negatives first:

- **Every in-order loss is the read rule throwing away a right pointer,
  in one shape.** On m2-reply512 (44 lost) and blind s (3 lost), each lost
  reply departs at place 2, after one named id and one copied id (copied
  `01`). The reply's own row ranks first a pointer naming the wanted id 315,
  and a token slot also names 315. The row's next-token slot names 960, the
  id after the copied one in the prompt. `nextvalue` takes 960. The wanted id
  is not the end, so keeping the end does not reach these replies.
- The changed in-order train walk (row 158) is not where these replies are
  lost. The departing row is the reply's own, read on 6 rows, and the right
  pointer is in it.
- It is not shown why the order-free reader does not lose the same replies.
- Seed 1 only, two panels, development panels read many times, same-lab
  work, no bar.

| | m2-reply512 | blind s |
|---|---|---|
| trace exact, in-order `n2rf1` / `nextvalue` (equals GPU) | 512 / 468 | 199 / 196 |
| lost / gained | 44 / 0 | 3 / 0 |
| lost at place 2 by the next-token slot, own row | 44 | 3 |
| ... where the first-ranked naming slot is a pointer naming the wanted id | 44 | 3 |
| wanted 315, named 960 (all listed) | 12 of 12 listed | 3 of 3 |
| row's read slots: a pointer and a token slot naming the wanted id, next naming 960 | 44 (42 with two pointers naming nothing, 2 with three naming it) | 3 |

Retraced at place 2, the in-order reader names 315 there by that pointer
in all 44 and all 3, with the same copied run.

For contrast, row 155's seed-2 losses (the case `nextvalue` was written
for) were read again from `runs/c447/s2lost1`. There the first-ranked
pointer names the wrong id. The next-token slot (rank 1) and the copy slot
(rank 2) both name the wanted id, and no read token slot agrees with the
pointer.

Guesses:

1. The trace equals the GPU read: held.
2. Nothing gained: held.
3. Over half by the next-token slot over a right pointer: held (all).
4. Values, not ends: held.
5. One shape: held (place 2, copied `01`, 315 wanted and 960 named on
   every listed reply).

Reading. Two differences between these traces could tell the rule where to
act, and neither is tested:

- Give way only where a read copy slot names the same id as the next-token
  read (true in row 155, absent here).
- Do not give way where a read token slot names the pointer's id (true
  here, absent in row 155).

Each is fitted to the same two traces on development panels.

## A pointer a token slot agrees with keeps its answer (plan, 2026-11-27)

The owner's "Test token rule", after row 159. Row 159 found that every
reply the in-order `nextvalue` reader loses is lost in one way: a
first-ranked pointer naming the wanted id gives way to the next-token read,
although a token slot in the same row names the same id. Row 155's seed-2
losses, which `nextvalue` was written for, have no token slot agreeing with
the wrong pointer.

The rule. A new read choice `Reads::next_keeps_token` (saved bit 11; device
read word bit 2). Under `next_first`, a pointer also keeps its answer where
a slot read in the same row (right at least `least` times) is a token slot
naming the pointer's id. Host `HeldRow::read` and device `row_answer` change
together. The choice word `nexttoken` sets `next_first`, `next_keeps_end` and
`next_keeps_token`, so it is `nextvalue` plus this rule. A new host test pins
it, with a negative gate: the test must fail with the rule set aside.

Run (wick 4090, `conjunction-probe-v117`, `runs/c447/nt1`), the same as row
158 (`nv1`):
- build; run the crate's CUDA `conjunction::` tests; host checks of readfree4
  on both seeds;
- on each seed, two arms, readfree4,nexttoken and in-order nexttoken. Each is
  a host reader-save, a GPU train checked against it, and a GPU read of the
  GPU-written file on the fifteen panels.

The comparison is against row 158's `nextvalue` readers and row 153's
in-order `n2rf1` readers. Development panels, no bar.

Guesses, written before the run:
1. GPU train equals the host save on all four arms, the same twice, and the
   GPU and host reads agree on every panel.
2. The order-free arms read the same counts as `nextvalue` on every panel on
   both seeds, so row 155's case keeps its gain (seed 2: m2-reply512, blind
   same and stated 512, blind s 199).
3. The seed-1 in-order arm recovers row 159's losses: m2-reply512, blind
   same and stated 512, blind s at least 199.
4. Seed 2 in-order recovers the same way (from 468 to 512 on same/stated).
5. q and qs do not move on any arm.

A miss on 3 or 4 would mean the changed in-order train walk, not only the
read, matters. A miss on 2 would mean a token slot agrees with a wrong
pointer elsewhere.

### Result (2026-11-27)

wick 4090, `conjunction-probe-v117` (source `4ad4943f5c68`), `runs/c447/nt1`.
Development panels, no bar.

Negatives first:

- **`nexttoken` reads no panel higher than the best reader already had.**
  - The in-order `nexttoken` tables are byte-identical to the in-order
    `n2rf1` tables on both seeds. Only 33 bytes differ: the choice byte at
    offset 66 and the 32-byte digest.
  - Its counts equal `n2rf1`'s on all fifteen panels on both seeds.
  - What the rule does is undo row 158's in-order cost. It adds no reply
    over the reader that `nextvalue` was meant to improve on.
- Equal counts are not shown to be the same replies prompt by prompt. Only
  the counts and the table bytes are compared.
- The seed-1 order-free reader still reads 510 on m2-reply512, as under
  `nextvalue` and readfree4.
- Two seeds; development panels read many times; same-lab work.

| reader | m2-reply512 | blind same | blind s | stated (blind, third) | third s | q (blind, third) | qs (blind, third) |
|---|---|---|---|---|---|---|---|
| seed 1 readfree4,`nexttoken` (d574b4b52081) | 510 | 512 | 199 | 512, 512 | 382 | 76, 16 | 11, 1 |
| seed 1 in-order `nexttoken` (d246b8c5a89a) | 512 | 512 | 199 | 512, 512 | 382 | 76, 16 | 11, 1 |
| seed 1 in-order `nextvalue` (row 158) | 468 | 468 | 196 | 468, 468 | 379 | 76, 16 | 11, 1 |
| seed 1 in-order `n2rf1` | 512 | 512 | 199 | 512, 512 | 382 | 76, 16 | 11, 1 |
| seed 2 readfree4,`nexttoken` (b88bb532269e) | 512 | 512 | 199 | 512, 512 | 382 | 60, 16 | 9, 1 |
| seed 2 in-order `nexttoken` (6fc960f9b083) | 512 | 512 | 199 | 512, 512 | 382 | 60, 16 | 9, 1 |
| seed 2 in-order `nextvalue` (row 158) | 468 | 468 | 193 | 468, 468 | 376 | 60, 16 | 9, 1 |
| seed 2 in-order `n2rf1` | 512 | 512 | 199 | 512, 512 | 382 | 60, 16 | 9, 1 |

Swapped and untold read 0 on every arm, as the controls should.

Checks:
- On all four arms, the GPU train equals the host save and is the same
  twice. The order-free control equals the file.
- The GPU and host reads agree on every panel.
- Host checks reproduce readfree4 on both seeds (1bb90b8679fc,
  41f976f155a7) and seed-1 readfree4,`nextvalue` (e99852bdeb13). The new
  bit leaves the old choices' files unchanged.
- In-order training holds 503597 rows on seed 1 and 497115 on seed 2, the
  `n2rf1` counts, against row 158's 495101 and 489417.
- The order-free `nexttoken` tables are byte-identical to `nextvalue`'s
  (33 bytes differ), and the order-free counts equal `nextvalue`'s on all
  fifteen panels on both seeds. Row 155's seed-2 gain stays.
- The crate's CUDA `conjunction::` tests passed (104). With the rule set
  aside, the new host test fails (8 for 5).

Guesses:

1. GPU equals host, same twice, reads agree: held.
2. Order-free counts equal `nextvalue`'s: held.
3. Seed-1 in-order recovers to 512 on same/stated, 199 on blind s: held.
4. Seed 2 the same: held.
5. q and qs do not move: held.

Reading:
- A pointer that a trusted token slot agrees with is never overruled by the
  next-token read. With that rule, both readers keep everything `nextvalue`
  gained, and the in-order reader loses nothing.
- One choice word now gives each reader its best count yet on both seeds.
- No panel goes past what the in-order `n2rf1` reader already read. So this
  closes the next-first line as a repair, not as a gain.

## Where the readers miss blind s: plan and expectations (2026-11-27)

After the owner's "Trace blind s". Written and committed before any trace
on wick.

Every reader so far reads 199 of 512 on blind s. Blind s is blind same
with the other hand's statements. The two panels hold the same 512
replies in the same order (checked: every reference is equal by index).
So blind same, which every reader gets whole, is the control: the same
reply in the grammar's wording.

Negatives first:

- This is a trace, not a fix. Nothing is trained or built.
- It says where each missed reply leaves the reference, which slot named
  the wrong id there, and what the row held. It does not say why the train
  wrote those rows.
- Row 134 traced blind s with an older reader (`rf1`). It found the home
  replies read no held row at the fourth id and the job replies read one.
  The current readers are not traced on blind s by group.
- Development panels read many times, same-lab work, no bar. Ids and counts
  only; no prompt text leaves wick.

Plan, wick host, a new folder `runs/c447/bslost1`,
`conjunction-probe-v117` as built (no build).

Readers:
- seed 1 in-order `n2rf1` (`runs/c447/stop1/n2rf1.uorrdr`, 813187f374b3);
- seed 1 in-order `nexttoken` (`runs/c447/nt1/s1-n2rf1-nexttoken.uorrdr`,
  d246b8c5a89a);
- seed 2 in-order `n2rf1` (`runs/c447/seed2/n2rf1.uorrdr`, 87d0f929e5ec).

Steps:
1. Host `slot-trace` of each reader on blind s and blind same.
2. Row 146's cross-table (`settled1.jq`, unchanged), seed-1 `n2rf1` as the
   reference. This compares the three readers' blind-s replies prompt by
   prompt, which row 160 did not.
3. A new tally `bslost1.jq` (below) over the replies each reader misses on
   blind s. It splits them by the panel id's parts (home or job, forward or
   reverse statements, question form). Then by where they depart, the slot
   and row that named the wrong id, and whether any slot or another row
   names the wanted id. It also asks whether the answering row's pointers
   find their anchor token in the prompt at all.
4. Each reader traced again on blind same with the control place set to the
   place most blind-s misses depart at. `bslost1-ctl.jq` (below) reads,
   for the misses departing there, which slot names the right id in the
   grammar's wording.

```jq
# claude-447: the replies the reader (input) misses on blind s, split by the panel id ($p) parts.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
def top(n): to_entries | sort_by(-.value) | .[0:n] | from_entries;
[range(0; (.trace|length)) as $i | {i: $i, t: .trace[$i], g: ($p[0][$i].id | split("-"))}] as $r
| ($r | map(select(.t.outcome != "exact"))) as $m
| {prompts: ($r|length), exact: ($r|map(select(.t.outcome=="exact"))|length),
   exact_by_group: ($r|map(select(.t.outcome=="exact"))|tally(.g[-1])),
   missed_by_group: ($m|tally(.g[-1])),
   missed_by_order: ($m|tally("\(.g[-1]) \(.g[-2])")),
   missed_by_question: ($m|tally("\(.g[-1]) \(.g[-3])")),
   missed_by_length: ($m|tally("\(.g[-1]) \(.g[2])")),
   outcome: ($m|tally("\(.g[-1]) \(.t.outcome)")),
   place: ($m|tally("\(.g[-1]) \(.t.place)")|top(10)),
   place_slot_row: ($m|tally("\(.g[-1]) \(.t.place) \(.t.by_slot) \(.t.by_row)")|top(12)),
   rows_read_zero: ($m|tally("\(.g[-1]) \(.t.rows_read==0)")),
   empty_pass: ($m|tally("\(.g[-1]) \(.t.empty_pass)")),
   wanted_in_prompt: ($m|tally("\(.g[-1]) \(.t.it_stands_in_the_prompt)")),
   named_by_pointer_copy_next: ($m|tally("\(.g[-1]) \(.t.a_pointer_names_it) \(.t.copy_names_it) \(.t.next_names_it)")),
   wanted_in_answering_row: ($m|tally("\(.g[-1]) \(.t.in_the_answering_row != null)")),
   wanted_in_another_row: ($m|tally("\(.g[-1]) \(.t.in_another_row != null)")),
   wanted_is_end: ($m|tally("\(.g[-1]) \(.t.wanted==1)")), named_is_end: ($m|tally("\(.g[-1]) \(.t.named==1)")),
   answering_pointer_anchor_stands: ($m|tally("\(.g[-1]) " + ([.t.pointers_held[]? | select(.answering_row) | (.anchor.stands > 0)] | unique | map(tostring) | join(",")))),
   answering_read_pointer_names: ($m|tally("\(.g[-1]) " + ([.t.answering_row_slots[]? | select(.read and .kind=="pointer") | .names] | unique | join(",")))),
   row_read_slots: ($m|tally("\(.g[-1]) " + ([.t.answering_row_slots[]? | select(.read) | "\(.kind):\(.names)"] | sort | join(",")))|top(8)),
   rows_elsewhere: ($m|tally("\(.g[-1]) history \((.t.rows_elsewhere.same_history // 0) > 0) tail \((.t.rows_elsewhere.same_history_and_tail // 0) > 0) form \((.t.rows_elsewhere.same_history_tail_and_form // 0) > 0)")),
   copied: ($m|tally("\(.g[-1]) " + (.t.copied|map(tostring)|join("")))|top(8)),
   modal_place: ($m|map(.t.place)|group_by(.)|sort_by(-length)|(.[0][0] // null)),
   missed_prompt_indexes: ($m|map(.i))}
```

```jq
# claude-447: for the blind-s misses (input) departing at place $P, which slot names the right id on blind same ($c, traced with that control place).
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($c[0].trace) as $k | ($P|tonumber) as $q
| [range(0; (.trace|length)) as $i | select(.trace[$i].outcome != "exact" and .trace[$i].place == $q) | {s: .trace[$i], k: $k[$i], g: ($p[0][$i].id | split("-"))}]
| {place: $q, missed_there: length, same_right_by: tally("\(.g[-1]) \(.k.control_by_slot)"),
   pair: tally("\(.g[-1]) same \(.k.control_by_slot), s \(.s.by_slot)"),
   same_copied_equals_s: tally("\(.g[-1]) \(.k.control_copied == .s.copied)")}
```

Expectations, my guesses:

1. The trace's exact counts equal the GPU read's: 199 on blind s and 512 on
   blind same, all three readers (9 in 10).
2. The three readers get the same 199 blind-s replies exact (7 in 10).
3. Every job reply is missed, and the 199 exact are all home replies, so
   57 home and 256 job are missed (6 in 10).
4. At least seven in ten misses depart at one place, the fourth id
   (place 3) (6 in 10).
5. In most job misses the wanted id stands in the prompt but no read slot
   of the answering row names it. Its pointers name nothing, because their
   anchor token does not stand in the reworded prompt (5 in 10).
6. In most home misses no held row is read at the departing place (5 in
   10).
7. On blind same, at that place, a pointer names the right id for most of
   the job misses (5 in 10).

If guess 1 fails for a reader on a panel, nothing from that trace is
quoted.

### Result (2026-11-27)

Plan `308c4fbc902a`. wick host, `conjunction-probe-v117` as built,
`runs/c447/bslost1`. No build, no train, no GPU. Development panels, no bar.

Negatives first:

- **Every job reply is missed, and every miss is at the first value id.**
  The 199 exact replies are all home replies. The 313 misses are 57 home
  and 256 job. All 313 depart at place 3, the fourth id of the reply and
  the first id of the value, on all three readers.
- **The miss is not a missing row.** Each miss reads 12 held rows, and the
  reply's own row answers or the ladder does. The wanted id stands in the
  prompt every time. But no slot of the answering row names it, and no
  other row read names it either.
- **The slots that carry the value in the grammar's wording find nothing
  here.** On blind same, at that place, the job value comes from the copy
  slot and the home value from the next-token slot. On blind s the copy and
  next-token slots of the answering row name nothing in every miss.
  - The trace's `copy_names_it` and `next_names_it` are false for all 313:
    no copy or next-token read TRAIN could write there names the wanted id.
  - Only a pointer could: TRAIN's pointer search finds one for 47 home and
    58 job misses. No held row holds such a pointer.
- Why the copy and next-token reads miss in the other hand's wording is not
  read here. That needs the prompt text, which stays on wick and was not
  printed.
- Development panels read many times, same-lab work, no bar.

Check first: the trace's exact count equals the GPU read's for all six
(blind s 199, blind same 512, on seed-1 `n2rf1`, seed-1 `nexttoken` and
seed-2 `n2rf1`).

The three readers by prompt on blind s, seed-1 `n2rf1` as the reference:

| reader | exact in both | lost | gained | missed by both | missed at the same place with the same id |
|---|---|---|---|---|---|
| seed-1 in-order `nexttoken` | 199 | 0 | 0 | 313 | 313 |
| seed-2 in-order `n2rf1` | 199 | 0 | 0 | 313 | 45 |

The seed-1 `n2rf1` and `nexttoken` traces are byte-identical files on both
panels (blind s 53a61070c9b8, blind same 93415c537900). Row 160 compared
only counts; on these two panels the replies are the same, prompt by
prompt.

The misses, seed 1 (`n2rf1` and `nexttoken` alike), with seed 2 where it
differs:

| | home | job |
|---|---|---|
| exact | 199 | 0 |
| missed | 57 | 256 |
| missed, forward / reverse statements | 29 / 28 | 128 / 128 |
| missed per question form (q0 to q5) | 7 to 11 each | 40 to 44 each |
| depart at place 3 (the first value id) | 57 | 256 |
| answered there by: own row's token slot / ladder / own row's pointer | 32 / 25 / 0 (seed 2: 39 / 18 / 0) | 144 / 67 / 45 (seed 2: 211 / 0 / 45) |
| wanted id stands in the prompt | 57 | 256 |
| wanted id named by any slot of a row read | 0 | 0 |
| a pointer TRAIN could write there names it | 47 | 58 |
| a copy or next-token read could name it | 0 | 0 |
| answering row's read pointers all name nothing | 32 | 144 |
| ... and no answering-row pointer's anchor stands in the prompt | 26 | 144 |
| a read pointer names the wrong id (its anchor stands) | 0 | 45 |
| held rows read at the place | 12 in every miss | 12 in every miss |

In every miss the answering row reads a token slot naming the id the reply
went with. Its copy slot, and its next-token slot where it has one, name
nothing.

Control, blind same traced with the control place at 3 (exact 512): which
slot names the right id there for the replies blind s misses.

| | home | job |
|---|---|---|
| seed 1: next / copy / pointer | 57 / 0 / 0 | 2 / 238 / 16 |
| seed 2: next / copy / pointer | 57 / 0 / 0 | 44 / 196 / 16 |
| copied run up to place 3 equal on both panels (seed 1) | 0 of 57 | 212 of 256 |

For comparison, row 134 counted on blind s that the token after the latest
earlier stand of the reply's third id is the wanted id on 199 home rows and
0 job rows. The readers' exact replies are 199 home and 0 job. The counts
agree; the two sets were not compared prompt by prompt.

Guesses:

1. The trace equals the GPU read for all six: held.
2. The three readers get the same 199 exact: held (and the same 313
   missed).
3. Every job reply missed, all 199 exact are home: held.
4. Seven in ten depart at place 3: held (all 313).
5. In most job misses the wanted id stands in the prompt, no read slot
   names it, and the pointers name nothing because their anchor does not
   stand: held narrowly. The wanted id stands and no read slot names it in
   all 256. But the pointers name nothing for want of an anchor in 144;
   45 have a wrong pointer whose anchor stands, and 67 read no row slot.
6. Most home misses read no held row: failed. Every miss reads 12 rows;
   32 home misses are answered by a token slot and 25 by the ladder.
7. On blind same a pointer names the right job id at that place: failed.
   The copy slot does (238 of 256 on seed 1, 196 on seed 2).

Reading:
- In the grammar's wording the first value id is carried by the copy slot
  (job) or the next-token slot (home). Both read from where the reply's
  previous ids stand in the prompt.
- In the other hand's wording, neither can reach the value for any missed
  reply. A token slot fills in, naming a value TRAIN saw there.
- So blind s is a reach problem, not a row problem. The rows exist and are
  read. What fails is the read slots that point back into the prompt.
- A pointer could reach the value in 105 of 313, and only for those would a
  new held pointer help. The other 208 have no read of the kinds TRAIN
  writes that names the value at that place.

## Why the copy and next-token reads miss on blind s: plan and expectations (2026-11-27)

After the owner's "Trace reach", following row 161. Written and committed
before any count on wick.

What the two reads do at a place (`Entry::name`, `conjunction.rs`):
- **Copy.** It takes the reply's last two ids so far, finds the latest
  earlier place where that pair stands, and names the token after it. At
  place 3 the pair is the reply's second and third ids.
- **Next-token.** It names the token after the place the previous id was
  read from. It names nothing when the previous id was not read from the
  prompt.

The trace's `wanted` at place 3 equals the panel reference's fourth id in
all 313 misses (checked). So the reads can be counted from the panel's ids
alone.

Negatives first:

- This is a count over the panels' token ids. Nothing is read, trained or
  built. It says whether the ids the reads look for stand in the prompt,
  and what follows them. It does not say which words those are: no text is
  printed.
- The next-token read follows where the previous id was read from. The
  count uses the latest stand of the reply's third id instead, which is row
  134's measure and an approximation of that read.
- The search runs over the whole prompt. The read starts at the window's
  floor; the prompts here are shorter than the context (192), so I take
  that to be the same, but I have not checked it.
- Development panels read many times, same-lab work, no bar.

Plan, wick host, a new folder `runs/c447/reach1`, jq only. Panels blind s
and blind same; prompt sets from row 161's seed-1 tally (`runs/c447/bslost1/blind-s.s1.tally.json`):
the 313 blind-s misses, and the 199 exact as a contrast. A new program
`reach1.jq` (below), run on each panel for each set.

```jq
# claude-447: what the copy and next-token reads find at reference place 3 for the prompts $ix of one panel (input). Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
. as $panel
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start | (($t|length) - 1) as $last
   | $row.reference as $r
   | ([range(1; $last) as $j | select($t[$j-1]==$r[1] and $t[$j]==$r[2]) | $j] | last) as $pair
   | ([range(0; $last) as $j | select($t[$j]==$r[2]) | $j] | last) as $third
   | ([range(0; $start) as $j | select($t[$j]==$r[3]) | $j] | last) as $value
   | {g: ($row.id|split("-")|.[-1]),
      pair_in_prompt: ($pair != null and $pair < $start),
      copy_names: (if $pair == null then "nothing" elif $t[$pair+1]==$r[3] then "the wanted id" else "another id" end),
      third_in_prompt: ([range(0;$start) as $j | select($t[$j]==$r[2])] | length > 0),
      after_third: (if $third == null then "nothing" elif ($third+1) >= $start then "past the prompt" elif $t[$third+1]==$r[3] then "the wanted id" else "another id" end),
      second_in_prompt: ([range(0;$start) as $j | select($t[$j]==$r[1])] | length > 0),
      before_value: (if $value == null or $value == 0 then "none" elif $t[$value-1]==$r[2] then "the third id" elif $t[$value-1]==$r[1] then "the second id" elif $t[$value-1]==$r[0] then "the first id" else "another id" end),
      pair_before_value: (if $value == null or $value < 2 then false else ($t[$value-2]==$r[1] and $t[$value-1]==$r[2]) end)}]
| {prompts: length, by_group: tally(.g),
   copy_pair_in_prompt: tally("\(.g) \(.pair_in_prompt)"),
   copy_names: tally("\(.g) \(.copy_names)"),
   third_id_in_prompt: tally("\(.g) \(.third_in_prompt)"),
   after_latest_third_id: tally("\(.g) \(.after_third)"),
   second_id_in_prompt: tally("\(.g) \(.second_in_prompt)"),
   before_latest_value: tally("\(.g) \(.before_value)"),
   pair_right_before_value: tally("\(.g) \(.pair_before_value)")}
```

Expectations, my guesses:

1. Blind same, the 313: the copy names the wanted id for at least 238 job
   prompts, and the token after the third id's latest stand is the wanted
   id for all 57 home prompts (8 in 10).
2. Blind s, job misses: the reply's second and third ids do not stand as a
   pair anywhere in the prompt in at least nine in ten (6 in 10).
3. Blind s, home misses: the token after the third id's latest stand is not
   the wanted id in all 57; and for the 199 exact home prompts it is (9 in
   10).
4. Blind s, the 313: the token before the value's latest stand in the
   prompt is none of the reply's first three ids in most of them (6 in 10).

If guess 1 fails, the count does not measure what the reads do, and
nothing else is quoted.

### Result (2026-11-27)

Plan `d5dfde1dc9db`. wick host, jq only. The planned folder name
`runs/c447/reach1` was already taken by a 25 November run. The script's
guard stopped before writing anything, so the count ran in
`runs/c447/bsreach1` with the program unchanged.

Negatives first:

- **In the other hand's statements the value never follows the reply's
  third id.**
  - On blind s, for all 313 misses, the token before the value's latest
    stand in the prompt is none of the reply's first three ids.
  - On blind same, the reply's third id stands right before the value
    in 280 of the 313 (226 job, 54 home).
- **The copy read has nothing to find.** The reply's second and third ids
  never stand as a pair in a blind-s prompt for any of the 313. On blind
  same they do in 297, and the copy then names the value in all 297.
- **The next-token read has nothing to follow for home.** In all 57 home
  misses the reply's third id does not stand in the prompt at all. In the
  199 home replies blind s gets right it does, and the token after its
  latest stand is the value in all 199.
- For job misses the third id stands in 121 prompts, but another id follows
  it every time. It does not stand in the other 135.
- Which words these are is not read: no text is printed. The count uses the
  third id's latest stand for the next-token read, an approximation.
- Development panels, same-lab work, no bar.

| | blind same: 313 blind-s misses | blind s: 313 misses | blind s: 199 exact (home) |
|---|---|---|---|
| reply's 2nd and 3rd ids stand as a pair in the prompt | 297 (job 240, home 57) | 0 | 28 |
| the copy names the value | 297 | 0 | 28 |
| reply's 3rd id stands in the prompt | 303 (job 246, home 57) | 121 (job 121, home 0) | 199 |
| token after its latest stand is the value | 219 (job 162, home 57) | 0 | 199 |
| the 3rd id stands right before the value | 280 (job 226, home 54) | 0 | 187 |

Added after the plan (ids only, nothing printed but counts): within each
group the reply's third id is one id (one for home, one for job) on both
panels. Before the value, the prompts put 4 distinct ids for home on
both panels, and 7 (blind same) or 8 (blind s) for job.

Guesses:

1. Blind same, copy names the value for at least 238 job prompts (240) and
   the token after the third id is the value for all 57 home: held. The
   count measures what the reads do.
2. Blind s job misses, the pair stands nowhere in nine in ten: held (256 of
   256).
3. Blind s home: after the third id is never the value in the 57 misses and
   always in the 199 exact: held (in the 57 the third id does not stand).
4. Blind s, before the value is none of the reply's first three ids in
   most: held (all 313).

Reading:
- Each group's reply opens with a fixed frame from the grammar's question,
  and the frame's last id is one id. The copy and next-token reads find the
  value only where the statement puts that frame word right before it.
- The other hand wrote statements that put other words there. So in 313
  prompts the frame word is either missing or followed by something else,
  and neither read can reach the value.
- These two reads are tied to the grammar's surface wording. The rows are
  fine; to reach the value, a read would have to find it by something
  other than the word before it.

## A read that finds the value by its trunk class: plan and expectations (2026-11-27)

After the owner's "Plan the read", following row 162. Written and committed
before any count on wick.

The idea. A pointer anchors on a question token (the name asked about),
finds that token's latest earlier stand in the prompt, and reads a fixed
number of places ahead, bound to the word before the value. Both the
distance and the word come from the grammar's wording.

The new read, a **class pointer**, keeps the anchor and the stand, but
drops the distance and the word. It reads the first token after the stand,
within a reach, whose trunk class equals the class the slot holds. The
class is read from the trunk key the reader is built beside:
- the key gives every token a root in each of 4 blocks (16 roots a block);
- a class is the token's roots in one block or in two blocks.

TRAIN would write the slot at an output error, as it writes pointers now.
The slot is the question token's place, the blocks, and the target's roots
in those blocks. It is integer table lookups only (D85). Train and serve
read it with the same operator.

What the key allows (counted on wick, from `data/seed1-trunk-key.json`
alone, before this plan):
- 4096 tokens have 4008 distinct root rows, so all four blocks together
  are nearly the token itself, and no use as a class.
- One block has 16 classes. Two blocks have 256, or 85 for blocks 1 and 2.
  These are the classes counted.

Negatives first:

- **Step 1 is a count over ids, not a read.** Nothing is trained or built
  for it.
  - It says whether a class pointer could reach the value at reference
    place 3, the place every blind-s miss departs at.
  - It does not say what TRAIN would hold, or how the slot would rank
    against the token slots that answer there now.
- **The trunk roots were not made to class values.** The count asks whether
  they happen to separate the value from the other hand's words between
  the name and the value. If they do not, the read can still be planned
  over the reader's own class codes (its writer cells), which this count
  does not test.
- **The stand is found by token equality.** The readers compare stands as
  their stand key codes them. The count uses token ids, as row 162 did.
- **A reply's later value ids are not counted.** After the first value id is
  read from the prompt, the next-token read can go on from that place.
  Whether it does on blind s is not counted here.
- Development panels read many times, same-lab work, no bar. Ids and counts
  only; no prompt text leaves wick.

Plan, step 1. wick host, a new folder `runs/c447/kinreach1` (checked free),
jq only:
- Panels: blind s and blind same.
- Prompt sets: row 162's sets, `runs/c447/bsreach1/{missed,exact}.json`
  (the 313 blind-s misses and the 199 exact).
- Key: `data/seed1-trunk-key.json`, the key both seeds' readers are built
  beside.

For each prompt:
- The reference place is 3, and the wanted id is the reference's fourth id.
- For each question token from 1 to 16 places before the reply, find its
  latest earlier stand.
- For each of the ten classes, take the first token after the stand, within
  16 places and before the question token, whose class equals the wanted
  id's. The read is right if that token is the wanted id.
- The mirror, the nearest such token before the stand, is counted too, for
  statements that put the value before the name.

A second program, `kinbest1.jq`, picks for each group (home, job) the three
reads right on most of the 313 on blind same. Blind same is the grammar's
wording, which TRAIN's rows were written in. It then counts how many
prompts of the group those reads reach on blind s.

```jq
# claude-447: whether a pointer bound to the value's trunk class ($key roots, one or two blocks) reaches reference place 3, from the latest stand of a question token, for the prompts $ix of one panel (input). Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach
| def cls($tok; $c): [$c[] as $b | ($roots[$tok] // $roots[0])[$b]];
  def classes: [[0],[1],[2],[3],[0,1],[0,2],[0,3],[1,2],[1,3],[2,3]];
  . as $panel
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w
   | {i: $i, g: ($row.id|split("-")|.[-1]),
      hits: [range(0; 16) as $b | ($start - 1 - $b) as $a | select($a >= 1)
             | ([range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] | last) as $s
             | select($s != null)
             | classes[] as $c | cls($w; $c) as $wc
             | ([range($s+1; ([$s+1+$reach, $a] | min)) as $k | select(cls($t[$k]; $c) == $wc) | $k] | first) as $f
             | ([range(([$s-$reach, 0] | max); $s) as $k | select(cls($t[$k]; $c) == $wc) | $k] | last) as $l
             | {b: $b, c: ($c|map(tostring)|join("")),
                fwd: ($f != null and $t[$f] == $w), back: ($l != null and $t[$l] == $w)}]}]
| map({i, g, right: ([.hits[] | select(.fwd) | "\(.b) \(.c) ahead"] + [.hits[] | select(.back) | "\(.b) \(.c) behind"])})
| {prompts: length, by_group: tally(.g),
   any_read: tally("\(.g) \((.right|length) > 0)"),
   any_ahead: tally("\(.g) \(any(.right[]; endswith("ahead")))"),
   any_behind: tally("\(.g) \(any(.right[]; endswith("behind")))"),
   any_one_block: tally("\(.g) \(any(.right[]; (split(" ")[1]|length) == 1))"),
   any_two_blocks: tally("\(.g) \(any(.right[]; (split(" ")[1]|length) == 2))"),
   per_prompt: .}
```

```jq
# claude-447: per group, the three class reads right on most prompts of blind same ($c, kinreach1 output), and how many prompts of the input (kinreach1 output) they reach.
($c[0].per_prompt) as $same | .per_prompt as $s
| [($s | map(.g) | unique)[] as $g
   | ([$same[] | select(.g == $g) | .right[]] | group_by(.) | map({r: .[0], n: length}) | sort_by(-.n)) as $ranked
   | ($ranked[0].r) as $best | [$ranked[0:3][].r] as $top3
   | {group: $g, prompts: ([$s[] | select(.g == $g)] | length),
      reads_on_same: $ranked[0:3],
      best_reaches: ([$s[] | select(.g == $g and any(.right[]; . == $best))] | length),
      top3_reach: ([$s[] | select(.g == $g and any(.right[]; . as $r | $top3 | index([$r]) != null))] | length)}]
```

Runs: `kinreach1.jq` with `R=16` on each panel for each set (four
outputs). Then `kinbest1.jq` with `$c` = blind same's 313, on blind s's 313
and on blind s's 199.

Expectations, my guesses:

1. Control: on blind same, some class read reaches the value for at least
   nine in ten of the 313 (7 in 10). If this fails, the class pointer does
   not reach the value even in the grammar's wording. Nothing else is then
   quoted, and step 2 is not run.
2. On blind s, some class read reaches the value for at least 200 of the
   313 (5 in 10).
3. On blind s, the three reads each group's blind-same prompts favour reach
   at least half of the 313: 157 or more (4 in 10).
4. Two-block classes reach more blind-s misses than one-block classes,
   because an in-between word shares a single root with the value more
   often (6 in 10).
5. For the 199 exact, the home group's favoured reads also reach the value
   in at least nine in ten (6 in 10).
6. The read ahead of the stand reaches more than the read behind it, on
   both panels (7 in 10).

What step 1 decides:
- **Guess 3 holds.** Step 2 builds the class pointer:
  - a new slot kind in `conjunction.rs`, read in `Entry::name` and written
    in `HeldRow::take` beside the pointers;
  - the reader format and its version;
  - unit tests, including one where a class pointer reads a value through
    reworded statements, and the replay oracle;
  - a pre-registration with a non-author FIT before the GPU train on wick
    (seed 1), then reads of blind s, blind same and the standing
    development panels, so a loss elsewhere shows.
- **Guess 3 fails but guess 2 holds.** The reach is there but no single
  read carries it. Step 2 is first a count of how TRAIN's three-slot limit
  and the ranking would hold several class reads.
- **Guess 2 fails.** The trunk roots do not class the value apart from the
  other hand's words. The next plan counts the same read over the reader's
  own class codes.

### Result (2026-11-27)

Plan `9fa257bdb4fa`. wick host, jq only, `runs/c447/kinreach1`, programs
as committed (`kinreach1.jq` d9619865beca, `kinbest1.jq` d04e6d863442). No
build, no train, no GPU. Development panels, no bar.

Negatives first:

- **The class reads the grammar's wording favours do not reach blind s.**
  On blind same, the reads right most often anchor on the question token 8
  places before the reply (home) or 11 places (job). On blind s, those
  reads reach the value in 4 of the 313 misses (home 4, job 0), and in 18
  of the 199 exact.
- **The favoured anchor is another wording word.** The question is the same
  on both panels: the anchor token is equal in all 313. But in the blind-s
  prompts it stands earlier in only 4 home and 18 job misses. On blind same
  it stands in 46 and 216.
- **`kinbest1.jq`'s "three reads" were one read.** Its top three per group
  were the same anchor with three block pairs, tied. So guess 3 tested one
  read, not three.
- **The read that reaches on both panels depends on statement order.** One
  class read, from the question token 3 places before the reply to the
  nearest value-class token behind that token's latest stand, reaches the
  value as often on blind s as on blind same (blind s: 32 home and 137 job
  of the 313, and 102 of the 199). But it reaches mostly one statement
  order: job forward 35 against reverse 102; home exact forward 79 against
  reverse 23.
- The stand is found by token equality, not the readers' stand key. Ids and
  counts only; no prompt text was printed.

The four sets (a "read" is a question token from 1 to 16 places before the
reply and a class of one or two blocks; "ahead" and "behind" are the
directions from that token's latest stand):

| | blind same, the 313 | blind s, the 313 | blind same, the 199 | blind s, the 199 |
|---|---|---|---|---|
| some class read reaches the value | 306 (home 50, job 256) | 259 (home 49, job 210) | 178 | 142 |
| ... reading ahead | 302 | 201 | 172 | 104 |
| ... reading behind | 205 | 198 | 132 | 116 |
| ... with a one-block class | 305 | 250 | 177 | 134 |
| ... with a two-block class | 306 | 259 | 178 | 142 |
| blind same's favoured read (home 8 ahead, job 11 ahead) | 179 (home 41, job 138) | 4 (home 4, job 0) | 148 | 18 |
| 3 places back, blocks 1 and 3, behind | 166 (home 32, job 134) | 169 (home 32, job 137) | 102 | 102 |

Added after the plan (ids only, from the same outputs and the panels'
ids):
- On blind s, the anchors that reach most are 1 to 4 places before the
  reply (job: 3 and 4 reach 137 each; home: 3 and 4 reach 32 each). On
  blind same, 8 and 11 lead and 3 and 4 follow close (job 134).
- The anchor at 8 (home) and 11 (job) stands earlier in the prompt in 46
  home and 216 job misses on blind same, and in 4 and 18 on blind s.
- The "3 places back, blocks 1 and 3, behind" read by statement order
  (forward / reverse):

  | | home forward | home reverse | job forward | job reverse |
  |---|---|---|---|---|
  | the 313, blind same | 23 / 29 | 9 / 28 | 32 / 128 | 102 / 128 |
  | the 313, blind s | 23 / 29 | 9 / 28 | 35 / 128 | 102 / 128 |
  | the 199, either panel | 79 / 99 | 23 / 100 | | |

Guesses:

1. Control, some class read reaches at least nine in ten of the 313 on
   blind same: held (306).
2. Some class read reaches at least 200 of the 313 on blind s: held (259).
3. The reads blind same favours reach at least 157 on blind s: failed (4).
4. Two-block classes reach more blind-s misses than one-block: held
   narrowly (259 against 250).
5. Home's favoured reads reach nine in ten of the 199 exact: failed (18).
6. Ahead reaches more than behind on both panels: held for the 313 (blind
   same 302 against 205, blind s 201 against 198). Failed for blind s's
   199 (104 against 116).

Reading:
- A read by the value's trunk class (two blocks of roots) can reach the
  first value id without the frame word. Some such read reaches 259 of the
  313 blind-s misses.
- The reads the grammar's wording favours anchor on a question word the
  grammar's statements repeat and the other hand's mostly do not. So a
  class pointer TRAIN would favour carries the same wording tie, one step
  removed.
- The read anchored near the end of the question, where the name sits by
  this count's evidence (not read as text), reaches equally on both panels.
  But it takes the name's latest stand, so it reaches mostly one statement
  order.
- By the plan's rule (guess 3 failed, guess 2 held), the build is not run.
  The next step is a count, not a build, of a class read that:
  - is chosen per prompt over every stand of the anchor, not only the latest;
  - is ranked so a read from an anchor that stands on both panels leads.

## A class read over every stand, and how one read is picked: plan and expectations (2026-11-27)

After the owner's "Plan that count", following row 163. Written and
committed before any count on wick.

Row 163's class pointer took only the anchor's latest stand, so it reached
mostly one statement order. This count adds two reads that look at every
earlier stand of the anchor:
- **every ahead / every behind.** For each stand, take the first token of
  the value's class within 16 places in that direction. Of those, take the
  one nearest its stand (on a tie, the later stand).
- **every either.** The same over both directions at once (on a tie, the
  later stand, then ahead).

It keeps row 163's two latest-stand reads as the control.

It then asks how a reader would pick one read for a group (home or job).
Each rule picks from the reads right on blind same's 313, the grammar's
wording, which TRAIN's rows were written in:
- **most:** the read right most often. This is row 163's pick; there it
  anchored on a wording word.
- **near:** among reads right on at least half the group's prompts, the one
  whose anchor is nearest the reply (most right on a tie). It is a rule TRAIN
  could keep, since it needs nothing but the train's own counts.
- **both:** the read with the largest lesser count of blind same and blind
  s. It looks at blind s, so it is an upper bound on any rule, not a rule a
  reader could follow.

Negatives first:

- A count over ids, not a read. Nothing is trained or built.
- The stand is found by token equality, as in row 163.
- The rules pick on blind same's 313 misses, not on TRAIN's rows. Whether
  TRAIN's own counts favour the same read is not counted.
- "both" uses blind s to pick, so its reach on blind s is not a result a
  reader could get. It only says how much a perfect pick could reach.
- Development panels read many times, same-lab work, no bar. Ids and counts
  only.

Plan, wick host, jq only, a new folder `runs/c447/kinreach2`:
- Panels, prompt sets, and key as row 163.
- `kinreach2.jq` (below), with `R=16`, on each panel for each set. That is
  four outputs.
- `kinrank1.jq` (below), with `$c` = blind same's 313 and `$d` = blind s's
  313, applied to blind s's 313, blind s's 199 and blind same's 199.

```jq
# claude-447: class reads at reference place 3 from a question token's latest stand (latest) or from every stand (every: nearest in one direction; either: nearest on either side), for the prompts $ix of one panel (input). Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach
| def cls($tok; $c): [$c[] as $b | ($roots[$tok] // $roots[0])[$b]];
  def classes: [[0],[1],[2],[3],[0,1],[0,2],[0,3],[1,2],[1,3],[2,3]];
  . as $panel
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w | ($row.id|split("-")) as $id
   | {i: $i, g: $id[-1], o: $id[-2],
      right: [range(0; 16) as $b | ($start - 1 - $b) as $a | select($a >= 1)
        | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
        | select($stands | length > 0)
        | classes[] as $c | cls($w; $c) as $wc | ($c|map(tostring)|join("")) as $cn
        | [$stands[] as $s
           | ([range($s+1; ([$s+1+$reach, $a] | min)) as $k | select(cls($t[$k]; $c) == $wc) | $k] | first) as $f
           | ([range(([$s-$reach, 0] | max); $s) as $k | select(cls($t[$k]; $c) == $wc) | $k] | last) as $l
           | (if $f != null then {k: $f, d: ($f - $s), s: $s, dir: 0} else empty end),
             (if $l != null then {k: $l, d: ($s - $l), s: $s, dir: 1} else empty end)] as $cand
        | ($stands[-1]) as $latest
        | ([$cand[] | select(.s == $latest and .dir == 0)] | first) as $la
        | ([$cand[] | select(.s == $latest and .dir == 1)] | first) as $lb
        | ([$cand[] | select(.dir == 0)] | sort_by(.d, -.s) | first) as $ea
        | ([$cand[] | select(.dir == 1)] | sort_by(.d, -.s) | first) as $eb
        | ($cand | sort_by(.d, -.s, .dir) | first) as $ee
        | (if $la != null and $t[$la.k] == $w then "\($b) \($cn) latest ahead" else empty end),
          (if $lb != null and $t[$lb.k] == $w then "\($b) \($cn) latest behind" else empty end),
          (if $ea != null and $t[$ea.k] == $w then "\($b) \($cn) every ahead" else empty end),
          (if $eb != null and $t[$eb.k] == $w then "\($b) \($cn) every behind" else empty end),
          (if $ee != null and $t[$ee.k] == $w then "\($b) \($cn) every either" else empty end)]}]
| . as $pp
| {prompts: length, by_group: tally(.g),
   any_by_variant: ([["latest ahead", "latest behind", "every ahead", "every behind", "every either"][] as $v
      | {($v): ($pp | tally("\(.g) \(any(.right[]; endswith($v)))"))}] | add),
   per_prompt: $pp}
```

```jq
# claude-447: per group and read variant, one class read picked three ways from blind same's 313 ($c): most (right most often), near (nearest anchor right on at least half), both (largest lesser count of blind same and blind s, $d; an upper bound). How many input prompts each reaches, by statement order.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
def counts($pp; $g; $v): [$pp[] | select(.g == $g) | .right[] | select(endswith($v))] | group_by(.) | map({key: .[0], value: length}) | from_entries;
($c[0].per_prompt) as $same | ($d[0].per_prompt) as $sb | .per_prompt as $in
| [($in | map(.g) | unique)[] as $g
   | ([$same[] | select(.g == $g)] | length) as $n
   | ["latest ahead", "latest behind", "every ahead", "every behind", "every either"][] as $v
   | counts($same; $g; $v) as $cs | counts($sb; $g; $v) as $ds
   | ($cs | to_entries | sort_by(-.value, .key) | first | .key) as $most
   | ($cs | to_entries | map(select(.value * 2 >= $n)) | sort_by((.key | split(" ")[0] | tonumber), -.value) | first | .key) as $near
   | ($cs | to_entries | map(. + {low: ([.value, ($ds[.key] // 0)] | min)}) | sort_by(-.low, .key) | first | .key) as $both
   | {group: $g, variant: $v, prompts: ([$in[] | select(.g == $g)] | length),
      picks: ([{rule: "most", read: $most}, {rule: "near", read: $near}, {rule: "both", read: $both}]
        | map(. as $p | ($p.read // "") as $r
          | . + {on_same: ($cs[$r] // 0), on_blind_s: ($ds[$r] // 0),
                 input: ([$in[] | select(.g == $g and any(.right[]; . == $r))] | length),
                 input_by_order: ([$in[] | select(.g == $g and any(.right[]; . == $r)) | .o] | tally(.))}))}]
```

Expectations, my guesses:

1. Control: the latest-stand reads repeat row 163, so some "latest ahead"
   read reaches 302 of blind same's 313 and 201 of blind s's (9 in 10). If
   this fails, nothing else is quoted.
2. Some "every either" read reaches at least 280 of blind s's 313 (5 in 10).
3. "most" still picks a wording-word anchor (8 or more places back) for job
   in every variant, and that pick reaches under 50 of blind s's 256 job
   misses (6 in 10).
4. "near" with "every either" reaches at least 157 of blind s's 313 (5 in
   10).
5. "both" with "every either" reaches at least 200 of blind s's 313, and for
   job its reach in one statement order is at most twice the other's (5 in
   10).
6. "near" with "every either" reaches at least 150 of the 199 exact on blind
   s (5 in 10).

What the count decides:
- **Guess 4 holds** (a rule a reader could follow reaches half the misses).
  Next is the build: the class pointer reading every stand, with TRAIN
  ranking by nearest anchor, under a sheet with a non-author FIT and a GPU
  train on wick.
- **Only "both" reaches** (guess 5 holds, guess 4 fails). Every stand fixes
  the order, but no rule from blind same's counts finds the read. Next is a
  count of what tells the right anchor apart from the wording word in
  TRAIN's own rows.
- **"both" fails too.** Reading every stand does not fix the order. Next is
  a count of what stands between the name and the value in each order.

### Result (2026-11-27)

Plan `ea5ac69d3743`. wick host, jq only, `runs/c447/kinreach2`, programs
as committed (`kinreach2.jq` 8a1d077566c6, `kinrank1.jq` 18a31ed335d4). No
build, no train, no GPU. Development panels, no bar.

Negatives first:

- **This count, and row 163's, gives each read the wanted id's own class.**
  For each prompt it asks for the nearest token whose class equals the
  answer's. A held slot would carry one class, fixed at TRAIN. So every
  reach below is what a read that knows the right class could reach, not
  what a held slot would read.
  - Counted after the plan, ids only: each group's 313 misses have 18
    distinct first value ids.
  - In blocks 1 and 3 those are 15 classes. The 8 most common cover 192 of
    the 256 job misses, 41 of the 57 home misses and 152 of the 199 exact.
  - A row holds at most 8 slots, shared with its token and other reads.
  - One-block classes are 6 to 9 a group, but they reach less (row 163).
- **The plan's rule says build (guess 4 held), and I am not building.** The
  rule was written before the class problem was seen. A build on this count
  would test a slot whose class the count supplied.
- **"most" still picks a wording-word anchor for the ahead reads**
  (job: 11 places back, reaching 0 of 256 on blind s).
- **"near" reaches less than "most" with every stand**, and 128 of the 199
  exact (guess 6 wanted 150).
- Stands found by token equality. Ids and counts only.

Any read of each kind (blind same 313 / blind s 313 / blind same 199 /
blind s 199):
- latest ahead: 302 / 201 / 172 / 104 (row 163's numbers, repeated);
- latest behind: 205 / 198 / 132 / 116;
- every ahead: 313 / 310 / 199 / 194;
- every behind: 308 / 308 / 198 / 198;
- every either: 313 / 313 / 199 / 199.

The picks (rules choose on blind same's 313):

| kind, rule | read (home; job) | blind same 313 | blind s 313 | blind s 199 | blind same 199 | blind s job, forward / reverse |
|---|---|---|---|---|---|---|
| latest ahead, most | 8 back, blocks 0+1; 11 back, blocks 0+2 | 179 | 4 | 18 | 148 | 0 / 0 |
| latest behind, most | 3 back, blocks 1+3 | 166 | 169 | 102 | 102 | 35 / 102 |
| every behind, most | 3 back, blocks 1+3 | 303 | 301 | 192 | 193 | 123 / 123 |
| every either, most | 5 back, blocks 0+2 | 274 | 270 | 170 | 172 | 109 / 110 |
| every either, near | 0 back, blocks 2+3; 0 back, blocks 0+2 | 237 | 211 | 128 | 161 | 88 / 82 |
| every either, both (upper bound) | 3 back, blocks 1+3; 5 back, blocks 0+2 | 273 | 271 | 168 | 171 | 109 / 110 |

Guesses:

1. Control, the latest reads repeat row 163 (302 and 201): held.
2. Some "every either" read reaches at least 280 of blind s's 313: held
   (313, with the wanted class supplied).
3. "most" picks a wording-word anchor for job in every kind, reaching under
   50: failed. It does so for the two ahead kinds only (11 back, 0 of 256).
   For the behind and either kinds it picks 3 or 5 back, which reach on
   blind s.
4. "near" with "every either" reaches at least 157: held (211).
5. "both" with "every either" reaches at least 200 with job's orders within
   two to one: held (271; 109 / 110).
6. "near" with "every either" reaches at least 150 of the 199: failed (128).

Reading:
- Reading every stand of the anchor removes the statement-order tie. The
  best behind read reaches the same share in both orders (123 / 123), on
  both panels (blind same 303, blind s 301).
- Picked by "most" on the grammar's wording, that read anchors 3 places
  before the reply and carries to the other hand's wording almost whole.
  Picking among behind reads does not fall into the wording word the way
  picking among ahead reads does.
- But the reach rests on knowing the value's class. The values in a group
  spread over 15 two-block classes, more than a row's slots. So the next
  count is whether a read can name the value from a class set a row could
  hold. For each prompt, the set is the classes of the group's other
  prompts' values (leave one out), cut to the 8 most common. The read takes
  the nearest token of any class in the set behind any stand of the 3-back
  anchor.

## A class read from a set a row could hold: plan and expectations (2026-11-27)

After the owner's "Plan class-set count", following row 164. Written and
committed before any count on wick.

Row 164's reads were each handed the answer's own class. This count hands
each read a class set instead, built without the prompt's answer:
- **The unit left out is the item, not the prompt.** Each of the panel's 64
  items has 8 prompts: 2 question forms × 2 statement orders × 2 groups.
  One item gives the same value to its 4 prompts in a group. Leaving out the
  prompt alone would leave its 3 siblings, each carrying the answer.
- **The set.** For a prompt in group g, take g's value in each of the other
  63 items (one per item), find each value's class in the read's blocks,
  and rank the classes by how many items they hold (ties: lower class
  first). Keep the top 1, 2, 4 or 8 (k1, k2, k4, k8), or every class (kall).
  The answer's own class alone (kown) is the control: it is row 164's
  count.
- **The read.** Over every stand of the anchor, take the nearest token whose
  class is in the set: behind the stand (every behind) or on either side
  (every either), within 16 places, with row 164's ties. It is right if
  that token is the answer.
- **Cover.** A set covers a prompt if the answer's class is in it. A read
  can only be right where its set covers, so reach over cover says how
  often another set-class token stands nearer than the answer.

The picks, for each group and kind (every behind or every either, at each
size):
- **most:** the read right most often on blind same's 313, as in row 164.
- **fixed:** 3 back, blocks 1 and 3, the read row 164's "most" picked. It is
  named before the count.
- **both:** the largest lesser count of blind same and blind s. It looks at
  blind s, so it is an upper bound, not a rule.

Negatives first:

- A count over ids, not a read. Nothing is trained or built.
- The set comes from the panel's other items, not TRAIN's rows. Whether
  TRAIN's values fall in the same classes is not counted.
- Values recur across items: each of a group's 18 value ids is in 2 to 12 of
  the 64 items. So leaving an item out still leaves its value in the set
  when another item shares it. A held set would see the same if TRAIN's
  values come from the same list. This is not a test on values never seen.
- The set is per group, taken from the prompt's id. A row would hold the
  set of the group its question asks for; that the right row is reached is
  not counted here.
- A kall set holds up to 18 classes, more than one slot's room. It is in
  the count to show what the cut costs, not as a slot.
- Stands found by token equality. Development panels read many times,
  same-lab work, no bar. Ids and counts only.

Plan, wick host, jq only, a new folder `runs/c447/kinset1`:
- Panels, prompt sets and key as rows 163 and 164.
- `kinset1.jq` (below), with `R=16`, on each panel for each set: four
  outputs.
- `kinrank2.jq` (below), with `$c` = blind same's 313 and `$d` = blind s's
  313, applied to blind s's 313, blind s's 199 and blind same's 199.

```jq
# claude-447: class-set reads at reference place 3. For each prompt $ix of one panel (input), the set is the trunk classes of its group's values in the other items (its own item left out), cut to the k most common (k1, k2, k4, k8, kall), with the answer's own class alone as the control (kown). Over every stand of the anchor, the nearest token whose class is in the set, behind or on either side. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach
| def ckey($tok; $c): reduce $c[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def classes: [[0],[1],[2],[3],[0,1],[0,2],[0,3],[1,2],[1,3],[2,3]];
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def sizes: ["k1", "k2", "k4", "k8", "kall", "kown"];
  . as $panel
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | [$vals[] | select(.g == $id[-1] and .item != $it) | .v] as $others
   | [classes[] as $c | ($c|map(tostring)|join("")) as $cn
      | ([$others[] | ckey(.; $c)] | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | map(.k)) as $ranked
      | ckey($w; $c) as $wk
      | {cn: $cn, wk: $wk, tk: [$t[] | ckey(.; $c)],
         sets: ([["k1", $ranked[0:1]], ["k2", $ranked[0:2]], ["k4", $ranked[0:4]], ["k8", $ranked[0:8]], ["kall", $ranked], ["kown", [$wk]]]
                | map({name: .[0], has: ((.[1] | map({(tostring): true}) | add) // {})}))}] as $byc
   | {i: $i, g: $id[-1], o: $id[-2],
      cover: [$byc[] as $x | $x.sets[] | select(.has[$x.wk|tostring]) | "\($x.cn) \(.name)"],
      right: [range(0; 16) as $b | ($start - 1 - $b) as $a | select($a >= 1)
        | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
        | select($stands | length > 0)
        | $byc[] as $x | $x.sets[] as $set
        | [$stands[] as $s
           | ([range($s+1; ([$s+1+$reach, $a] | min)) as $k | select($set.has[$x.tk[$k]|tostring]) | $k] | first) as $f
           | ([range(([$s-$reach, 0] | max); $s) as $k | select($set.has[$x.tk[$k]|tostring]) | $k] | last) as $l
           | (if $f != null then {k: $f, d: ($f - $s), s: $s, dir: 0} else empty end),
             (if $l != null then {k: $l, d: ($s - $l), s: $s, dir: 1} else empty end)] as $cand
        | ([$cand[] | select(.dir == 1)] | sort_by(.d, -.s) | first) as $eb
        | ($cand | sort_by(.d, -.s, .dir) | first) as $ee
        | (if $eb != null and $t[$eb.k] == $w then "\($b) \($x.cn) every behind \($set.name)" else empty end),
          (if $ee != null and $t[$ee.k] == $w then "\($b) \($x.cn) every either \($set.name)" else empty end)]}]
| . as $pp
| {prompts: length, by_group: tally(.g),
   any_by_kind: ([["every behind", "every either"][] as $v | sizes[] as $k | "\($v) \($k)" as $vk
      | {($vk): ($pp | tally("\(.g) \(any(.right[]; endswith($vk)))"))}] | add),
   cover_13: ([sizes[] as $k | {($k): ($pp | tally("\(.g) \(any(.cover[]; . == "13 \($k)"))"))}] | add),
   per_prompt: $pp}
```

```jq
# claude-447: per group and class-set kind, one read picked three ways: most (right most often on blind same's 313, $c), fixed (3 back, blocks 1 and 3, row 164's pick), both (largest lesser count of blind same and blind s, $d; an upper bound). How many input prompts each reaches, by statement order.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
def counts($pp; $g; $v): [$pp[] | select(.g == $g) | .right[] | select(endswith($v))] | group_by(.) | map({key: .[0], value: length}) | from_entries;
($c[0].per_prompt) as $same | ($d[0].per_prompt) as $sb | .per_prompt as $in
| [($in | map(.g) | unique)[] as $g
   | ["every behind", "every either"][] as $kind | ["k1", "k2", "k4", "k8", "kall", "kown"][] as $k | "\($kind) \($k)" as $v
   | counts($same; $g; $v) as $cs | counts($sb; $g; $v) as $ds
   | ($cs | to_entries | sort_by(-.value, .key) | first | .key) as $most
   | ($cs | to_entries | map(. + {low: ([.value, ($ds[.key] // 0)] | min)}) | sort_by(-.low, .key) | first | .key) as $both
   | {group: $g, kind: $v, prompts: ([$in[] | select(.g == $g)] | length),
      picks: ([{rule: "most", read: $most}, {rule: "fixed", read: "3 13 \($v)"}, {rule: "both", read: $both}]
        | map(. as $p | ($p.read // "") as $r
          | . + {on_same: ($cs[$r] // 0), on_blind_s: ($ds[$r] // 0),
                 input: ([$in[] | select(.g == $g and any(.right[]; . == $r))] | length),
                 input_by_order: ([$in[] | select(.g == $g and any(.right[]; . == $r)) | .o] | tally(.))}))}]
```

A hand-built panel of six prompts checked the programs before this plan:
- the item left out takes its siblings' values with it;
- a nearer set-class token takes the read from the answer;
- kown matches the answer's class.

Expectations, my guesses:

1. Control: kown repeats row 164. The fixed every-behind read reaches 303,
   301, 192 and 193, and some every-either read reaches all of 313, 313, 199
   and 199 (9 in 10). If this fails, nothing else is quoted.
2. The k8 set in blocks 1 and 3 covers at least 180 of blind s's 313 (6 in
   10).
3. The fixed every-behind read at k8 reaches at least 4 in 5 of the blind-s
   misses its set covers (5 in 10).
4. The fixed every-behind read at kall reaches at least 250 of blind s's 313
   (5 in 10).
5. For job, the fixed every-behind read at k8 reaches each statement order
   within two to one of the other on blind s (7 in 10).
6. The fixed every-behind read at k8 reaches at least 140 of blind s's 199
   exact (5 in 10).

What the count decides:
- **Guesses 3 and 5 hold, and some set of 8 or fewer reaches at least 200
  of blind s's 313.** A set a row could hold names the value without being
  told it. Next is a build plan for that read: a slot holding back, blocks
  and up to 8 class keys, filled by TRAIN from its own rows' values. It
  would need a sheet with a non-author FIT and a GPU train on wick, and the
  owner's word before the build.
- **Cover is high but reach is low** (guess 3 fails). Another set-class
  token stands nearer than the answer. Next is a count of those tokens:
  where they stand, and whether they are the other person's value.
- **Cover is low** (guess 2 fails, kall reaches). The cut to 8 is the limit.
  Next is a count of a set kept per anchor word rather than per group.

### Result (2026-11-27)

Plan `651e034d711e`. wick host, jq only, `runs/c447/kinset1`, programs
as committed (`kinset1.jq` 268cb3dac510, `kinrank2.jq` 2a1f1d64cda0). No
build, no train, no GPU. Development panels, no bar.

Negatives first:

- **A set built without the answer reads the value far less often than
  the answer's own class.** On blind s's 313, the fixed read (3 back,
  blocks 1 and 3, every behind) reaches 301 with the answer's class (kown),
  but 56 with the top class (k1), 65 with k2, 71 with k4, 55 with k8 and 56
  with every class (kall).
- **Guesses 2, 3, 4 and 6 failed.**
- **Another set-class token stands nearer than the answer, more often as
  the set grows.** The fixed read reaches 56 of the 57 prompts its k1 set
  covers, 65 of 95 at k2, 71 of 126 at k4, 55 of 126 at k8, and 56 of 313
  at kall.
- **Leaving out the prompt's item demotes its class at the tie line.**
  - Counted after the plan, ids only: each group's values fall in 15
    classes of blocks 1 and 3, holding 12, 8, 6, 5, 5, 4, 4, 4, 4 and
    six × 2 items.
  - Left out, a 5- or 4-item class drops behind the classes it tied with,
    since ties go to the lower class.
  - So k4 and k8 cover the same 26 of 64 items a group: the classes of 12,
    8 and 6 items.
  - This is the panel's flat spread meeting the tie rule. A set from
    TRAIN's own counts would draw the line elsewhere; that is not counted.
- **The home and job values fall in the same 15 classes with the same item
  counts** (counted after the plan). So a job set holds every home value's
  class, and a set cannot tell the two apart.
- **"most" for the every-either kind picks wording-word anchors again**
  (7, 8 or 11 back): for example kall, 240 on blind same and 2 on blind s.
- Stands found by token equality. Ids and counts only.

Cover in blocks 1 and 3 (blind s 313 / blind s 199, the same on blind
same): k1 57 / 39, k2 95 / 65, k4 126 / 82, k8 126 / 82, kall 313 / 199,
kown 313 / 199.

Reach on blind s's 313 (home + job), the 199 exact on blind s in brackets:

| set | fixed, every behind | most, every behind | both, every either (upper bound) | any read, every behind | any read, every either |
|---|---|---|---|---|---|
| k1 | 56 (39) | 57 (39) | 57 (38) | 60 | 82 |
| k2 | 65 (46) | 71 (49) | 64 (47) | 83 | 123 |
| k4 | 71 (45) | 81 (51) | 69 (45) | 110 | 138 |
| k8 | 55 (37) | 87 (50) | 47 (37) | 123 | 128 |
| kall | 56 (32) | 60 (32) | 52 (32) | 81 | 163 |
| kown, control | 301 (192) | 301 (192) | 271 (168) | 308 | 313 |

Guesses:

1. Control, kown repeats row 164 (fixed 303 / 301 / 192 / 193; every
   either reaches 313 / 313 / 199 / 199): held.
2. The k8 set covers at least 180 of blind s's 313: failed (126).
3. The fixed read at k8 reaches at least 4 in 5 of the blind-s misses its
   set covers: failed (55 of 126).
4. The fixed read at kall reaches at least 250 of blind s's 313: failed
   (56).
5. For job, the fixed read at k8 reaches each order within two to one:
   held (22 / 24).
6. The fixed read at k8 reaches at least 140 of blind s's 199: failed (37).

Reading:
- No one read with a set of 8 or fewer reaches 200 of blind s's 313; the
  best is 87 ("most", every behind, k8). The "any read" columns let each
  prompt take its own read, so they are upper bounds, and they reach 138 at
  most. By the plan's rule, nothing is built.
- Both failure branches showed. At k8 the cover is cut by the tie line
  (126). At kall the cover is whole, but the read reaches 56. The plan's
  rule for that branch is a count of the tokens that stand nearer than the
  answer.
- Statement order is not the trouble here: job's orders stay even at every
  size (k8: 22 / 24).
- That the home and job values share one class table names a first suspect
  for the nearer token: the same person's value for the other group. The
  next count, for the fixed read at kall, sorts each nearer token as:
  - the same person's other-group value;
  - another person's same-group value;
  - or any other word, by its distance from the stand.

## What the class read takes instead of the answer: plan and expectations (2026-11-27)

After the owner's "Plan nearer-token count", following row 165. Written and
committed before any count on wick.

Row 165's fixed read (3 back, blocks 1 and 3, every behind) reaches 56 of
blind s's 313 when its set holds every class. This count asks what it reads
in the other 257, and where that token stands.

Checked before this plan (panel structure, ids only, both panels):
- home and job draw their values from the same id list;
- every prompt holds its item's other-group answer, and the same-group
  answer of its swap item (the same stem with swap0 and swap1 exchanged);
- the answer stands in the prompt 1 to 4 times.

The names say how each value is found from the ids. Which person a value
belongs to is not read from the text.

For each prompt, the token the read takes is sorted as:
- **a:** the answer;
- **o:** the other group's answer in the same item;
- **s:** the swap item's answer for the same group;
- **x:** the swap item's answer for the other group;
- **v:** another id from the value list;
- **w:** any other word;
- **none:** no set-class token behind any stand.

Where it stands, against the answer's nearest place behind a stand:
- **same stand, nearer:** behind the answer's stand, between it and the
  answer;
- **other stand, nearer:** behind another stand, and nearer to it;
- **other stand, tie:** at the same distance from a later stand;
- **answer not behind:** the answer is not within 16 places behind any
  stand.

The sets are row 165's, for blocks 1 and 3: k8, kall and kown (the
control).

Negatives first:

- A count over ids, not a read. Nothing is trained or built.
- o, s and x are named by how the ids relate (group flipped, swap flipped),
  not by reading the statements. A token equal to one of them may stand in
  another place than that value's own statement.
- The sets come from the panel's other items, not TRAIN's rows (row 165).
- Stands found by token equality. Development panels read many times,
  same-lab work, no bar. Ids and counts only.

Plan, wick host, jq only, a new folder `runs/c447/kinnear1`:
- Panels, prompt sets and key as rows 163 to 165.
- `kinnear1.jq` (below), with `R=16`, on each panel for each set: four
  outputs.

```jq
# claude-447: for the fixed class read (3 back, blocks 1 and 3, every behind) with the set kall, k8 or kown (as kinset1), the token each prompt $ix of one panel (input) reads, sorted by what it is: a (the answer), o (the other group's answer in the same item), s (the swap item's answer, same group), x (the swap item's other-group answer), v (another value id), w (another word), none. And where it stands against the answer's nearest place behind a stand. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | [1, 3] as $c
| def ckey($tok): reduce $c[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | ([$vals[] | select(.g == $id[-1] and .item != $it) | .v | ckey(.)] | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | map(.k)) as $ranked
   | ckey($w) as $wk | [$t[] | ckey(.)] as $tk
   | ($start - 4) as $a
   | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
   | ([$stands[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
        | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ans
   | {i: $i, g: $id[-1], o: $id[-2], stands: ($stands | length), answer_behind: ($ans != null),
      reads: ([["k8", $ranked[0:8]], ["kall", $ranked], ["kown", [$wk]]]
        | map(.[0] as $name | ((.[1] | map({(tostring): true}) | add) // {}) as $has
          | ([$stands[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($has[$tk[$k]|tostring]) | $k] | last) as $l
              | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
          | {size: $name, covered: ($has[$wk|tostring] // false),
             cat: (if $ch == null then "none" else $t[$ch.k] as $tok
                   | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
                     elif $isval[$tok|tostring] then "v" else "w" end end),
             rel: (if $ch == null then "none" elif $t[$ch.k] == $w then "right" elif $ans == null then "answer not behind"
                   elif $ch.s == $ans.s then "same stand, nearer" elif $ch.d < $ans.d then "other stand, nearer"
                   else "other stand, tie" end)}))}]
| . as $pp
| {prompts: length, by_group: tally(.g), stands: tally("\(.g) \(.stands)"), answer_behind: tally("\(.g) \(.answer_behind)"),
   by_size: ([["k8", "kall", "kown"][] as $n
      | {($n): {cat: ($pp | map(.g as $g | .reads[] | select(.size == $n) | "\($g) \(.cat)") | tally(.)),
                rel: ($pp | map(.g as $g | .reads[] | select(.size == $n) | "\($g) \(.rel)") | tally(.)),
                covered_cat: ($pp | map(.g as $g | .reads[] | select(.size == $n and .covered) | "\($g) \(.cat)") | tally(.)),
                wrong_by_order: ($pp | map(.g as $g | .o as $o | .reads[] | select(.size == $n and .cat != "a") | "\($g) \($o) \(.cat)") | tally(.))}}] | add),
   per_prompt: $pp}
```

Two hand-built panels checked the program before this plan:
- each category: o, x and none;
- a tie between stands going to the later stand;
- a wrong token between the answer and its stand;
- a k8 set that does not cover the answer.

Expectations, my guesses:

1. Control: the "a" counts repeat row 165's fixed read on blind s's 313:
   301 at kown, 56 at kall, 55 at k8 (9 in 10). If this fails, nothing else
   is quoted.
2. At kall, at least 3 in 4 of blind s's 257 wrong reads take one of the
   prompt's other three values: o, s or x (6 in 10).
3. o, the other group's answer in the same item, is the largest category of
   those wrong reads (4 in 10).
4. In at least half of those wrong reads, the token stands behind the
   answer's own stand, between it and the answer (5 in 10).
5. Each category's share of the wrong kall reads differs by at most 10
   points between blind same and blind s (6 in 10).
6. At k8, the wrong reads among covered prompts have the same largest
   category as at kall (6 in 10).

What the count decides:
- **o is the largest.** The set cannot tell the asked group from the other.
  Next is a count of the class read also bound to the word just before the
  value (the pointer's `before` field). It asks whether that word differs
  between the answer and the other group's answer.
- **s or x is the largest.** The read finds a value of the wrong statement.
  Next is a count of a read whose stand must also follow the question's
  name, as a second anchor.
- **v and w together are at least half.** Two blocks are too coarse a class.
  Next is a count with three blocks.

### Result (2026-11-27)

Plan `6b640247c915`. wick host, jq only, `runs/c447/kinnear1`, program as
committed (`kinnear1.jq` ab9fab719ab0). No build, no train, no GPU.
Development panels, no bar.

Negatives first:

- **Most wrong reads take a word that is not a value at all.** Of blind s's
  257 wrong kall reads, 198 take a word outside the value list whose class
  in blocks 1 and 3 is in the set (w). 49 take the other group's answer in
  the same item (o), and 10 another value id (v).
- **Guesses 2, 3 and 4 failed.**
  - The prompt's other values are 49 of 257, not 3 in 4.
  - o is not the largest category; w is.
  - The wrong token stands behind the answer's own stand in 105 of 257, not
    half. In 141 it stands behind the other stand, nearer to it than the
    answer is to its own. 6 are ties, and in 5 the answer is not within 16
    places behind either stand.
- o, s and x are named by how the ids relate, not by reading the
  statements. Stands found by token equality. Ids and counts only.

What the read takes (blind s's 313). Blind same's 313 gives the same
counts at kall, and counts within 5 at k8:

| set | a (answer) | o | s | x | v | w | none |
|---|---|---|---|---|---|---|---|
| kall | 56 | 49 | 0 | 0 | 10 | 198 | 0 |
| k8, all prompts | 55 | 69 | 0 | 0 | 54 | 134 | 1 |
| k8, the 126 covered | 55 | 10 | 0 | 0 | 7 | 54 | 0 |
| kown, control | 301 | 0 | 0 | 0 | 0 | 7 | 5 |

- Every prompt has two stands of the 3-back anchor, on both panels.
- At kall, job's wrong reads split evenly by order: w 78 / 82 and o 24 / 20,
  forward / reverse.
- Blind s's 199 exact at kall: a 32, o 39, v 6, w 122.

Guesses:

1. Control, the "a" counts repeat row 165 (kown 301, kall 56, k8 55): held.
2. At kall at least 3 in 4 of the 257 wrong reads take o, s or x: failed
   (49).
3. o is the largest category: failed (w, 198).
4. At least half stand behind the answer's own stand: failed (105).
5. Category shares within 10 points between blind same and blind s: held
   (equal at kall).
6. The covered k8 wrong reads have kall's largest category: held (w, 54 of
   71).

Reading:
- The read never takes the swap item's values (s and x: 0 of 257 at kall
  and k8). The anchor's stands sit where the asked item's values are; the
  read does not stray to the other item's.
- What takes the read is mostly a word that only shares a value's class.
  Fifteen two-block classes hold far more of the vocabulary than the 18
  values do. By the plan's rule (v and w at least half: 208 of 257), the
  next count gives the set three blocks.
- With three blocks a class comes close to one token: the full four-block
  row is already 4008 distinct rows over 4096 tokens. So the set nears the
  value list itself, and o, which shares that list, will stay. The next
  count must keep o's tally beside the reach.

## The class read with three key blocks: plan and expectations (2026-11-27)

After the owner's "Plan three-block count", following row 166. Written and
committed before any count on wick.

Row 166 found the fixed class read (3 back, blocks 1 and 3, every behind)
mostly taking a word that only shares a value's class. This count gives the
class more blocks and sorts what the read takes, as row 166 did.

Checked before this plan (key structure, ids only): the key's blocks are not
independent. For each block choice, the 18 values fall in some number of
classes, and other tokens of the 4096 share those classes:

| blocks | value classes | other tokens in them | classes in the vocabulary |
|---|---|---|---|
| 1 3 (row 166) | 15 | 226 | 256 |
| 0 1 2 | 17 | 242 | 340 |
| 0 1 3 | 18 | 5 | 3945 |
| 0 2 3 | 18 | 5 | 3950 |
| 1 2 3 | 15 | 203 | 338 |
| 0 1 2 3 | 18 | 2 | 4008 |

So blocks 0 1 3 and 0 2 3 make each value nearly its own class: the set
nears the value list itself. Blocks 0 1 2 and 1 2 3 stay about as coarse as
two blocks.

The count:
- **The read:** row 166's, with each of the six block choices above.
- **The sets:** k8, kall and kown, built as in row 165 (the prompt's item
  left out).
- **The sorting:** row 166's categories, a, o, s, x, v, w and none, and its
  places relative to the answer's stand.

Negatives first:

- A count over ids, not a read. Nothing is trained or built.
- The anchor (3 back) and side (every behind) are row 164's pick, made with
  the answer's own class. Another anchor may suit a set that nears the
  value list; that is not counted.
- With three or four blocks, a class is nearly a token. A slot holding such
  a set holds a short value list, not a geometric region.
- The sets come from the panel's other items, not TRAIN's rows. o, s and x
  are named by how the ids relate, not by reading the statements.
- Stands found by token equality. Development panels read many times,
  same-lab work, no bar. Ids and counts only.

Plan, wick host, jq only, a new folder `runs/c447/kinthree1`:
- Panels, prompt sets and key as rows 163 to 166.
- `kinthree1.jq` (below), with `R=16`, on each panel for each set: four
  outputs.

```jq
# claude-447: the fixed class read (3 back, every behind) with classes of two blocks (1 3), three blocks (0 1 2, 0 1 3, 0 2 3, 1 2 3) or all four, and the set k8, kall or kown (as kinset1). For each prompt $ix of one panel (input), the token it takes, sorted as in kinnear1: a, o, s, x, v, w, none; and where it stands against the answer's nearest place behind a stand. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach
| def ckey($tok; $c): reduce $c[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def blocks: [[1,3],[0,1,2],[0,1,3],[0,2,3],[1,2,3],[0,1,2,3]];
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | ($start - 4) as $a
   | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
   | ([$stands[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
        | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ans
   | {i: $i, g: $id[-1], o: $id[-2], answer_behind: ($ans != null),
      reads: [blocks[] as $c | ($c|map(tostring)|join("")) as $cn
        | ([$vals[] | select(.g == $id[-1] and .item != $it) | .v | ckey(.; $c)] | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | map(.k)) as $ranked
        | ckey($w; $c) as $wk | [$t[] | ckey(.; $c)] as $tk
        | [["k8", $ranked[0:8]], ["kall", $ranked], ["kown", [$wk]]][]
        | .[0] as $name | ((.[1] | map({(tostring): true}) | add) // {}) as $has
        | ([$stands[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($has[$tk[$k]|tostring]) | $k] | last) as $l
            | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
        | {blocks: $cn, size: $name, covered: ($has[$wk|tostring] // false),
           cat: (if $ch == null then "none" else $t[$ch.k] as $tok
                 | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
                   elif $isval[$tok|tostring] then "v" else "w" end end),
           rel: (if $ch == null then "none" elif $t[$ch.k] == $w then "right" elif $ans == null then "answer not behind"
                 elif $ch.s == $ans.s then "same stand, nearer" elif $ch.d < $ans.d then "other stand, nearer"
                 else "other stand, tie" end)}]}]
| . as $pp
| {prompts: length, by_group: tally(.g), answer_behind: tally("\(.g) \(.answer_behind)"),
   by_read: ([$pp[] | .g as $g | .o as $ord | .reads[] | . + {g: $g, ord: $ord, key: "\(.blocks) \(.size)"}]
     | group_by(.key)
     | map({(.[0].key): {cat: tally("\(.g) \(.cat)"), rel: tally("\(.g) \(.rel)"), covered: tally("\(.g) \(.covered)"),
                         a_by_order: (map(select(.cat == "a")) | tally("\(.g) \(.ord)"))}}) | add),
   per_prompt: $pp}
```

Checks before this plan:
- On row 166's two hand-built panels, the blocks 1 3 reads match
  `kinnear1.jq`'s, prompt by prompt.
- On a third panel, a non-value token shares a value's class in blocks 1 and
  3 but not in block 0. Blocks 1 3 and 1 2 3 take it (w); the choices with
  block 0 take the answer.

Expectations, my guesses:

1. Control: blocks 1 3 repeat row 166 on blind s's 313: at kall a 56, o 49,
   v 10, w 198; k8 a 55; kown a 301 (9 in 10). If this fails, nothing else
   is quoted.
2. With blocks 0 1 3 or 0 2 3 at kall, w takes at most 10 of blind s's 313
   (8 in 10).
3. The better of those two at kall reaches at least 150 of blind s's 313 (4
   in 10).
4. In that read, o is the largest wrong category (7 in 10).
5. All four blocks at kall reach within 5 of that read (8 in 10).
6. For job, that read reaches each statement order within two to one of
   the other on blind s (7 in 10).

What the count decides:
- **Some read with a set of 8 or fewer reaches at least 200 of blind s's
  313, with job's orders within two to one.** Next is a build plan for that
  read, with a sheet, a non-author FIT, a GPU train on wick, and the owner's
  word before the build.
- **o is the largest wrong category and no read reaches 200.** The set
  cannot tell the asked group's value from the other's, since both come from
  one list. Next is a count of the read also bound to the word just before
  the value (the pointer's `before` field). It asks whether that word
  differs between the answer and o.
- **s, x or v is the largest.** The read takes a value of the wrong
  statement. Next is a count of a read whose stand must also follow the
  question's name, as a second anchor.

### Result (2026-11-27)

Plan `e9b6c8e9a24f`. wick host, jq only, `runs/c447/kinthree1`, program as
committed (`kinthree1.jq` b3b65eb52bba). No build, no train, no GPU.
Development panels, no bar.

Negatives first:

- **No read reaches 200 of blind s's 313.** The best is 127, with blocks
  0 1 3, 0 2 3 or all four and every class in the set. With the top 8
  classes it is 81. By the plan's rule, nothing is built.
- **Guess 3 failed** (150 wanted, 127).
- **The other group's answer now takes the read most often.** With blocks
  0 1 3 at kall, the 186 wrong reads are o 116 and v 70. None take a
  non-value word, and none take the swap item's values.
- **The wrong value stands behind the other stand.** It does in 131 of
  the 186 (14 more are ties); it stands behind the answer's own stand in
  36. In 5 the answer is not within 16 places behind either stand.
- **Blocks 0 1 2 take a non-value word in every prompt** (313 of 313 at k8
  and kall). Even with the answer's own class they reach 242 of 313,
  against 301 for blocks 1 3.
- With three or four blocks the set is a short value list, not a geometric
  region. o, s and x are named by how the ids relate. Ids and counts only.

What the read takes on blind s's 313. Blind same's 313 gives the same
counts at kall:

| blocks, set | a | o | s, x | v | w | none | job a, forward / reverse |
|---|---|---|---|---|---|---|---|
| 1 3, kall (row 166) | 56 | 49 | 0 | 10 | 198 | 0 | 22 / 22 |
| 0 1 3, kall | 127 | 116 | 0 | 70 | 0 | 0 | 44 / 56 |
| 0 2 3, kall | 127 | 116 | 0 | 70 | 0 | 0 | 44 / 56 |
| 0 1 2 3, kall | 127 | 116 | 0 | 70 | 0 | 0 | 44 / 56 |
| 1 2 3, kall | 56 | 49 | 0 | 10 | 198 | 0 | 22 / 22 |
| 0 1 2, kall | 0 | 0 | 0 | 0 | 313 | 0 | 0 / 0 |
| 0 1 3, k8 (covers 142) | 81 | 136 | 0 | 62 | 16 | 18 | 32 / 36 |
| 0 1 3, kown | 308 | 0 | 0 | 0 | 0 | 5 | 126 / 126 |

Blind s's 199 exact with blocks 0 1 3 at kall: a 73, o 84, v 42.

Guesses:

1. Control, blocks 1 3 repeat row 166 (kall a 56, o 49, v 10, w 198; k8 a
   55; kown a 301): held.
2. Blocks 0 1 3 or 0 2 3 at kall leave w at most 10: held (0).
3. The better of those reaches at least 150: failed (127).
4. o is the largest wrong category in that read: held (116 of 186).
5. All four blocks reach within 5 of it: held (127, the same).
6. Job's orders within two to one: held (44 / 56).

Reading:
- Three blocks with block 0 make the set a list of the values, and the
  non-value words drop out (198 to 0). The reach more than doubles, 56 to
  127.
- What remains is the value list itself:
  - Home and job share one list, so the set cannot tell the asked group's
    value from the other's.
  - The anchor's two stands sit by both values. Whichever value stands
    nearer to its stand wins, and for 131 of the wrong reads that is the
    value by the other stand.
  - Another value id (v, 70) is the next most common pick. The longer items
    hold more values than o, s and x name; which statement each sits in is
    not read here.
- By the plan's rule (o largest, no read at 200), the next count binds the
  read also to the word just before the value (the pointer's `before`
  field). It asks whether that word differs between the answer and o, and
  between the answer and v.

## The class read bound to the word before the value: plan and expectations (2026-11-27)

After the owner's "Plan before-word count", following row 167. Written and
committed before any count on wick.

Row 167's best read is the fixed class read (3 back, every behind) with
blocks 0 1 3 and every value class of the group's other items. It reaches
127 of blind s's 313, and the other group's answer (o) takes 116 of the
misses. This count adds one binding: the token the read takes must also
follow a held word, as the pointer's `before` field does.

Checked before this plan (ids only): the two panels hold the same ids,
answers and references in the same order. Every prompt's wording differs.
So a before set learned on one panel can be tried on the other, item by
item.

The count:
- **The answer's before word.** In each prompt, the token just before the
  answer's nearest place behind a stand of the anchor.
- **The before set.** For a prompt in group g, take the answer's before word
  in each of g's prompts in the other items of a source panel (the prompt's
  own item left out). Rank them by count. Keep the top 1, 2 or 4 (b1, b2,
  b4), or every one (ball).
- **The controls.** bnone has no binding: it is row 167's read. bown is the
  prompt's own before word.
- **The read.** Over every stand, the nearest token behind it whose class
  is in the value set and whose previous token is in the before set.
  Sorted as in row 166: a, o, s, x, v, w, none.
- **Sources.**
  - Each panel from its own other items.
  - Blind s from blind same's other items. Blind same is the grammar's
    wording, the wording TRAIN's rows are in. So this is the honest test of
    whether a held word carries to the other hand's wording.

Negatives first:

- A count over ids, not a read. Nothing is trained or built.
- The before word is taken at the answer's nearest place behind a stand;
  other places of the answer are not counted.
- The before set comes from the panels' other items, not TRAIN's rows.
  Blind same stands in for TRAIN's wording.
- A pointer's `before` field holds one word. b2, b4 and ball are wider than
  one slot; they show what a wider binding would add.
- With blocks 0 1 3 the value set is a short value list, not a geometric
  region (row 167).
- o, s and x named by how the ids relate. Stands by token equality.
  Development panels read many times, same-lab work, no bar. Ids and counts
  only.

Plan, wick host, jq only, a new folder `runs/c447/kinbefore1`:
- Panels, prompt sets and key as rows 163 to 167.
- `kinbefore1.jq` (below), with `R=16`, for blind same from blind same,
  blind s from blind s, and blind s from blind same, each on the 313 and the
  199: six outputs.

```jq
# claude-447: row 167's read (3 back, every behind, blocks 0 1 3, every value class of the group's other items) also bound to the word just before the value. The before set is the words just before the answer's place (its nearest place behind a stand) in the group's other items of the source panel $src, ranked by count: b1, b2, b4, ball; bnone has no binding (row 167's read) and bown is the prompt's own before word (the control). For each prompt $ix of one panel (input), the token taken, sorted as in kinnear1. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | [0, 1, 3] as $c
| def ckey($tok): reduce $c[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  def place($row):
    ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length - 4) as $a | $row.reference[3] as $w
    | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
    | ([$stands[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
        | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first);
  def before($row): place($row) as $p | if $p == null or $p.k < 1 then null else ($row.prompt + $row.reference[0:3])[$p.k - 1] end;
  def sizes: ["bnone", "b1", "b2", "b4", "ball", "bown"];
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| ($src[0] | map({item: item(.id), g: (.id|split("-")|.[-1]), b: before(.)}) | map(select(.b != null))) as $bw
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | ($start - 4) as $a
   | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
   | place($row) as $ans
   | ([$vals[] | select(.g == $id[-1] and .item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $has
   | ([$bw[] | select(.g == $id[-1] and .item != $it) | .b] | group_by(.) | map({b: .[0], n: length}) | sort_by(-.n, .b) | map(.b)) as $branked
   | before($row) as $own
   | [$t[] | ckey(.)] as $tk
   | {i: $i, g: $id[-1], o: $id[-2], answer_behind: ($ans != null),
      own_in_b1: (($branked[0:1] | index([$own])) != null),
      reads: [[["bnone", null], ["b1", $branked[0:1]], ["b2", $branked[0:2]], ["b4", $branked[0:4]], ["ball", $branked],
               ["bown", (if $own == null then [] else [$own] end)]][]
        | .[0] as $name | (if .[1] == null then null else ((.[1] | map({(tostring): true}) | add) // {}) end) as $bset
        | ([$stands[] as $s
            | ([range(([$s-$reach, 0] | max); $s) as $k
                | select($has[$tk[$k]|tostring] and ($bset == null or ($k >= 1 and $bset[$t[$k-1]|tostring])))
                | $k] | last) as $l
            | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
        | {size: $name,
           cat: (if $ch == null then "none" else $t[$ch.k] as $tok
                 | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
                   elif $isval[$tok|tostring] then "v" else "w" end end),
           rel: (if $ch == null then "none" elif $t[$ch.k] == $w then "right" elif $ans == null then "answer not behind"
                 elif $ch.s == $ans.s then "same stand, nearer" elif $ch.d < $ans.d then "other stand, nearer"
                 else "other stand, tie" end)}]}]
| . as $pp
| {prompts: length, by_group: tally(.g), answer_behind: tally("\(.g) \(.answer_behind)"),
   own_in_b1: tally("\(.g) \(.own_in_b1)"),
   src_before: ($bw | group_by(.g) | map({(.[0].g): {places: length, words: (map(.b) | unique | length),
                  top: (group_by(.b) | map(length) | sort | reverse | .[0:4])}}) | add),
   by_read: ([sizes[] as $n | {($n): {cat: ($pp | map(.g as $g | .reads[] | select(.size == $n) | "\($g) \(.cat)") | tally(.)),
                rel: ($pp | map(.g as $g | .reads[] | select(.size == $n) | "\($g) \(.rel)") | tally(.)),
                a_by_order: ($pp | map(.g as $g | .o as $ord | .reads[] | select(.size == $n and .cat == "a") | "\($g) \($ord)") | tally(.))}}] | add),
   per_prompt: $pp}
```

Checked before this plan, on a hand-built panel:
- bnone takes the other group's answer at a tie between stands;
- b1 learned from the same wording takes the answer;
- b1 learned from a wording whose job before word differs takes nothing,
  while bown still takes the answer.

Expectations, my guesses:

1. Control: bnone repeats row 167 on blind s's 313 (a 127, o 116, v 70),
   and bown reaches at least 290 (8 in 10). If bnone fails, nothing else is
   quoted.
2. With the set from blind s's own other items, b1 reaches at least 200 of
   blind s's 313 (5 in 10).
3. With the set from blind same, b1 on blind s reaches at most half of what
   the own-panel b1 reaches (5 in 10).
4. With the own-panel b1, o takes at most 30 of blind s's 313 (5 in 10).
5. For job, the own-panel b1 reaches each statement order within two to one
   of the other (7 in 10).
6. On blind same, b1 from blind same reaches at least 200 of its 313 (6 in
   10).

What the count decides:
- **b1 or b2 from blind same reaches at least 200 of blind s's 313, with
  job's orders within two to one.** A held before word carries to the other
  hand's wording. Next is a build plan for the read, with a sheet, a
  non-author FIT, a GPU train on wick, and the owner's word before the
  build.
- **Only a set from blind s's own items reaches 200.** The before word
  tells the answer from o, but it is tied to the wording. Next is a count
  with the before word's trunk class in place of its id, across the two
  wordings.
- **Neither reaches 200.** The word before the value does not tell the
  answer from o. Next is a count of a read whose stand must also follow the
  question's name, as a second anchor.

### Result (2026-11-27)

Plan `0555dd5104ae`. wick host, jq only, `runs/c447/kinbefore1`, program as
committed (`kinbefore1.jq` 80ec4080bd3b). No build, no train, no GPU.
Development panels, no bar.

Negatives first:

- **A before word learned on blind same reaches nothing on blind s.** b1
  from blind same reaches 0 of blind s's 313: 286 find no token, and 27
  take the other group's answer. b2 reaches 29 and b4 32. None of blind s's
  256 job misses has blind same's top job before word before its answer.
- **The 57 home misses all have a before word other than their group's top
  one**, from either panel. So b1 reaches none of them even on blind s's
  own counts. b4 from blind s reaches 54 of them.
- **b1 from blind s's own items leaves 69 of the 313 with no token** (57
  home, 12 job).
- All six guesses held. Guesses 2 and 6 hold only for a before set learned
  on the same wording it is read on.
- A pointer holds one before word; b2, b4 and ball are wider than a slot.
  With blocks 0 1 3 the value set is a short value list. The before word is
  taken at the answer's nearest place behind a stand. o, s and x named by
  how the ids relate. Ids and counts only.

What the read takes on blind s's 313, by where the before set is learned:

| before set | from blind s: a | o | v | none | job a, fwd / rev | from blind same: a | o | v | none |
|---|---|---|---|---|---|---|---|---|---|
| bnone (row 167) | 127 | 116 | 70 | 0 | 44 / 56 | 127 | 116 | 70 | 0 |
| b1 | 244 | 0 | 0 | 69 | 122 / 122 | 0 | 27 | 0 | 286 |
| b2 | 261 | 17 | 0 | 35 | 115 / 117 | 29 | 28 | 0 | 256 |
| b4, ball | 282 | 17 | 10 | 4 | 113 / 115 | 32 | 60 | 10 | 211 |
| bown, control | 307 | 1 | 0 | 5 | 126 / 126 | 307 | 1 | 0 | 5 |

Other runs:
- Blind same from its own items: b1 reaches 283 of its 313, b2 299, b4
  294.
- Blind s's 199 exact (all home): b1 reaches 189 from either panel. The 10
  others have a before word other than the top one.

The answer's before words in the source panels, places per group (of 252):
- blind same: home 244, 4, 4; job 228, 16, 4, 4;
- blind s: home 189, 33, 26, 4; job 244, 4, 4.

Guesses:

1. Control, bnone repeats row 167 (127, 116, 70) and bown reaches at least
   290: held (307).
2. b1 from blind s's own items reaches at least 200 of its 313: held (244).
3. b1 from blind same reaches at most half of that on blind s: held (0).
4. With the own-panel b1, o takes at most 30: held (0).
5. Job's orders within two to one with the own-panel b1: held (122 / 122).
6. On blind same, b1 from blind same reaches at least 200: held (283).

Reading:
- Within one wording, one word just before the value tells the answer
  from the other group's answer: o falls from 116 to 0, and the read
  reaches 244 of blind s's 313 and 283 of blind same's. Job's orders are
  even.
- That word belongs to the wording. Blind same's top job before word never
  stands before blind s's job answers. In the 27 prompts where the read
  finds it before a value, that value is the other group's answer. A row
  learned on the grammar's
  wording, as TRAIN's are, would hold the wrong word for the other hand.
- By the plan's rule (only a set from the panel's own items reaches 200),
  the next count puts the before word's trunk class in place of its id,
  across the two wordings. It asks whether the two wordings' before words
  share a class that the other group's before word does not.

## The class read bound to the before word's trunk class: plan and expectations (2026-11-27)

After the owner's "Plan before-class count", following row 168. Written
and committed before any count on wick.

Row 168 bound row 167's class read to the word just before the value.
Within one wording that word tells the answer from the other group's
answer (o falls from 116 to 0). Learned on blind same, the grammar's
wording, the top word reaches 0 of blind s's 313, because the job before
word differs between the wordings. This count puts the before word's trunk
class in place of its id.

Checked before this plan, in the key only (no prompts),
`data/seed1-trunk-key.json`, 4096 tokens:

| key blocks | classes | tokens per class, median | largest class |
|---|---|---|---|
| one block (each of 0, 1, 2, 3) | 16 | 256 or 257 | 261 to 266 |
| two blocks 0 1, 0 2, 0 3, 1 3, 2 3 | 256 | 16 | 19 to 22 |
| two blocks 1 2 | 85 | 1 | 258 |
| three blocks 0 1 2, 1 2 3 | 340, 338 | 15, 16 | 18, 19 |

Blocks 1 and 2 are tied: most tokens sit alone in their class, and one
class holds 258. Blocks 0 1 3 and 0 2 3 nearly name the token (row 167), so
they are left out.

The count:
- **The before class.** For a choice of key blocks, a token's class is its
  roots in those blocks. Thirteen choices: the id itself (row 168's binding,
  as a check), each one block, each two blocks, and 0 1 2 and 1 2 3.
- **The before set.** As row 168, with classes in place of words. Take the
  classes of the answer's before words in the group's other items of a
  source panel and rank them by count. Keep the top 1, 2 or 4 (c1, c2, c4),
  or every one (call). cown, the control, is the class of the prompt's own
  before word.
- **The read.** Row 168's read: over every stand, the nearest token behind
  it whose value class (blocks 0 1 3) is in the value set and whose previous
  token's class is in the before set. Sorted as in row 166. bnone, with no
  binding, is row 167's read.
- **Two tallies per choice.**
  - Whether the prompt's own before class is in c1.
  - Whether it equals the class of the word before the other group's
    answer, at that answer's nearest place behind a stand. Where it does,
    the binding cannot tell the two apart.
- **Sources.** As row 168: each panel from its own other items, and blind
  s from blind same.

Negatives first:

- A count over ids, not a read. Nothing is trained or built.
- Thirteen block choices are tried on development panels. A choice that
  reaches the bar here is picked after the fact, and needs a panel not read
  here before it counts.
- A class of 16 tokens (two blocks) or about 256 (one block) may hold words
  that share nothing but a key value. Whether the key puts the two
  wordings' before words together is what this asks. It is not known
  beforehand.
- The before word is taken at the answer's nearest place behind a stand. A
  pointer's `before` field holds one word, so c2, c4 and call are wider
  than one slot.
- The value set is a short value list (row 167). o, s and x named by how
  the ids relate. Stands by token equality. Development panels read many
  times, same-lab work, no bar. Ids and counts only.

Plan, wick host, jq only, a new folder `runs/c447/kinbclass1`:
- Panels, prompt sets and key as rows 163 to 168.
- `kinbclass1.jq` (below), with `R=16`, for blind same from blind same,
  blind s from blind s, and blind s from blind same, each on the 313 and the
  199: six outputs.

```jq
# claude-447: row 168's read (3 back, every behind, value class blocks 0 1 3, every value class of the group's other items) bound to the trunk class of the word just before the value, in place of its id. For each choice of key blocks for that class (id, each one block, each two, 0 1 2 and 1 2 3), the before set is the classes of the answer's before words (at its nearest place behind a stand) in the group's other items of the source panel $src, ranked by count: c1, c2, c4, call; cown is the class of the prompt's own before word (the control); bnone has no binding (row 167's read). Also per choice: whether the prompt's own before class is in c1, and whether it equals the class of the word before the other group's answer. For each prompt $ix of one panel (input), the token taken, sorted as in kinnear1. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | [0, 1, 3] as $c
| def ck($tok; $bl): if $bl == null then $tok else reduce $bl[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b])) end;
  def ckey($tok): ck($tok; $c);
  def choices: [null, [0], [1], [2], [3], [0,1], [0,2], [0,3], [1,2], [1,3], [2,3], [0,1,2], [1,2,3]];
  def cname($bl): if $bl == null then "id" else $bl | map(tostring) | join("") end;
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  def placew($row; $w):
    ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length - 4) as $a
    | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
    | ([$stands[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
        | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first);
  def beforew($row; $w): placew($row; $w) as $p | if $p == null or $p.k < 1 then null else ($row.prompt + $row.reference[0:3])[$p.k - 1] end;
  def sizes: ["c1", "c2", "c4", "call", "cown"];
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| ($src[0] | map({item: item(.id), g: (.id|split("-")|.[-1]), b: beforew(.; .reference[3])}) | map(select(.b != null))) as $bw
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | ($start - 4) as $a
   | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
   | placew($row; $w) as $ans
   | ([$vals[] | select(.g == $id[-1] and .item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $has
   | [$t[] | ckey(.)] as $tk
   | beforew($row; $w) as $own | beforew($row; $o) as $obef
   | [$bw[] | select(.g == $id[-1] and .item != $it) | .b] as $others
   | def take($bset; $tb):
       ([$stands[] as $s
          | ([range(([$s-$reach, 0] | max); $s) as $k
              | select($has[$tk[$k]|tostring] and ($bset == null or ($k >= 1 and $bset[$tb[$k-1]|tostring])))
              | $k] | last) as $l
          | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
       | {cat: (if $ch == null then "none" else $t[$ch.k] as $tok
                | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
                  elif $isval[$tok|tostring] then "v" else "w" end end),
          rel: (if $ch == null then "none" elif $t[$ch.k] == $w then "right" elif $ans == null then "answer not behind"
                elif $ch.s == $ans.s then "same stand, nearer" elif $ch.d < $ans.d then "other stand, nearer"
                else "other stand, tie" end)};
     {i: $i, g: $id[-1], o: $id[-2], answer_behind: ($ans != null), bnone: take(null; null),
      by_choice: [choices[] as $bl | cname($bl) as $cn
        | ([$others[] | ck(.; $bl)] | group_by(.) | map({b: .[0], n: length}) | sort_by(-.n, .b) | map(.b)) as $ranked
        | (if $own == null then null else ck($own; $bl) end) as $ownc
        | (if $obef == null then null else ck($obef; $bl) end) as $oc
        | [$t[] | ck(.; $bl)] as $tb
        | {blocks: $cn, own_in_c1: ($ownc != null and (($ranked[0:1] | index([$ownc])) != null)),
           own_eq_o: ($ownc != null and $ownc == $oc),
           reads: [[["c1", $ranked[0:1]], ["c2", $ranked[0:2]], ["c4", $ranked[0:4]], ["call", $ranked],
                    ["cown", (if $ownc == null then [] else [$ownc] end)]][]
             | .[0] as $name | ((.[1] | map({(tostring): true}) | add) // {}) as $bset
             | {size: $name} + take($bset; $tb)]}]}]
| . as $pp
| {prompts: length, by_group: tally(.g), answer_behind: tally("\(.g) \(.answer_behind)"),
   bnone: {cat: ($pp | tally("\(.g) \(.bnone.cat)")), a_by_order: ($pp | map(select(.bnone.cat == "a")) | tally("\(.g) \(.o)"))},
   src_before: ([choices[] as $bl | {(cname($bl)): ($bw | group_by(.g) | map({(.[0].g): (map(ck(.b; $bl))
                  | {classes: (unique | length), top: (group_by(.) | map(length) | sort | reverse | .[0:4])})}) | add)}] | add),
   by_choice: ([choices[] | cname(.) as $cn
     | ($pp | map(.g as $g | .o as $ord | .by_choice[] | select(.blocks == $cn) | . + {g: $g, ord: $ord})) as $rows
     | {($cn): {own_in_c1: ($rows | tally("\(.g) \(.own_in_c1)")), own_eq_o: ($rows | tally("\(.g) \(.own_eq_o)")),
                reads: ([sizes[] as $n | {($n): ($rows | map(.g as $g | .ord as $ord | .reads[] | select(.size == $n) | . + {g: $g, ord: $ord})
                  | {cat: tally("\(.g) \(.cat)"), rel: tally("\(.g) \(.rel)"), a_by_order: (map(select(.cat == "a")) | tally("\(.g) \(.ord)"))})}] | add)}}] | add),
   per_prompt: $pp}
```

Checked before this plan, on row 168's hand-built panel and its second
wording, whose job before word differs:
- The id choice gives row 168's reads exactly.
- A block that every before word shares takes the other group's answer,
  even with the prompt's own class, and marks the own class equal to o's.
- With a key where the two wordings' job before words share block 1 but
  not block 3, block 1 (and 0 1) learned on the first wording takes the
  answer on the second. Block 3 (and 1 3) takes nothing.

Expectations, my guesses:

1. Control: the id choice repeats row 168 on blind s's 313 (c1 from blind
   s 244, from blind same 0; cown 307), and bnone repeats row 167 (127, 116,
   70). If it fails, nothing else is quoted (9 in 10).
2. No two- or three-block choice from blind same reaches 100 of blind s's
   313 at c1 or c2 (7 in 10).
3. At least one single block from blind same reaches 100 of blind s's 313 at
   c1 (3 in 10).
4. At least one single block puts the own before class equal to o's in 100
   or more of blind s's 313 (4 in 10).
5. From blind s's own items, every two-block choice except 1 2 reaches at
   least 240 of its 313 at c1, with o at most 30 (6 in 10).
6. Wherever job's answer count is at least 50, job's two statement orders
   are within two to one (8 in 10).

What the count decides:
- **Some choice's c1 or c2 from blind same reaches at least 200 of blind
  s's 313, with o at most 30 and job's orders within two to one.** A held
  before class carries to the other hand's wording. Next is a build plan
  for the read with that choice named: a sheet that tests it on a panel not
  read here, a non-author FIT, a GPU train on wick, and the owner's word
  before the build.
- **Otherwise.** The before word's class does not carry across the
  wordings without letting the other group's answer back in. Next is a
  count of a read whose stand must also follow the question's name, as a
  second anchor.

### Result (2026-11-27)

Plan `23a8b40a560c`. wick host, jq only, `runs/c447/kinbclass1`, program
as committed (`kinbclass1.jq` c2b0689d18f6). No build, no train, no GPU.
Development panels, no bar.

Negatives first:

- **No block choice carries blind same's top before class to blind s.** c1
  from blind same reaches 0 of blind s's 313 for all thirteen choices.
  Blind same's top job before class is never blind s's own before class,
  for any one, two or three blocks. Blind same's top job before word
  differs from blind s's job before words in each of the four key blocks.
- **The best cross read is block 1 at c4: 188 of 313.** In block 1, blind
  same's job before words fall in three classes (228, 16 and 8 places of
  252), and c4 holds all three. The third, two rare words, shares block 1
  with blind s's job before words. It lets the other group's answer back in
  (56) and other values (69): three classes of a 16-class block admit about
  3 in 16 of the vocabulary.
- **In block 1 the prompt's own before class equals the other group's in
  62 of blind s's 313.** So block 1's own-class control falls to 229 (o 32,
  v 47), against 307 with the id.
- Guess 3 failed (no single block reaches 100 at c1 from blind same: 0).
  Guess 4 failed (the most own-equals-o is 62, in block 1, not 100).
- Thirteen choices tried on development panels. A pointer holds one
  before word; c2, c4 and call are wider than a slot. The value set is a
  short value list. o, s and x named by how the ids relate. Ids and counts
  only.

What the read takes on blind s's 313, by key blocks for the before class:

| before class | from blind same: c1 a | c2 a | c4 a (o, v) | from blind s: c1 a (o) | own class = o's |
|---|---|---|---|---|---|
| id (row 168) | 0 | 29 | 32 (60, 10) | 244 (0) | 1 |
| block 0 | 0 | 28 | 31 (231, 25) | 244 (0) | 1 |
| block 1 | 0 | 17 | 188 (56, 69) | 190 (22) | 62 |
| block 2, or blocks 1 2 | 0 | 25 | 44 (60, 73) | 244 (0) | 2 |
| block 3 | 0 | 29 | 33 (57, 47) | 244 (0) | 2 |
| blocks 0 1, 0 2, 0 3, 1 3, 2 3, 0 1 2, 1 2 3 | 0 | 29 | 32 (57 to 60, 10 to 26) | 244 (0) | 1 |

Job's two orders with block 1, c4 from blind same: 83 / 88. Non-value
words take up to 51 reads at c4 from blind same (blocks 3, 0 1, 0 3, 1 3).

Other runs:
- bnone repeats row 167 (127, 116, 70). The own-class control reaches 307
  for every choice except blocks 1 (229) and 2 or 1 2 (301).
- Blind same from its own items: c1 reaches 283 of its 313 for every
  choice except blocks 0 (280), 1 (269) and 3 (277). One block lets o back
  in at c2 (block 0: 126).
- Blind s's 199 exact (all home): c1 reaches 189 from either panel for
  every choice except block 0 (179). Home's top before word is shared by the
  two wordings.

The answer's before words in the source panels, job places (of 252):
- blind same: 4 words (228, 16, 4, 4); 3 classes in block 1 or 2.
- blind s: 3 words (244, 4, 4); all one class in block 1.

Guesses:

1. Control, the id choice repeats row 168 and bnone row 167: held (244, 0,
   307; 127, 116, 70).
2. No two- or three-block choice from blind same reaches 100 at c1 or c2:
   held (29 at most).
3. At least one single block from blind same reaches 100 at c1: failed (0
   for each).
4. At least one single block puts the own class equal to o's in 100 or
   more: failed (62, block 1).
5. From blind s's own items, every two-block choice except 1 2 reaches 240
   at c1 with o at most 30: held (244, o 0, for each; 1 2 too).
6. Job's orders within two to one wherever job's answer count is at least
   50: held.

Reading:
- The trunk key does not put the two wordings' job before words together.
  Blind same's top one differs from blind s's in each of the four blocks,
  so no class of one to three blocks holds both. Only two rare words of
  blind same (8 of 252 places) share block 1 with blind s's, and reading
  through them lets o and other values in. Within one wording, every class
  choice of two or more blocks reads as the id does (244 on blind s, 283 on
  blind same).
- Home is not the problem: its top before word is shared by the wordings
  (189 of the 199 exact from either panel).
- By the plan's rule (otherwise), the next count adds a second anchor: the
  read's stand must also follow the question's name. It asks whether the
  question's own words, which a row learned on either wording would hold,
  tell the answer from the other group's answer where the before word
  cannot.

## The class read with a second anchor from the question: plan and expectations (2026-11-27)

After the owner's "Plan name-anchor count", following row 169. Written and
committed before any count on wick.

Rows 168 and 169 bound the class read to the word before the value. That
word tells the answer from the other group's answer within one wording,
but not across the two, by id or by trunk class. This count binds the read
to the question instead. The 3-back anchor stands twice before the question
(once per statement), and the read takes the nearest value behind either
stand. Here, a second question token picks which of the two stands the
read uses.

Row 125 found the grammar's question names the asked statement. On blind
same, the question tokens 1541 and 2097 stand at exactly one earlier place
on 256 and 176 rows, at the opening of the asked role's statement, with the
value 2 places after. A read that picks its stand by such a token holds no
word learned from a wording. If blind s's question repeats a word of the
asked statement, the read carries to the other hand.

Checked before this plan (ids and places only, all 512 prompts of each
panel):
- The 3-back anchor has exactly two earlier stands on every prompt.
- It stands 17 to 24 places after the later stand on both panels.
- The stands are 19 to 36 places apart on blind same and 20 to 42 on blind
  s.
- On blind s's 313 misses the answer stands behind a stand on 308. Row
  167's read took a nearer value behind the other stand, or tied, on 145,
  and a nearer value behind the answer's own stand on 36.

The count:
- **The question's tokens.** The K places before the 3-back anchor, the
  three places after it, and the reply's first three ids, for K = 4 (q4) or
  8 (q8). The anchor's own token is left out.
- **A token that names a statement.** One of the question's tokens that
  stands at exactly one place before those K. It picks the anchor's first
  stand after that place, within 32.
- **The read.**
  - If the question picks exactly one stand, the nearest token behind it
    whose value class (blocks 0 1 3) is in the value set.
  - Strict: the read takes nothing if the question picks no stand or both.
  - Loose: the read falls back to every stand then (row 167's read).
  - Sorted as in row 166.
- **Controls.**
  - bnone is row 167's read.
  - right reads behind the answer's own stand only: the most a picked
    stand can give.
- **Tallies.** How many of the question's tokens name a statement. Whether
  the question picks none, both, or one stand, and whether that one is the
  answer's. The naming tokens' ids, top 8 by group.
- **Panels.** Blind s and blind same, each on the 313 and the 199. No
  source panel: nothing is learned from a panel.

Negatives first:

- A count over ids, not a read. Nothing is trained or built.
- Where the question starts is not known from ids. q4 and q8 are two
  guesses at its span. q8 starts 9 to 16 places after the later stand and
  can take the end of the second statement as question.
- "Stands at exactly one earlier place" is by token equality. A word the
  question shares with both statements names neither.
- The pick is the first stand after the naming place. A statement that
  puts its name before the role word would pick the wrong stand.
- The read behind a stand reaches 16 places back and can reach into the
  other statement.
- The value set is a short value list (row 167). o, s and x named by how
  the ids relate. Development panels read many times, same-lab work, no
  bar. Ids and counts only.

Plan, wick host, jq only, a new folder `runs/c447/kinqname1`:
- Panels, prompt sets and key as rows 163 to 169.
- `kinqname1.jq` (below), with `R=16`, for blind s and blind same, each on
  the 313 and the 199: four outputs.

```jq
# claude-447: row 167's read (3 back, every behind, value class blocks 0 1 3, every value class of the group's other items) with a second anchor from the question. The question's tokens are the K places before the 3-back anchor, the places after it and the reply's first three ids (K = 4 or 8), other than the anchor's own token. One names a statement if it stands at exactly one place before those K; it picks the anchor's first stand after that place, within 32. The read takes the nearest value-class token behind the one stand the question picks (strict: none if it picks none or both; loose: every stand then). Controls: bnone (row 167's read) and right (behind the answer's own stand only). For each prompt $ix of one panel (input), the token taken, sorted as in kinnear1. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | [0, 1, 3] as $c
| def ckey($tok): reduce $c[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | ($start - 4) as $a
   | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $stands
   | ([$stands[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
        | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ans
   | ([$vals[] | select(.g == $id[-1] and .item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $has
   | [$t[] | ckey(.)] as $tk
   | def take($ss):
       ([$ss[] as $s
          | ([range(([$s-$reach, 0] | max); $s) as $k | select($has[$tk[$k]|tostring]) | $k] | last) as $l
          | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
       | {cat: (if $ch == null then "none" else $t[$ch.k] as $tok
                | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
                  elif $isval[$tok|tostring] then "v" else "w" end end),
          rel: (if $ch == null then "none" elif $t[$ch.k] == $w then "right" elif $ans == null then "answer not behind"
                elif $ch.s == $ans.s then "same stand, nearer" elif $ch.d < $ans.d then "other stand, nearer"
                else "other stand, tie" end)};
     def picks($K):
       ($a - $K) as $q0
       | ([range($q0; $start + 3) as $j | select($j != $a and $t[$j] != $t[$a]) | $t[$j]] | unique) as $qt
       | [$qt[] as $q | [range(0; $q0) as $j | select($t[$j] == $q) | $j] as $ps
          | select(($ps | length) == 1) | $ps[0] as $p
          | {q: $q, p: $p, s: ([$stands[] | select(. > $p and . <= $p + 32)] | first)}] as $named
       | {named: $named, picked: ([$named[] | .s | select(. != null)] | unique)};
     {i: $i, g: $id[-1], o: $id[-2], answer_behind: ($ans != null),
      bnone: take($stands), right: (if $ans == null then {cat: "none", rel: "none"} else take([$ans.s]) end),
      by_span: [[4, 8][] as $K | picks($K) as $pk
        | {span: "q\($K)", nq: ($pk.named | length), qtoks: [$pk.named[].q],
           pick: (if ($pk.picked|length) == 0 then "none" elif ($pk.picked|length) > 1 then "both"
                  elif $ans != null and $pk.picked[0] == $ans.s then "one, right" else "one, wrong" end),
           strict: (if ($pk.picked|length) == 1 then take($pk.picked) else {cat: "none", rel: "none"} end),
           loose: (if ($pk.picked|length) == 1 then take($pk.picked) else take($stands) end)}]}]
| . as $pp
| def sumread(f): {cat: tally("\(.g) \((f | .cat))"), rel: tally("\(.g) \((f | .rel))"), a_by_order: (map(select((f | .cat) == "a")) | tally("\(.g) \(.o)"))};
  {prompts: length, by_group: tally(.g), answer_behind: tally("\(.g) \(.answer_behind)"),
   bnone: ($pp | sumread(.bnone)), right: ($pp | sumread(.right)),
   by_span: ([["q4", "q8"][] as $sp | ($pp | map(.g as $g | .o as $ord | .by_span[] | select(.span == $sp) | . + {g: $g, o: $ord})) as $rows
     | {($sp): {nq: ($rows | tally("\(.g) \(if .nq > 2 then "3+" else .nq end)")), pick: ($rows | tally("\(.g) \(.pick)")),
                qtoks: ($rows | map(.g as $g | .qtoks[] | "\($g) \(.)") | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:8]),
                strict: ($rows | sumread(.strict)), loose: ($rows | sumread(.loose))}}] | add),
   per_prompt: $pp}
```

Checked before this plan, on hand-built panels (two statements, each
opening with a role word, and a question):
- When the question repeats the asked statement's role word, q4 picks the
  answer's stand and takes the answer, where bnone takes the other group's
  answer at a tie.
- When the question's role word stands in neither statement, strict takes
  nothing and loose gives bnone's read.
- When both statements open with the same word, that word names neither
  statement. On these short panels q8 takes the second statement's opening
  as question, the risk named above.

Expectations, my guesses:

1. Control: bnone repeats row 167 on blind s's 313 (127, 116, 70), and
   right reaches 272: row 167's 127, plus the 145 where the other stand was
   nearer or tied. If either fails, nothing else is quoted (9 in 10).
2. On blind same's 313, q4 picks exactly one stand on at least 250, and
   that stand is the answer's on at least 9 in 10 of those (6 in 10).
3. On blind s's 313, q4 picks the answer's stand on at most 150 (5 in 10).
4. With q4 strict on blind s's 313, the other group's answer takes at most
   30 (6 in 10).
5. q8 picks both stands more often than q4 on each panel (6 in 10).
6. Wherever job's answer count is at least 50, job's two statement orders
   are within two to one (8 in 10).

What the count decides:
- **q4 or q8, strict or loose, reaches at least 200 of blind s's 313, with
  o at most 30 and job's orders within two to one.** The question's own
  word picks the asked statement on the other hand's wording too. Next is a
  build plan for the read with both anchors: a sheet that tests it on a
  panel not read here, a non-author FIT, a GPU train on wick, and the
  owner's word before the build.
- **Otherwise, with right at 272.** Picking the stand would carry the read,
  but the question's word does not pick it on blind s. Next is a count of
  how blind s's question names the asked statement. For the asked statement
  and the other, it counts which question tokens stand in each, by id and
  by trunk class, and the pairs of question and statement tokens across
  items. It asks whether the link is a word the two share, or a pair of
  words a row would have to hold.

### Result (2026-11-27)

Plan `00d337422445`. wick host, jq only, `runs/c447/kinqname1`, program as
committed (`kinqname1.jq` 575ba7b9a502). No build, no train, no GPU.
Development panels, no bar.

Negatives first:

- **Guess 1 failed on the right control: 235 of blind s's 313, not 272.**
  bnone repeats row 167 exactly (127, 116, 70). The plan says nothing else
  is quoted after a failed control. So I checked the instrument first, in
  an added read not in the plan (`kinqdiag1.jq`, in
  `runs/c447/kinqname1/diag`).
  - Behind the answer's own stand, a value-class token stands nearer than
    the answer on 73 of the 313. That is exactly right's 73 misses; 5 more
    have no answer behind a stand.
  - The program reads as planned; my 272 was wrong. It counted only row
    167's 36 "same stand, nearer". Where row 167 read the other stand, 37
    more prompts also have a nearer value behind the answer's own stand.
  - With the instrument cleared and no read near the bar, I quote the rest
    below, read after a failed guess 1.
- **No read reaches 200 of blind s's 313.** q4 strict reaches 21 and loose
  101; q8 strict 49 and loose 104. Loose stays below bnone's 127.
- **On blind s the question picks the answer's stand on 26 of 313 (q4) and
  65 (q8).** q4 picks no stand on 225 and the other stand on 62. With q4
  strict the other group's answer takes 48 (guess 4 failed: at most 30).
- **On blind s the question's naming tokens stand after the second stand,
  for either asked statement** (the added read). Of 303 naming places
  (q4):
  - 212 stand after the second stand;
  - 62 in the other statement;
  - 26 in the asked statement before its value;
  - 3 where the answer stands behind no stand.
  On blind same, 370 of 395 stand in the asked statement before its value.
- Picking the nearest stand on either side does not mend it (the added
  read): on blind s it picks the answer's stand on 68 of 313.
- q4 and q8 are guesses at the question's span. The value set is a short
  value list. o, s and x named by how the ids relate. Ids and counts only.

What the read takes on each panel's 313:

| read | blind s: a | o | v | none | blind same: a | o | v | none |
|---|---|---|---|---|---|---|---|---|
| bnone (row 167) | 127 | 116 | 70 | 0 | 127 | 116 | 70 | 0 |
| right (control) | 235 | 19 | 54 | 5 | 235 | 19 | 54 | 5 |
| q4 strict | 21 | 48 | 19 | 225 | 197 | 17 | 51 | 48 |
| q4 loose | 101 | 141 | 71 | 0 | 214 | 38 | 61 | 0 |
| q8 strict | 49 | 68 | 32 | 164 | 201 | 19 | 45 | 48 |
| q8 loose | 104 | 139 | 70 | 0 | 219 | 38 | 56 | 0 |

Which stand the question picks, on each panel's 313:

| pick | blind s, q4 | blind s, q8 | blind same, q4 | blind same, q8 |
|---|---|---|---|---|
| the answer's stand | 26 | 65 | 253 | 255 |
| the other stand | 62 | 84 | 12 | 10 |
| both | 0 | 5 | 4 | 48 |
| none | 225 | 159 | 44 | 0 |

The naming tokens, q4, by id and times: blind same job 435 (168), 1541
(128), home 315 (57), 2097 (35); blind s job 1541 (128), 435 (102), 960
(19), 500 (15), home 2097 (22), 960 (11).

Blind s's 199 exact (all home): q4 picks the answer's stand on 193, on
both panels, and strict reaches 149, the right control's 149. Token 315
is a q4 naming token on all 199, on both panels. Among the 313 it names
on all 57 home prompts of blind same and on none of blind s's 57.

Guesses:

1. Control, bnone repeats row 167 and right reaches 272: failed. bnone
   held; right is 235, and the added read shows the program right and my
   expectation wrong.
2. On blind same's 313, q4 picks one stand on at least 250, the answer's
   on 9 in 10 of those: held (265; 253 the answer's).
3. On blind s's 313, q4 picks the answer's stand on at most 150: held (26).
4. With q4 strict on blind s, o at most 30: failed (48).
5. q8 picks both stands more often than q4 on each panel: held (blind s 0
   to 5, blind same 4 to 48).
6. Job's orders within two to one wherever job's answer count is at least
   50: held.

Reading:
- On the grammar's wording, the question's own word picks the asked
  statement. q4 picks the answer's stand on 253 of blind same's 313, and q8
  strict reads 201, near the right control's 235.
- On blind s, a question token that stands once before the question
  mostly stands after the second stand (212 of 303 places), the same for
  either asked statement, so it picks no stand. Whether blind s's job
  statements hold a question word that also stands elsewhere is not
  counted here.
- Home's word carries where blind s repeats it. On the 199 exact, token
  315 names a statement on all 199 and q4 picks the answer's stand on 193.
  On blind s's 57 missed home prompts, 315 names none.
- Rows 168 to 170 agree. On blind s's job statements, neither the word
  before the value (by id, row 168; by trunk class, row 169) nor a
  question word standing once before the question (by id, this row) ties
  the read to the grammar's wording.
- By the plan's rule (otherwise; right at 235, not 272), the next count
  asks how blind s's question names the asked job statement. It counts
  which question and statement tokens stand in each statement, by id and by
  trunk class. It also counts whether a pair of question and statement
  words recurs across items, which a row would have to hold.

The added read, not in the plan, run after the count on blind s's and
blind same's 313 (`kinqdiag1.jq` 97149c1fb83a, wick
`runs/c447/kinqname1/diag`, same key and `R=16`):

```jq
# claude-447, an added read not in the plan of 00d337422445: (1) the right control checked prompt by prompt: where bnone read the other stand and right does not take the answer, whether a value-class token stands behind the answer's own stand nearer than the answer; (2) where the q4 question tokens that name a statement stand, against the anchor's two stands and the answer's place, and what picking the nearest stand on either side would give. Ids and places only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | [0, 1, 3] as $c
| def ckey($tok): reduce $c[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def item($id): $id | split("-") | .[0:-3] | join("-");
  . as $panel
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| [$ix[0][] as $i | $panel[$i] as $row
   | ($row.prompt + $row.reference[0:3]) as $t | ($row.prompt|length) as $start
   | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | ($start - 4) as $a | ($a - 4) as $q0
   | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $st
   | ([$st[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
        | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ans
   | ([$vals[] | select(.g == $id[-1] and .item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $has
   | (if $ans == null then null else [range($ans.k + 1; $ans.s) as $k | select($has[ckey($t[$k])|tostring]) | $k] end) as $nearer
   | ([range($q0; $start + 3) as $j | select($j != $a and $t[$j] != $t[$a]) | $t[$j]] | unique) as $qt
   | [$qt[] as $q | [range(0; $q0) as $j | select($t[$j] == $q) | $j] as $ps | select(($ps | length) == 1) | $ps[0]] as $named
   | ([$named[] as $p | $st | min_by((. - $p) | if . < 0 then -. else . end)] | unique) as $pn
   | {g: $id[-1], answer: (if $ans == null then "not behind" elif $ans.s == $st[0] then "behind the first stand" else "behind the second stand" end),
      value_nearer_own_stand: (if $ans == null then "n/a" else ($nearer | length > 0) end),
      places: [$named[] as $p | (if $p < $st[0] then "before the first stand" elif $p < $st[1] then "between the stands" else "after the second stand" end)
               + (if $ans == null then "" elif $p < $ans.k then ", before the answer" else ", after the answer" end)],
      pick_nearest: (if ($pn | length) == 0 then "none" elif ($pn | length) > 1 then "both"
                     elif $ans != null and $pn[0] == $ans.s then "one, right" else "one, wrong" end)}]
| {prompts: length, answer: tally("\(.g) \(.answer)"), value_nearer_own_stand: tally("\(.g) \(.value_nearer_own_stand)"),
   places: (map(.g as $g | .answer as $an | .places[] | "\($g) \($an): \(.)") | group_by(.) | map({(.[0]): length}) | add),
   pick_nearest: tally("\(.g) \(.pick_nearest)")}
```

## The question's link to the asked statement: plan and expectations (2026-11-27)

After the owner's "Plan question-link count", following row 170. Written
and committed before any count on wick.

Row 170 picked the read's stand by a question token that stands at exactly
one earlier place. On blind same that picks the asked statement (253 of
313 at q4). On blind s it picks it on 26: blind s's naming tokens stand
after the second stand, for either asked statement. This count asks how
blind s's question could name the asked statement instead. It tries three
links, from a word the two share to a pair a row would have to hold:
- **A shared word.** A question id that stands in one statement and not
  the other, at any count.
- **A shared trunk class.** The same with the trunk class of the question
  token and of the statement tokens, for each of row 169's twelve block
  choices.
- **A pair.** A question token and a statement token that go together
  across the other bases, with the statement token in the asked statement.
  Learned on blind s's own wording or on blind same's.

Checked before this plan (ids and places only, all 512 prompts of each
panel):
- Each panel has 64 items: 32 bases of 2 swaps each, 16 prompts per base.
  Both panels hold the same id at every index.
- A region as wide as the stands' gap fits before the first stand on only
  117 of blind s's 512 prompts and 80 of blind same's. So the first region
  is every place before the first stand.

The count:
- **Regions.** A: the places before the 3-back anchor's first stand. B:
  the places between its two stands. The asked region is the one whose
  stand the answer stands behind, by row 170's rule. A prompt with no
  answer behind a stand is left out of learning.
- **The question's tokens.** As row 170: the K places before the anchor
  (K = 4, q4, or 8, q8), the three places after it and the reply's first
  three ids, other than the anchor's token.
- **Shared.** For a key (the id, or the trunk class of one of row 169's
  twelve block choices), a question key that stands in exactly one region
  picks that region's stand. Keys in both regions, or in neither, pick
  both or none.
- **Pair.** Learned by ids over a learning panel's prompts from the other
  31 bases; the read's base, both swaps, is left out.
  - Each prompt adds 1 to a pair (question token, statement token) when the
    statement token stands in the asked region only, and takes 1 when it
    stands in the other only.
  - The read picks the region of the pair with the best positive score:
    both on a tie, none when no score is positive.
  - Learned on the read panel itself (own) and on blind same (same).
  - The group is not in the pair's key. Keyed by the asked group, any
    question token would pair with the job statement's words, and the id's
    label, not the question, would pick.
- **The read.** Row 170's: the nearest value-class token behind the one
  picked stand. Strict reads nothing on both or none; loose falls back to
  every stand.
- **Controls.** bnone (row 167) and right, as in row 170.
- **Tallies.** For each read: what it takes, and what the question picks.
  Where each q4 question id stands: in the asked statement only, the other
  only, both, or neither. The top asked-only ids, and the q4 tokens by
  group. For the pair reads: the deciding pairs, and whether the question
  token and the statement token are the same id.
- **Panels.** Blind s and blind same, each on the 313 and the 199.

Negatives first:

- A count over ids, not a read. Nothing is trained or built.
- The regions are places, not statements. A holds anything before the
  first statement; B can hold the end of the first statement.
- The own pair read learns on the panel it reads, other bases only. If the
  wording is fixed across bases, it is a ceiling for a row learned on that
  wording, not a held-out result.
- One pick rule for pairs: the best single pair. Pairs by id only, not by
  class.
- q4 and q8 are guesses at the question's span (row 170). Development
  panels read many times, same-lab work, no bar. The value set is a short
  value list. Ids and counts only.

Plan, wick host, jq only, a new folder `runs/c447/kinqlink1`:
- Panels, prompt sets and key as rows 163 to 170; blind same's panel also
  as `lsame`.
- `kinqlink1.jq` (below), with `R=16`, for blind s and blind same, each on
  the 313 and the 199: four outputs.

```jq
# claude-447: which question tokens stand in which statement, and row 167's read with its stand picked by the question through a shared id, a shared trunk class, or a learned pair. Regions: A, the places before the 3-back anchor's first stand; B, the places between its two stands. The question's tokens: the K places before the anchor, the places after it and the reply's first three ids (K = 4 or 8), other than the anchor's own token. Shared (key: the id or one of twelve trunk classes): a question key that stands in exactly one region picks that region's stand; both regions or neither otherwise. Pair (ids, no group): over a learning panel's other bases (both swaps left out), a pair (question token, token in exactly one region) adds 1 for each prompt where that token stands in the asked region only and takes 1 where it stands in the other only; the read picks the region of the best positive pair, both on a tie. The read takes the nearest value-class token behind the picked stand (strict: none if both or none; loose: every stand then). Controls: bnone (row 167) and right. For each prompt $ix of one panel (input); pairs learned on the input panel (own) and on $lsame (blind same). Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
def set(f): map(f | tostring) | map({(.): true}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | [0, 1, 3] as $c
| def blocks($tok; $bs): reduce $bs[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def ckey($tok): blocks($tok; $c);
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def base($id): $id | split("-") | .[0:-4] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  def geo:
    (.prompt + .reference[0:3]) as $t | (.prompt|length) as $start | ($start - 4) as $a | .reference[3] as $w
    | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $st
    | ([$st[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
         | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ans
    | {t: $t, st: $st, ans: $ans, b: base(.id),
       A: [$t[range(0; $st[0])]], B: [$t[range($st[0] + 1; $st[1])]],
       Q: ([4, 8] | map(. as $K | [range($a - $K; $start + 3) as $j | select($j != $a and $t[$j] != $t[$a]) | $t[$j]] | unique))};
  def learn($rows; $qi):
    reduce ($rows[] | select(.ans != null) | . as $r
            | (if $r.ans.s == $r.st[0] then 1 else -1 end) as $sa
            | (($r.A | unique) - ($r.B | unique)) as $wa | (($r.B | unique) - ($r.A | unique)) as $wb
            | $r.Q[$qi][] as $q
            | (($wa[] | {k: "\($q) \(.)", s: $sa}), ($wb[] | {k: "\($q) \(.)", s: (0 - $sa)}))
            | . + {b: $r.b}) as $e
      ({T: {}, U: {}}; .T[$e.k] += $e.s | .U[$e.b][$e.k] += $e.s);
  def pairpick($r; $qi; $tab):
    (($r.A | unique) - ($r.B | unique)) as $wa | (($r.B | unique) - ($r.A | unique)) as $wb
    | ($tab.U[$r.b] // {}) as $u
    | def sc($k): (($tab.T[$k] // 0) - ($u[$k] // 0));
      ([$r.Q[$qi][] as $q | $wa[] as $w | "\($q) \($w)" as $k | {k: $k, s: sc($k), same: ($q == $w)}] | max_by(.s) // {s: 0}) as $ba
    | ([$r.Q[$qi][] as $q | $wb[] as $w | "\($q) \($w)" as $k | {k: $k, s: sc($k), same: ($q == $w)}] | max_by(.s) // {s: 0}) as $bb
    | if ([$ba.s, $bb.s] | max) <= 0 then {picked: [], by: null}
      elif $ba.s == $bb.s then {picked: $r.st, by: null}
      elif $ba.s > $bb.s then {picked: [$r.st[0]], by: $ba} else {picked: [$r.st[1]], by: $bb} end;
  def sharedpick($r; $qi; $kf):
    def kk: if $kf == null then . else blocks(.; $kf) end;
    ($r.A | set(kk)) as $fa | ($r.B | set(kk)) as $fb
    | [$r.Q[$qi][] | kk | tostring | {a: ($fa[.] // false), b: ($fb[.] // false)}] as $m
    | (if any($m[]; .a and (.b | not)) then [$r.st[0]] else [] end) + (if any($m[]; .b and (.a | not)) then [$r.st[1]] else [] end);
  def plabel($r; $picked):
    if ($picked|length) == 0 then "none" elif ($picked|length) > 1 then "both"
    elif $r.ans != null and $picked[0] == $r.ans.s then "one, right" else "one, wrong" end;
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| ($panel | map(geo)) as $G | ($lsame[0] | map(geo)) as $GS
| [[0, 1][] as $qi | {own: learn($G; $qi), same: learn($GS; $qi)}] as $tabs
| [null, [0], [1], [2], [3], [0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3], [0, 1, 2], [1, 2, 3]] as $keys
| [$ix[0][] as $i | $panel[$i] as $row | $G[$i] as $r
   | $r.t as $t | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | $r.ans as $ans
   | ([$vals[] | select(.g == $id[-1] and .item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $has
   | [$t[] | ckey(.)] as $tk
   | def take($ss):
       ([$ss[] as $s
          | ([range(([$s-$reach, 0] | max); $s) as $k | select($has[$tk[$k]|tostring]) | $k] | last) as $l
          | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
       | {cat: (if $ch == null then "none" else $t[$ch.k] as $tok
                | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
                  elif $isval[$tok|tostring] then "v" else "w" end end)};
     def read($picked):
       {pick: plabel($r; $picked),
        strict: (if ($picked|length) == 1 then take($picked) else {cat: "none"} end),
        loose: (if ($picked|length) == 1 then take($picked) else take($r.st) end)};
     (if $ans == null then null elif $ans.s == $r.st[0] then [$r.A, $r.B] else [$r.B, $r.A] end) as $ao
     | {i: $i, g: $id[-1], o: $id[-2],
        bnone: take($r.st), right: (if $ans == null then {cat: "none"} else take([$ans.s]) end),
        where: (if $ao == null then [] else ($ao[0] | set(.)) as $fs | ($ao[1] | set(.)) as $fo
                | [$r.Q[0][] | tostring as $q | {q: $q, place: (if $fs[$q] and ($fo[$q] | not) then "asked only"
                     elif $fo[$q] and ($fs[$q] | not) then "other only" elif $fs[$q] then "both" else "neither" end)}] end),
        shared: [[0, 1][] as $qi | $keys[] as $kf
          | {span: ["q4", "q8"][$qi], key: (if $kf == null then "id" else ($kf | map(tostring) | join(" ")) end)} + read(sharedpick($r; $qi; $kf))],
        pair: [[0, 1][] as $qi | ["own", "same"][] as $src | pairpick($r; $qi; $tabs[$qi][$src]) as $pp
          | {span: ["q4", "q8"][$qi], src: $src, by: $pp.by} + read($pp.picked)]}]
| . as $pp
| def sumread(f): {cat: tally("\(.g) \((f | .cat))"), a_by_order: (map(select((f | .cat) == "a")) | tally("\(.g) \(.o)"))};
  def sumsel: {pick: tally("\(.g) \(.pick)"), strict: sumread(.strict), loose: sumread(.loose)};
  {prompts: length, by_group: tally(.g), bnone: sumread(.bnone), right: sumread(.right),
   q4_tokens: ([$pp[] | .g as $g | $G[.i].Q[0][] | "\($g) \(.)"] | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:16]),
   where_q4: ([$pp[] | .g as $g | .where[] | "\($g) \(.place)"] | group_by(.) | map({(.[0]): length}) | (add // {})),
   asked_only_q4: ([$pp[] | .g as $g | .where[] | select(.place == "asked only") | "\($g) \(.q)"] | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:8]),
   shared: ([$pp[] | .g as $g | .o as $ord | .shared[] | . + {g: $g, o: $ord}] | group_by(.span + " " + .key)
            | map({key: (.[0].span + " " + .[0].key), value: sumsel}) | from_entries),
   pair: ([$pp[] | .g as $g | .o as $ord | .pair[] | . + {g: $g, o: $ord}] | group_by(.span + " " + .src)
          | map({key: (.[0].span + " " + .[0].src), value: (sumsel + {
              same_word: tally("\(.g) \(if .by == null then "no pair" else .by.same end)"),
              top_pairs: (map(select(.by != null) | "\(.g) \(.by.k)") | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:8])})})
          | from_entries),
   per_prompt: $pp}
```

Checked before this plan, on hand-built panels: two bases of two swaps,
both orders and both groups, with values that recur across items.
- **Grammar's wording** (the question repeats the role word). The id, the
  class keys with blocks 0 and 1, and both pair reads pick the answer's
  statement and take the answer on 16 of 16. bnone takes the other group's
  answer at the tie on 8.
- **Paraphrased role word in the question.** The id picks none. The pair
  learned on the paraphrased panel's other base takes the answer on 16,
  through the paraphrase pair. The pair learned on the grammar's panel
  picks none at q4.
- **Test key that gives the paraphrase the role word's trunk class.** The
  class keys with blocks 0 and 1 take the answer. Block 0 alone collides
  with other tokens and picks both.
- On these short panels q8 takes the second statement as question, row
  170's named risk.
- On a 512-row synthetic panel of 46-token prompts the program runs in 4
  seconds.

Expectations, my guesses:

1. Control: bnone and right repeat row 170 on blind s's 313: 127, 116, 70
   and 235, 19, 54, 5. If either fails, nothing else is quoted (9 in 10).
2. On blind same's 313, the shared id at q4 picks exactly one region on at
   least 250, and the answer's on at least 9 in 10 of those (5 in 10).
3. On blind s's 313, the shared id at q4 picks the answer's region on at
   most 80 (6 in 10).
4. On blind s's 313 at q4, no class key of two or more blocks picks the
   answer's region more than 50 times beyond the id (6 in 10).
5. On blind s's 313 at q4, each single-block key picks both regions on at
   least 150 (6 in 10).
6. The pair learned on blind s's other bases picks the answer's region on
   at least 200 of blind s's 313 at q4 (5 in 10).
7. The pair learned on blind same picks the answer's region on at most 60
   of blind s's 313 at q4 (5 in 10).
8. Wherever job's answer count is at least 50, job's two statement orders
   are within two to one (8 in 10).

What the count decides:
- **A class key of two or more blocks, or the pair learned on blind same,
  reaches at least 200 of blind s's 313 (q4 or q8, strict or loose), with o
  at most 30 and job's orders within two to one.** A link the grammar's
  wording teaches carries to blind s. Next is a build plan for the read
  with that link: a sheet that tests it on a panel not read here, a
  non-author FIT, a GPU train on wick, and the owner's word before the
  build.
- **Otherwise, the pair learned on blind s's other bases reaches it on the
  same terms.** The link is a pair of words a row must hold, and blind s's
  wording teaches it, not the grammar's. Next is a plan for a count of
  whether the D87 corpus holds the deciding pairs near each other. That
  count is a Rust host count on wick, so it is a build: plan first, then
  the owner's word.
- **Otherwise.** No shared word, class or pair in the span tells blind s's
  two statements apart. Next is a count of whether blind s's job and home
  questions differ at all, inside the span and before it, by id across
  bases.

### Result (2026-11-27)

Plan `dfa29ccfed1e`. wick host, jq only, `runs/c447/kinqlink1`, program as
committed (`kinqlink1.jq` db6ece795c9f). The summaries are counts read
from the four outputs. No build, no train, no GPU. Development panels, no
bar. The control held: bnone and right repeat row 170 on blind s's 313
(127, 116, 70 and 235, 19, 54, 5).

Negatives first:

- **The link is a pair that blind s's own wording teaches, not the
  grammar's.** Learned on blind s's other bases, the pair read picks the
  answer's statement on 303 of blind s's 313 at q4. It takes the answer on
  235 with the other group's answer 19: the right control's 235 and 19
  exactly.
  - Learned on blind same, the same read picks the job statement on 98 of
    the 256 job prompts and the other statement on 131. It takes the
    answer on 112 (o 118), below bnone's 127.
  - The 303 is a ceiling, not a held-out result: the own read learns on
    the panel it reads, other bases only.
- **No shared word or trunk class carries the read.** On blind s's 313 at
  q4, the shared id takes the answer on 95 (o 116). The best class key of
  two or more blocks takes 91 (blocks 1 2 3, o 110). No shared read
  reaches 200, strict or loose.
- **The shared reads lean to one statement order, on both panels.** That
  fails guess 8. On blind s the shared id at q4 takes job's answer 19
  times in the forward order and 58 in the reverse; on blind same, 15 and
  80. The pair reads keep the orders level (96 and 96).
- Guesses 2, 3, 5 and 7 failed too (below).
- The regions are places. One pair pick rule. Several pairs can tie at the
  best score (any job-only question token with the same statement token),
  and jq's `max_by` keeps one, so a named deciding pair is the one kept.
  The value set is a short value list. Ids and counts only.

What each read takes on blind s's 313:

| read | q4: answer's statement picked | a | o | q8: picked | a | o |
|---|---|---|---|---|---|---|
| bnone (row 167) | | 127 | 116 | | 127 | 116 |
| right (control) | | 235 | 19 | | 235 | 19 |
| shared id, strict | 115 | 95 | 116 | 106 | 83 | 98 |
| shared id, loose | | 121 | 127 | | 124 | 124 |
| class, blocks 1 2 3, strict | 111 | 91 | 110 | 77 | 58 | 82 |
| pair learned on blind same, strict | 141 | 112 | 118 | 118 | 99 | 141 |
| pair learned on blind same, loose | | 119 | 129 | | 104 | 148 |
| pair learned on blind s's other bases | 303 | 235 | 19 | 285 | 224 | 31 |

What the question picks at q4:

| read | panel | answer's statement | other | both | none |
|---|---|---|---|---|---|
| shared id | blind s | 115 | 146 | 52 | 0 |
| pair learned on blind same | blind s | 141 | 139 | 32 | 1 |
| pair learned on blind s's other bases | blind s | 303 | 10 | 0 | 0 |
| shared id | blind same | 150 | 5 | 158 | 0 |
| pair, either source | blind same | 303 | 10 | 0 | 0 |

The single-block keys on blind s at q4 pick both statements on 61, 90, 110
and 10 (blocks 0 to 3).

Where the question's q4 ids stand, over all question places of the 313:

| panel, group | asked only | other only | both | neither |
|---|---|---|---|---|
| blind s, job | 264 | 313 | 856 | 961 |
| blind s, home | 63 | 62 | 190 | 231 |
| blind same, job | 724 | 258 | 856 | 556 |
| blind same, home | 168 | 53 | 190 | 135 |

- On blind same the top asked-only ids are job 1541 (248), 435 (232), 714
  (126), 652 (118) and home 2097 (55), 315 (55).
- On blind s they are job 714 (126), 652 (118) and home 714 (30), 652
  (27). On blind s, 1541 and 435 stand in neither statement.
- 2997, 1541, 435, 714 and 652 stand in all 256 job questions on both
  panels.

The deciding pairs at q4, on the 313:

- **Blind s, learned on its other bases.** Job (2997, 450) on all 256 job
  prompts, with scores 236 to 244. The other bases hold 248 job prompts,
  so at most 12 of them cancel the pair. Home (2097, 582) on 28, (2097,
  261) on 20 and (2097, 280) on 8. The question token and the statement
  token are never the same id.
- **Blind same.** Job (2997, 2485) on all 256, and home (2097, 2097) on 57.
- The question token is the same on both wordings (2997 for job, 2097 for
  home). The statement token differs: 450 on blind s, 2485 on blind same.

Blind s's 199 exact (all home):
- Learned on either panel, the pair read picks the answer's statement on
  193 and takes the answer on 149, the right control's 149. That holds on
  both panels.
- Learned on blind same and read on blind s, it decides through (2097,
  315) on 171 and (2097, 2097) on 28. Home's statement word 315 stands on
  blind s's exact prompts as on blind same's.
- The shared id takes 75.

Guesses:

1. Control, bnone and right repeat row 170: held.
2. On blind same's 313, the shared id at q4 picks one statement on at
   least 250, the answer's on 9 in 10: failed. It picks one on 155, the
   answer's on 150, and both on 158.
3. On blind s's 313, the shared id at q4 picks the answer's statement on
   at most 80: failed (115).
4. No class key of two or more blocks beats the id by more than 50 on
   blind s at q4: held (best 111, id 115).
5. Each single-block key picks both on at least 150 on blind s at q4:
   failed (61, 90, 110, 10).
6. The pair learned on blind s's other bases picks the answer's statement
   on at least 200 of blind s's 313 at q4: held (303).
7. The pair learned on blind same picks it on at most 60 of blind s's 313:
   failed (141, at chance: 139 the other).
8. Job's orders within two to one wherever job's answer count is at least
   50: failed for most shared reads on both panels; held for the pair
   reads.

Reading:
- The question names the asked job statement through one question token,
  2997, on both wordings. Each wording answers it with its own statement
  token: 2485 in the grammar's, 450 in blind s's.
- A row that holds blind s's pair picks the answer's statement on 303 of
  313 and takes the answer as often as the right control. The grammar's
  pair does not carry: on blind s it picks at chance.
- So the link is not a word the two share, by id or by trunk class. It is
  a pair a row must hold, and blind s's own wording teaches it.
- Home's pair carries where blind s keeps the home statement word 315 (the
  199 exact). It does not carry on blind s's 57 missed home prompts, where
  the statement is reworded.
- Rows 167 to 171 together: the value read stays at bnone's 127 until the
  stand is picked, and a picked stand gives the right control's 235. On
  blind s only a pair learned on blind s's wording picks that stand.
- By the plan's rule (the second case), the next count asks whether the
  D87 corpus holds the deciding pairs near each other: (2997, 450), (2997,
  2485), and home's (2097, 582), (2097, 261), (2097, 280) and (2097, 315).
  It is a Rust host count on wick, so it is a build: plan first, then the
  owner's word.

## The D87 pair count: plan and expectations (2026-11-27)

After the owner's "Plan D87 pair count", following row 171. Written and
committed before any count on wick.

Row 171 found that blind s's question names the asked statement through a
pair: question token 2997 with statement token 450 for job, and 2097 with
582, 261 or 280 for home. A pair table learned on blind s's own wording
picks the asked statement on 303 of 313, but it learns on the panel it
reads. This count asks whether ordinary D87 text holds those pairs near
each other. If it does, a pair table counted from D87, not from any panel,
would pick the asked statement.

**No build.** Row 171 called this count a build. It is not: `kin-probe
count` already counts it, and that binary is built on wick.
- The source is `crates/uor-r4-discrete/src/bin/kin-probe.rs` (claude-443).
  Its count code is unchanged since `f092275e7` (22 November).
- The binary is wick's `target/release/kin-probe` (sha256
  `e54b92a2d83ddb6503ab525ea425b33f4bf1da4ab2c33047b16b31e494c69a01`, built
  24 November).
- So this is a host count with an existing binary: no build, no train, no
  GPU. It is not a model read and not a milestone count.

The stream:
- wick's `data/src/train.tokens.u16`: the D87 TRAIN stream, native u16. Its
  UORT header names 2,091,560,001 tokens and vocabulary 4096. It holds user
  turns and replies.
- It is a tokenized copy of D87 on wick, not the protected shards. It is
  only read, and nothing leaves wick.
- The reader that reads these panels carries a kin table counted over
  268,433,031 tokens of D87's native slice (`runs/kin/t15`), so the panels'
  ids are D87's. Every id in both panels is under 4096 (largest 4031 and
  3903).

The ids (`kind87ids.jq`):
- **Spans:** each question token at q8 over all 512 prompts of both panels
  (row 171's span), each as a one-token span. q4's tokens are among them.
- **Words:** each token that stands in exactly one statement region of a
  prompt.
- Checked before this plan (panel ids only): 17 q4 tokens, 31 q8 tokens and
  258 words. All the named deciding tokens are listed.

The count. `kin-probe count STREAM W WORDS SPANS OUT` gives, for each span
and word:
- near: the stands of the span with the word within W places before or
  after it, each stand counted once a word;
- how often each stands at all, and the stream's length N.

W is 16 (the main read) and 4. It runs on one host thread and reads the
stream whole, about 8.4 GB at peak. My guess is a few minutes a window.

Instrument limits, stated before the count:
- The binary reads the stream as raw u16 from byte 0. So the 64-byte header
  adds 32 words (ids 0 and 1 among them), and N is 2,091,560,033. An id 0
  or 1 stands at most 26 times too often.
- A window crosses record boundaries.
- Chance is taken as stands(q) × stands(s) × 2W ÷ N. A stand counts a word
  once, so for a frequent word this is above the true chance count, and the
  read's chance test is stricter there.

The read (`kind87read.jq`) is row 171's program with the learned pair score
replaced by D87's:
- A pair (question token q, a token s in exactly one region) counts where
  near is at least 100 and near × N > stands(q) × stands(s) × 2W.
- Each region's best pair is the one furthest over chance, compared by
  cross products, with no scaling.
- The read picks the region of the better best pair: both on an exact tie,
  none where no pair counts.
- **other:** q and s are different ids. **all:** any pair.
- The value read, bnone and right are row 171's.
- **Main read:** q4, other, W 16, strict. Also reported: loose, all, q8 and
  W 4.
- The seven named pairs (row 171's six and blind same's (2097, 2097)) are
  reported with near, stands, whether each counts, and times chance in
  tenths.
- jq's numbers are exact to 2^53, and the cross products here can pass
  that, so two pairs within about one part in 10^15 may be misordered.
- No panel is learned from, so this read is held out from both panels.

The run (`kind87-run.sh`, written to wick after this commit):
1. Hashes every input.
2. Counts a nine-token stream whose counts are known by hand (W 1, words 7
   and 9, span 5), and stops unless it gives `[9,[4,1],[3],[[2,1]]]`.
3. Lists the ids.
4. Counts D87 at W 16, then W 4, with time and peak memory.
5. Reads blind s and blind same on row 171's 313 missed and 199 exact.

```
# claude-447: the ids the D87 pair count reads, from every prompt of the two panels $a and $b (ids only). Spans: each question token at q8 (the 8 places before the 3-back anchor, the places after it and the reply's first three ids, other than the anchor's token), as row 171; q4's are among them. Words: each token that stands in exactly one statement region of a prompt (A: the places before the anchor's first stand; B: the places between its two stands).
def geo:
  (.prompt + .reference[0:3]) as $t | (.prompt|length) as $start | ($start - 4) as $a
  | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $st
  | ([$t[range(0; $st[0])]] | unique) as $A | ([$t[range($st[0] + 1; $st[1])]] | unique) as $B
  | {q4: [range($a - 4; $start + 3) as $j | select($j != $a and $t[$j] != $t[$a]) | $t[$j]],
     q8: [range($a - 8; $start + 3) as $j | select($j != $a and $t[$j] != $t[$a]) | $t[$j]],
     words: (($A - $B) + ($B - $A)), stands: ($st | length)};
[$a[0][], $b[0][]] | map(geo)
| {prompts: length, two_stands: map(select(.stands == 2)) | length,
   q4: (map(.q4[]) | unique), q8: (map(.q8[]) | unique), words: (map(.words[]) | unique)}
| . + {n_q4: (.q4 | length), n_q8: (.q8 | length), n_words: (.words | length)}
```

```
# claude-447: row 167's read with its stand picked by a pair (question token, statement token) counted on the D87 TRAIN stream. $cnt is a `kin-probe count` report: for each question token (span) and statement token (word), how many stands of the span have the word within W places before or after it (near), and how often each stands at all. Regions: A, the places before the 3-back anchor's first stand; B, the places between its two stands. The question's tokens: the K places before the anchor, the places after it and the reply's first three ids (K = 4 or 8), other than the anchor's own token, as row 171. A pair of a question token and a token in exactly one region counts where near is at least $least and over chance: near * N > stands(q) * stands(s) * 2W. The read picks the region of the pair furthest over chance, compared by cross products (near(x) * stands(y's q) * stands(y's s) against the same for y), both on an exact tie, none where no pair counts. "other": the two ids differ; "all": any pair. The read takes the nearest value-class token behind the picked stand (strict: none if both or none; loose: every stand then). Controls: bnone (row 167) and right. For each prompt $ix of one panel (input). Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
def set(f): map(f | tostring) | map({(.): true}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | ($least|tonumber) as $lst | [0, 1, 3] as $c
| $cnt[0] as $k | $k.tokens as $N | (2 * $k.window) as $W2
| ($k.spans | to_entries | map({key: (.value[0]|tostring), value: .key}) | from_entries) as $sidx
| ($k.words | to_entries | map({key: (.value|tostring), value: .key}) | from_entries) as $widx
| def blocks($tok; $bs): reduce $bs[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def ckey($tok): blocks($tok; $c);
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def base($id): $id | split("-") | .[0:-4] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  def geo:
    (.prompt + .reference[0:3]) as $t | (.prompt|length) as $start | ($start - 4) as $a | .reference[3] as $w
    | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $st
    | ([$st[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
         | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ans
    | {t: $t, st: $st, ans: $ans, b: base(.id),
       A: [$t[range(0; $st[0])]], B: [$t[range($st[0] + 1; $st[1])]],
       Q: ([4, 8] | map(. as $K | [range($a - $K; $start + 3) as $j | select($j != $a and $t[$j] != $t[$a]) | $t[$j]] | unique))};
  def pairof($q; $s): ($sidx[$q|tostring]) as $si | ($widx[$s|tostring]) as $wi
    | if $si == null or $wi == null then empty
      else {k: "\($q) \($s)", n: $k.near[$si][$wi], sq: $k.span_stands[$si], ss: $k.word_stands[$wi], same: ($q == $s)} end;
  def counts: .sq > 0 and .ss > 0 and .n >= $lst and (.n * $N) > (.sq * .ss * $W2);
  def over($x; $y): ($x.n * $y.sq * $y.ss) > ($y.n * $x.sq * $x.ss);
  def best(f): reduce f as $x (null; if . == null or over($x; .) then $x else . end);
  def d87pick($r; $qi; $all):
    (($r.A | unique) - ($r.B | unique)) as $wa | (($r.B | unique) - ($r.A | unique)) as $wb
    | best($r.Q[$qi][] as $q | $wa[] as $w | pairof($q; $w) | select(counts and ($all or (.same | not)))) as $ba
    | best($r.Q[$qi][] as $q | $wb[] as $w | pairof($q; $w) | select(counts and ($all or (.same | not)))) as $bb
    | if $ba == null and $bb == null then {picked: [], by: null}
      elif $bb == null then {picked: [$r.st[0]], by: $ba}
      elif $ba == null then {picked: [$r.st[1]], by: $bb}
      elif over($ba; $bb) then {picked: [$r.st[0]], by: $ba}
      elif over($bb; $ba) then {picked: [$r.st[1]], by: $bb}
      else {picked: $r.st, by: null} end;
  def plabel($r; $picked):
    if ($picked|length) == 0 then "none" elif ($picked|length) > 1 then "both"
    elif $r.ans != null and $picked[0] == $r.ans.s then "one, right" else "one, wrong" end;
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| ($panel | map(geo)) as $G
| [[2997, 450], [2997, 2485], [2097, 582], [2097, 261], [2097, 280], [2097, 315], [2097, 2097]]
  | map(. as $p | ([pairof($p[0]; $p[1])] | first) as $x
        | if $x == null then {k: "\($p[0]) \($p[1])", listed: false}
          else $x + {listed: true, counts: ($x | counts),
                     tenths: (if $x.sq > 0 and $x.ss > 0 then ($x.n * $N * 10 / ($x.sq * $x.ss * $W2) | floor) else null end)} end) as $dec
| [$ix[0][] as $i | $panel[$i] as $row | $G[$i] as $r
   | $r.t as $t | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | $r.ans as $ans
   | ([$vals[] | select(.g == $id[-1] and .item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $has
   | [$t[] | ckey(.)] as $tk
   | def take($ss):
       ([$ss[] as $s
          | ([range(([$s-$reach, 0] | max); $s) as $k | select($has[$tk[$k]|tostring]) | $k] | last) as $l
          | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
       | {cat: (if $ch == null then "none" else $t[$ch.k] as $tok
                | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
                  elif $isval[$tok|tostring] then "v" else "w" end end)};
     def read($picked):
       {pick: plabel($r; $picked),
        strict: (if ($picked|length) == 1 then take($picked) else {cat: "none"} end),
        loose: (if ($picked|length) == 1 then take($picked) else take($r.st) end)};
     ((($r.A | unique) - ($r.B | unique)) + (($r.B | unique) - ($r.A | unique))) as $words
     | {i: $i, g: $id[-1], o: $id[-2],
        miss: {q: ([$r.Q[1][] | select($sidx[tostring] == null)] | length), w: ([$words[] | select($widx[tostring] == null)] | length)},
        bnone: take($r.st), right: (if $ans == null then {cat: "none"} else take([$ans.s]) end),
        pair: [[0, 1][] as $qi | [false, true][] as $all | d87pick($r; $qi; $all) as $pp
          | {span: ["q4", "q8"][$qi], set: (if $all then "all" else "other" end), by: $pp.by} + read($pp.picked)]}]
| . as $pp
| def sumread(f): {cat: tally("\(.g) \((f | .cat))"), a_by_order: (map(select((f | .cat) == "a")) | tally("\(.g) \(.o)"))};
  def sumsel: {pick: tally("\(.g) \(.pick)"), strict: sumread(.strict), loose: sumread(.loose)};
  {prompts: length, window: $k.window, tokens: $N, least: $lst, by_group: tally(.g),
   missing: {q: (map(.miss.q) | add), w: (map(.miss.w) | add)},
   bnone: sumread(.bnone), right: sumread(.right), deciding: $dec,
   pair: ([$pp[] | .g as $g | .o as $ord | .pair[] | . + {g: $g, o: $ord}] | group_by(.span + " " + .set)
          | map({key: (.[0].span + " " + .[0].set), value: (sumsel + {
              same_word: tally("\(.g) \(if .by == null then "no pair" else .by.same end)"),
              top_pairs: (map(select(.by != null) | "\(.g) \(.by.k)") | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:8]),
              wrong_pairs: (map(select(.pick == "one, wrong") | "\(.g) \(.by.k)") | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:8])})})
          | from_entries),
   per_prompt: $pp}
```

Checked before this plan, on row 171's hand-built panels, with synthetic
count reports (near 32 is chance at N 10^6, W 16 and 1,000 stands):
- **Deciding pairs at ten times chance** ((46, 30) job, (47, 31) home).
  Every read picks the answer's statement on 16 of 16 and takes the answer
  on 16, as the right control. bnone takes 8.
- **A rare pair at 281 times chance with 90 stands near.** With the floor
  of 100 it is left out, and the read is as above. Without the floor it
  picks the job statement on every prompt, so home is wrong on 8.
- **Self pairs at 100 times chance and misleading other pairs at 10 times**
  (the grammar panel). `all` picks right on 16 through the self pairs, and
  `other` picks wrong on 16.
- **An exact tie** gives both, and strict none.
- The named-pair table gives 100 tenths for 320 near at chance 32. A pair
  under the floor is shown as not counting.

Expectations, my guesses:

1. Instrument: the fixture matches the hand count, and no question or
   statement id is missing in any of the eight outputs. bnone and right
   repeat row 171 on blind s's 313 (127, 116 and 235, 19). If any fails,
   nothing else is quoted (9 in 10).
2. At W 16, at least four of row 171's six named pairs count (6 in 10).
3. At W 16, (2997, 450) is at least twice chance (5 in 10).
4. The main read picks the answer's statement on more of blind s's 313
   than the grammar's pair did, 141 (7 in 10).
5. The main read takes the answer on fewer than 200 of blind s's 313 (6 in
   10).
6. On blind s at q4, `all` takes the answer no more often than `other` (6
   in 10).
7. On blind s's 199 exact, the main read takes the answer on at least 120,
   against the right control's 149 (6 in 10).
8. At q4, W 4 picks the answer's statement on fewer of blind s's 313 than
   W 16 (5 in 10).
9. Wherever job's answer count is at least 50, job's two orders are within
   two to one (8 in 10).

What the count decides, judged on the main read only:
- **It takes the answer on at least 200 of blind s's 313, with o at most
  30 and job's orders within two to one, and on at least 120 of the 199
  exact.** Ordinary D87 text holds the link. Next is a build plan for the
  stand pick from a D87 pair table in the reader: a sheet that tests it on
  a panel not read here, a non-author FIT, a GPU train on wick, and the
  owner's word before the build.
- **Otherwise, at least four of the six named pairs count at W 16.** D87
  holds the pairs, but other pairs outrank them. Next is a jq count over
  this count's outputs, with no new pass over D87: which pairs outrank the
  deciding ones where the read goes wrong, by kind (a value, a name piece,
  a question function token). It comes before any read is changed.
- **Otherwise.** D87 does not hold blind s's link within 16 places, and the
  link must come from TRAIN in the panel's format. Next is a plan for TRAIN
  wording variety, which is a build: plan first, then the owner's word.
- A window or span that passes where the main read does not is named as a
  candidate for the next plan's sheet, never as this count's result.

### Result (2026-11-27)

Plan `15068ca17cb6`. wick host, `runs/c447/kind87`, run script
`kind87-run.sh` (17b39e662f5c), programs as committed (`kind87ids.jq`
47d55176daef, `kind87read.jq` a2e1c6560899). The existing `kin-probe`
binary (e54b92a2d83d) over `data/src/train.tokens.u16` (sha256
c6cba29ead4c…). No build, no train, no GPU. Development panels, no bar.
- The fixture gave `[9,[4,1],[3],[[2,1]]]`.
- The count saw 2,091,560,033 tokens, 31 spans and 258 words. W 16 took
  43 s and W 4 took 29 s, each at 8.17 GB peak.
- No id is missing in any of the eight outputs, and every jq error file is
  empty.
- bnone and right repeat row 171 on blind s's 313: 127, 116 and 235, 19.
- Ids 0 and 1 are listed words. Token 1 stands 519,581 times, so the one
  header word that reads as 1 changes nothing quoted.
- The summaries are counts read from the outputs with `kind87-sum.jq`, a
  view that counts nothing new.

Negatives first:

- **The D87 pair read does not carry blind s.** The main read (q4, other
  pairs, W 16, strict) picks the answer's statement on 201 of blind s's
  313. It takes the answer on 162, with the other group's answer 102. The
  bar was 200 and 30.
  - Job picks the answer's statement on 168 of 256 and the other on 88.
    Home picks it on 33 of 57 and the other on 24.
  - Job's orders are level: 57 and 79.
- **On blind s's 199 exact the main read is below bnone.** It picks the
  answer's statement on 76 and takes the answer on 66 (bnone 73, right
  149).
- **Row 171's deciding pairs stand near chance in D87.** At W 16, (2997,
  450) is 1.3 times chance, and home's pairs are 1.0 to 1.8 times, except
  (2097, 582) at 5.3. They do count by the plan's test (near at least 100
  and over chance), but the read never decides through them.
- **The pairs that decide are far over chance and not about which
  statement is asked.**
  - (652, 714), two of the job question's own tokens, is 9.0 times chance
    with 818,260 near, and 33.5 times at W 4. It decides 74 prompts, wrong
    on 36.
  - (617, 1) is 12.0 times chance. It decides 53, wrong on 24.
  - (2997, 440) is 58.3 times chance. It decides 48, wrong on 24.
  - (1541, 1146) is 10.1 times chance. It decides 47, wrong on 23.
- Guesses 3, 7 and 9 failed (below).
- One pair rule and one chance formula. The chance test is over the whole
  TRAIN stream, user turns and replies, with windows crossing records.
  Four of the five counting named pairs are under twice chance, so the
  second rule fires on a weak test. Ids and counts only.

What each read takes on blind s's 313:

| read | answer's statement picked | a | o |
|---|---|---|---|
| bnone (row 167) | | 127 | 116 |
| right (control) | | 235 | 19 |
| row 171: pair learned on blind same | 141 | 112 | 118 |
| row 171: pair learned on blind s's other bases | 303 | 235 | 19 |
| D87, W 16, q4, other (main) | 201 | 162 | 102 |
| D87, W 16, q4, all | 192 | 155 | 108 |
| D87, W 16, q8, other | 207 | 166 | 99 |
| D87, W 16, q8, all | 202 | 163 | 103 |
| D87, W 4, q4 (other and all the same) | 172 | 138 | 114 |
| D87, W 4, q8 (other and all the same) | 180 | 144 | 109 |

No D87 read picks both statements or none, so loose equals strict.

On blind s's 199 exact (right 149, bnone 73):
- At W 16, q4: other picks the answer's statement on 76 and takes the
  answer on 66; all, 97 and 83.
- At W 4, q4: 81 and 70.
- (617, 1) decides 157 of the 199 in the main read.

On blind same (the grammar's wording):
- **The 313 at W 16, q4.** `all` picks the answer's statement on 303 and
  takes the answer on 235 (o 19), the right control. It does that through
  the self pairs (1541, 1541) on all 256 job prompts (131 times chance) and
  (2097, 2097) on all 57 home (67.9). `other` picks 258 and takes 204 (o
  62), through (2997, 1541) on 208 (13.1 times chance).
- **The 199 exact at W 16, q4.** `all` picks 193 and takes 149, the right
  control, through (2097, 2097). `other` takes 80 through (617, 1).

The named pairs:

| pair | W 16 near | W 16 times chance | W 4 near | W 4 times chance |
|---|---|---|---|---|
| (2997, 450) | 5,850 | 1.3 | 252 | 0.2 |
| (2997, 2485) | 81 (under 100) | 1.6 | 7 | 0.5 |
| (2097, 582) | 306 | 5.3 | 93 (under 100) | 6.4 |
| (2097, 261) | 12,198 | 1.5 | 6,054 | 3.1 |
| (2097, 280) | 2,843 | 1.0 | 502 | 0.7 |
| (2097, 315) | 11,478 | 1.8 | 6,359 | 4.1 |
| (2097, 2097) | 2,002 | 67.9 | 111 | 15.0 |

Stands: 2997 98,673; 2097 43,898; 450 2,807,824; 315 9,030,314.

Guesses:

1. Instrument and controls: held.
2. At least four of the six named pairs count at W 16: held (five; (2997,
   2485) has 81 near).
3. (2997, 450) at least twice chance at W 16: failed (1.3).
4. The main read picks the answer's statement on more than 141: held
   (201).
5. The main read takes the answer on fewer than 200: held (162).
6. `all` takes the answer no more often than `other` on blind s at q4:
   held (155 against 162).
7. The main read takes the answer on at least 120 of the 199 exact:
   failed (66).
8. W 4 picks the answer's statement on fewer than W 16 at q4: held (172
   against 201).
9. Job's orders within two to one wherever job's answer count is at least
   50: held at W 16 and on blind same, failed at W 4 on blind s (32 and 82
   at q4, 37 and 83 at q8).

Reading:
- Ordinary D87 text does not tie blind s's question word to its own
  statement words much more than to any word: 1.0 to 1.8 times chance,
  except (2097, 582).
- What D87 does tie are collocations such as (652, 714), and pairs whose
  statement token is in the asked statement on only about half the prompts
  each decides. Those decide the read and pick little better than chance
  between the statements: on blind s, job 168 against 88, and on the exact
  set below bnone.
- Where the statement repeats the question's word (blind same), D87's self
  pairs pick the asked statement as well as row 171's ceiling. That is the
  shared word, which D87 does not supply on blind s.
- Rows 167 to 172 together: a picked stand gives the right control's 235.
  Only a pair learned on blind s's own wording picks it, and D87's
  nearness does not.
- By the plan's rule (the second case, on a weak test), the next is a jq
  count over this count's outputs, with no new pass over D87. It asks which
  pairs outrank the deciding ones where the read goes wrong, by kind: a
  value, a name piece, a question function token. It comes before any read
  is changed.

## The outranking count: plan and expectations (2026-11-27)

After the owner's "Plan outranking count", following row 172. Written and
committed before any count on wick.

Row 172's main read picks the asked statement on 201 of blind s's 313 and
the other statement on 112. Pairs far over chance decide it, not the
question's naming token. This count asks two things on those 112:
- what kind of pair wins;
- whether the asked statement holds a counting pair with the naming token
  at all.

It then repeats the read with each kind of pair left out.

**No new pass over D87, no build.**
- It is jq over row 172's W 16 count report
  (`runs/c447/kind87/count-w16.json`) on wick, with the panels, key and sets
  row 172 read.
- It is not a model read and not a milestone count.

Each counting pair of the main read gets two kinds (`kindout.jq`).

The question token's kind:
- **name:** it is the group's naming token, from row 171: 2997 for job,
  2097 for home.
- **other:** any other question token.

The statement token's kind, the first that holds:
- **question:** it also stands among this prompt's q4 tokens, as 714 does
  in (652, 714).
- **value:** its trunk class (key blocks 0, 1 and 3) is the class of a
  value of another item in the panel, in either group.
  - This is the class set the value read uses, widened to both groups.
  - The prompt's own values fall here when they share a class with another
    item's value.
- **wording:** it stands in region A or B of at least half the panel's
  bases. The number of bases is counted from the ids, not assumed.
- **base:** the rest. A name piece would fall here, but no token is
  decoded, so "base" is as near as a count can name it.

What is counted, on the main read (q4, other pairs, W 16, strict):
- On each wrong pick:
  - the winning pair's kinds and times chance;
  - the asked region's best counting pair and its kinds;
  - whether the asked region holds a counting name pair, and whether the
    other region does;
  - whether the winner's statement token is one of the panel's values.
- On each right pick: the winner's kinds, and whether the asked region
  holds a counting name pair.
- The read repeated with pairs left out:
  - **Read-time:** -q (question kind), -v (value), -qv (both) and -w
    (wording). These use only the prompt, the panel's prompts, and other
    items' value classes as the value read itself does.
  - **Diagnostics:** -b (base), and nq (name pairs only, both regions).
  - Each reports picks, the value taken (a, o), and job's answers by order.

The run (`kindout-run.sh`, written to wick after this commit):
1. Hashes every input.
2. Reads blind s and blind same, each on row 171's 313 missed and 199 exact.
3. On each output, checks that the main read repeats row 172's q4-other
   read prompt by prompt: the pick, the value taken and the deciding pair.
   It also checks that bnone and right repeat.

If that control is false anywhere, nothing else is quoted.

```
# claude-447: which pairs outrank the asked statement's pairs in row 172's read, by kind. Row 172's main read (q4, other-word pairs, $cnt a `kin-probe count` report), repeated per prompt, with each counting pair given two kinds. The question token's: "name" if it is the group's naming token ($naming; the run passes row 171's 2997 job, 2097 home), else "other". The statement token's, first that holds: "question" (it also stands among the prompt's q4 tokens), "value" (its trunk class, blocks 0 1 3, is the class of a value of another item, either group), "wording" (it stands in region A or B of at least half the panel's bases), "base" (the rest; names fall here). The read is then repeated with pairs left out by kind: -q, -v, -qv, -w (read-time: the prompt, the panel's prompts and other items' value classes, as the value read itself uses), -b and nq (only name pairs; diagnostics). For each prompt $ix of one panel (input). Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | ($least|tonumber) as $lst | [0, 1, 3] as $c
| $cnt[0] as $k | $k.tokens as $N | (2 * $k.window) as $W2
| ($k.spans | to_entries | map({key: (.value[0]|tostring), value: .key}) | from_entries) as $sidx
| ($k.words | to_entries | map({key: (.value|tostring), value: .key}) | from_entries) as $widx
| def blocks($tok; $bs): reduce $bs[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def ckey($tok): blocks($tok; $c);
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def base($id): $id | split("-") | .[0:-4] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  def geo:
    (.prompt + .reference[0:3]) as $t | (.prompt|length) as $start | ($start - 4) as $a | .reference[3] as $w
    | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $st
    | ([$st[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
         | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ans
    | {t: $t, st: $st, ans: $ans, b: base(.id),
       A: [$t[range(0; $st[0])]], B: [$t[range($st[0] + 1; $st[1])]],
       Q: ([range($a - 4; $start + 3) as $j | select($j != $a and $t[$j] != $t[$a]) | $t[$j]] | unique)};
  def pairof($q; $s): ($sidx[$q|tostring]) as $si | ($widx[$s|tostring]) as $wi
    | if $si == null or $wi == null then empty
      else {k: "\($q) \($s)", q: $q, s: $s, n: $k.near[$si][$wi], sq: $k.span_stands[$si], ss: $k.word_stands[$wi], same: ($q == $s)} end;
  def counts: .sq > 0 and .ss > 0 and .n >= $lst and (.n * $N) > (.sq * .ss * $W2);
  def over($x; $y): ($x.n * $y.sq * $y.ss) > ($y.n * $x.sq * $x.ss);
  def best(f): reduce f as $x (null; if . == null or over($x; .) then $x else . end);
  def tenths: (.n * $N * 10 / (.sq * .ss * $W2)) | floor;
  def choose($r; $ps):
    best($ps[] | select(.side == "A")) as $ba | best($ps[] | select(.side == "B")) as $bb
    | if $ba == null and $bb == null then {picked: [], by: null}
      elif $bb == null then {picked: [$r.st[0]], by: $ba}
      elif $ba == null then {picked: [$r.st[1]], by: $bb}
      elif over($ba; $bb) then {picked: [$r.st[0]], by: $ba}
      elif over($bb; $ba) then {picked: [$r.st[1]], by: $bb}
      else {picked: $r.st, by: null} end;
  def plabel($r; $picked):
    if ($picked|length) == 0 then "none" elif ($picked|length) > 1 then "both"
    elif $r.ans != null and $picked[0] == $r.ans.s then "one, right" else "one, wrong" end;
  def brief: if . == null then null else {k, qk, sk, tenths: tenths} end;
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| ($panel | map(geo)) as $G
| ($G | map(.b) | unique | length) as $nb
| ($G | group_by(.b) | map(map(.A + .B) | add | unique) | add | group_by(.)
   | map(select(length * 2 >= $nb) | {(.[0]|tostring): true}) | (add // {})) as $wording
| [$ix[0][] as $i | $panel[$i] as $row | $G[$i] as $r
   | $r.t as $t | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it | $id[-1] as $g
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | $r.ans as $ans
   | ([$vals[] | select(.g == $g and .item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $has
   | ([$vals[] | select(.item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $hasall
   | ($r.Q | map({(tostring): true}) | (add // {})) as $inq
   | [$t[] | ckey(.)] as $tk
   | def take($ss):
       ([$ss[] as $s
          | ([range(([$s-$reach, 0] | max); $s) as $k | select($has[$tk[$k]|tostring]) | $k] | last) as $l
          | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
       | if $ch == null then "none" else $t[$ch.k] as $tok
         | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
           elif $isval[$tok|tostring] then "v" else "w" end end;
     def read($pp): {pick: plabel($r; $pp.picked), cat: (if ($pp.picked|length) == 1 then take($pp.picked) else "none" end)};
     (if $ans == null then null elif $ans.s == $r.st[0] then "A" else "B" end) as $asked
     | ($r.A | unique) as $ua | ($r.B | unique) as $ub
     | ([$r.Q[] as $q | ($ua - $ub)[] as $s | pairof($q; $s) | . + {side: "A"}]
        + [$r.Q[] as $q | ($ub - $ua)[] as $s | pairof($q; $s) | . + {side: "B"}])
     | map(select(counts and (.same | not))
           | . + {qk: (if .q == $naming[$g] then "name" else "other" end),
                  sk: (if $inq[.s|tostring] then "question" elif $hasall[ckey(.s)|tostring] then "value"
                       elif $wording[.s|tostring] then "wording" else "base" end),
                  isval: ($isval[.s|tostring] // false)}) as $ps
     | choose($r; $ps) as $main
     | {i: $i, g: $g, o: $id[-2], asked: $asked,
        bnone: take($r.st), right: (if $ans == null then "none" else take([$ans.s]) end),
        main: (read($main) + {by: ($main.by | brief), win_isval: (if $main.by == null then null else $main.by.isval end)}),
        ask_best: (best($ps[] | select(.side == $asked)) | brief),
        name_asked: (best($ps[] | select(.side == $asked and .qk == "name")) | brief),
        name_other: (best($ps[] | select(.side != $asked and .qk == "name")) | brief),
        drop: {"-q": read(choose($r; $ps | map(select(.sk != "question")))),
               "-v": read(choose($r; $ps | map(select(.sk != "value")))),
               "-qv": read(choose($r; $ps | map(select(.sk != "question" and .sk != "value")))),
               "-w": read(choose($r; $ps | map(select(.sk != "wording")))),
               "-b": read(choose($r; $ps | map(select(.sk != "base")))),
               "nq": read(choose($r; $ps | map(select(.qk == "name"))))}}]
| . as $pp
| def sumread(f): {pick: tally(f | .pick), cat: tally(f | .cat),
                   a_by_order: (map(select((f | .cat) == "a")) | tally("\(.g) \(.o)"))};
  def kinds(f): tally(f | if . == null then "no pair" else "\(.qk) \(.sk)" end);
  ($pp | map(select(.main.pick == "one, wrong"))) as $wrong
  | ($pp | map(select(.main.pick == "one, right"))) as $right
  | {prompts: length, bases: $nb, wording_tokens: ($wording | length), tokens: $N, window: $k.window, least: $lst,
     by_group: tally(.g), asked: tally(.asked),
     bnone: tally(.bnone), right: tally(.right),
     main: sumread(.main),
     drop: (["-q", "-v", "-qv", "-w", "-b", "nq"] | map(. as $d | {key: $d, value: ($pp | sumread(.drop[$d]))}) | from_entries),
     wrong: {n: ($wrong | length), winner: ($wrong | kinds(.main.by)), win_isval: ($wrong | tally(.main.win_isval)),
             asked_best: ($wrong | kinds(.ask_best)),
             name_asked: ($wrong | tally(if .name_asked == null then "no" else "yes" end)),
             name_other: ($wrong | tally(if .name_other == null then "no" else "yes" end)),
             top: ($wrong | map("\(.g) \(.main.by.k) \(.main.by.qk) \(.main.by.sk) \(.main.by.tenths)") | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:10]),
             asked_top: ($wrong | map(select(.ask_best != null) | "\(.g) \(.ask_best.k) \(.ask_best.qk) \(.ask_best.sk) \(.ask_best.tenths)") | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:10])},
     right_win: {n: ($right | length), winner: ($right | kinds(.main.by)),
                 name_asked: ($right | tally(if .name_asked == null then "no" else "yes" end))},
     per_prompt: $pp}
```

Checked before this plan, on row 171's hand-built panels, with synthetic
count reports. In those panels every region word stands in every base, so
the values are "value" and the rest "wording".
- **Deciding name pairs at ten times chance** ((46, 30) job, (47, 31)
  home, naming tokens 46 and 47). Right on 16 of 16, and the winner's kind
  is "name wording". -w leaves no pair, so it picks none on 16.
- **A rare pair at 281 times chance** (row 172's second test, floor 30).
  Home is wrong on 8. The winner is "other wording", and the asked region's
  best is the name pair, so a name pair is present on all 8 wrong picks.
- **Misleading pairs at ten times chance on the grammar panel**, (30, 21)
  and (31, 20), naming 30 and 31. Wrong on 16, the winner is "name
  wording", and the asked region holds no counting pair.
- **An exact tie** gives both on 8.
- **The grammar panel with (5, 30) at 100 times chance and (8, 10) at 10**
  (naming 30 and 31, not in this count):
  - On job, 30 stands in the question, so the winner is "other question"
    and right. On home the same token is not in the question, so it is
    "other wording" and wrong. 10 is "value".
  - -q: right 4, wrong 12. -w: right 12, wrong 4. -qv: none on the 8 job
    prompts. nq: none on 16.
  - These follow from which statement holds 10 in each swap.
- The control comparison holds on all five tests (16 of 16 each). It fails
  when one pick is changed by hand.

Expectations, my guesses:

1. Instrument: the control holds on all four outputs, and every jq error
   file is empty. bnone and right are 127, 116 and 235, 19 on blind s's
   313. The main read gives 201 picks, 162 a and 102 o there, and 66 a on
   the 199 exact. If any fails, nothing else is quoted (9 in 10).
2. On blind s's 112 wrong picks, the winner's statement token is question
   or value kind on at least half (5 in 10).
3. -q takes the answer on at least 20 more of the 313 than the main read's
   162 (4 in 10).
4. No read-time drop takes the answer on at least 200 of the 313 with o at
   most 30 (8 in 10).
5. The asked region holds a counting name pair on at least half of the 112
   wrong picks (6 in 10).
6. Token 1, in (617, 1), is wording (7 in 10).
7. Of the prompts nq picks one statement on, it picks the asked one on at
   most six in ten (6 in 10).
8. On the 199 exact, -w takes the answer on more than the main read's 66
   (6 in 10).

What the count decides, judged on blind s (the 313 and the 199 exact):
- **A read-time drop (-q, -v, -qv or -w) passes row 172's bar.** That is:
  the answer on at least 200 of the 313, o at most 30, job's orders within
  two to one, and at least 120 of the 199 exact.
  - Then one kind of pair, tied in D87 for other reasons, is what misleads
    the read.
  - Next is a plan to replay that drop on blind q and blind qs. Their ids
    need a new count with the existing binary, so the plan comes first.
- **Otherwise, the asked region holds a counting name pair on at least half
  of the 112 wrong picks.**
  - Then D87 holds the naming link but ranks it under other pairs.
  - Next is a plan for a contrast read from the same count report, with no
    new pass over D87. It would score a pair against the same statement
    token's nearness to the other group's naming token, so a token near
    both names counts for neither.
- **Otherwise.**
  - Then on most wrong picks D87 gives the naming token no counting pair in
    the asked statement at all.
  - The link must come from TRAIN in the panel's format. Next is a plan for
    TRAIN wording variety, which is a build: plan first, then the owner's
    word.
- A diagnostic drop (-b or nq) that passes is named as a candidate for the
  next plan's sheet, never as this count's result.

### Result (2026-11-27)

Plan `7e6c85019d67`. wick host, `runs/c447/kindout`, run script
`kindout-run.sh` (3b8e25bcd36a), `kindout.jq` as committed (7807f590f32a).
jq over row 172's W 16 count report: no new pass over D87, no build, no
train, no GPU. Development panels, no bar.
- The four outputs took 3.8 s together. Every jq error file is empty, and
  every input is hashed in `inputs.sha256`.
- The control holds on all four outputs. The main read repeats row 172's
  q4-other read prompt by prompt (313, 199, 313 and 199 of each), and bnone
  and right repeat.
- On blind s's 313: bnone 127, 116; right 235, 19; the main read picks the
  asked statement on 201 and takes 162 a and 102 o. On the 199 exact it
  picks 76 and takes 66.
- Both panels have 32 bases. 148 region tokens count as wording on blind s,
  and 22 on blind same.
- The tables are counts read from the outputs. The name-pair comparisons and
  near ties below are views of the per-prompt outputs (the tenths each
  carries), not new counts.

Negatives first:

- **No read-time drop carries blind s.**
  - The best, -q, picks the asked statement on 220 of 313 and takes 174 a
    with o 88. The bar was 200 and 30.
  - -v changes no pick on any of the four outputs: no value-kind pair
    decides any prompt.
  - -w falls to 136 a with o 135.
- **On the 199 exact no read-time drop reaches 120.** -w is the highest at
  82 a (o 83). -q, -v and -qv change nothing there.
- **The naming token's pairs stand in both statements.**
  - On 107 of the 112 wrong picks the asked region holds a counting name
    pair, so the plan's second rule fires.
  - But the other region holds one on all 112, and its name pair is the
    higher on 63 of the 107.
  - Read through name pairs alone (nq), the read picks the asked statement
    on 145 of the 313, and on 54 of the 199 exact.
  - Over all 256 job prompts, 2997's best counting pair in the other
    statement is higher than its best in the asked one on 151, lower on 86
    and equal on 15; on 4 the asked one has none. On home's 57, 2097's best
    is higher in the asked statement on 53, and is still outranked on 23 of
    those.
  - So the second rule fires again on a weak test.
- **Ids 0 and 1 settle home and the exact set by a hair.**
  - (617, 1) wins 24 of home's wrong picks on the 313 and 81 of the 123 on
    the exact. (617, 0) is the asked region's best on 23 and 97 of them.
  - 617 stands near 0 21,869 times and near 1 21,891 times. Ids 0 and 1
    stand 519,606 and 519,581 times.
  - On the exact set the winner equals the asked best to the tenth on 79 of
    the 120 wrong picks that have one. Which of the two ids the asked
    statement holds settles those prompts.
- Guesses 2 and 3 failed (below).
- Kinds are classed from ids only, so "base" cannot tell a name piece from
  another rare token. One pair rule and one chance formula, as in row 172.
  Ids and counts only.

What wins on blind s's 112 wrong picks (main read):

| winning pair | kinds (question, statement) | times chance | wrong picks |
|---|---|---|---|
| (652, 714) | other, question | 9.0 | 36 (job) |
| (617, 1) | other, wording | 12.0 | 24 (home) |
| (2997, 440) | name, base | 58.3 | 24 (job) |
| (1541, 1146) | other, wording | 10.1 | 23 (job) |
| (714, 1688) | other, base | 9.0 | 4 (job) |
| (1541, 1239) | other, wording | 29.8 | 1 (job) |

- By kind: other wording 48, other question 36, name base 24, other base 4,
  value 0. No winner's statement token is one of the panel's values.
- On the 201 right picks: other wording 136, other question 38, name base
  24, other base 3.
- The asked region's best on the wrong picks: other wording 84, other
  question 18, other base 3, name wording 2, no counting pair 5. The most
  common are (617, 0) on 23, (652, 714) on 18 (prompts where 714 stands in
  the asked statement and another pair wins), and (1541, 627) on 17.

The drops:

| read | blind s 313: asked statement picked | a | o | job's a by order | 199 exact: a |
|---|---|---|---|---|---|
| main (row 172) | 201 | 162 | 102 | 57, 79 | 66 |
| -q | 220 | 174 | 88 | 72, 76 | 66 |
| -v | 201 | 162 | 102 | 57, 79 | 66 |
| -qv | 220 | 174 | 88 | 72, 76 | 66 |
| -w | 157 | 136 | 135 | 30, 82 | 82 |
| -b (diagnostic) | 205 | 161 | 89 | 57, 78 | 66 |
| nq (diagnostic) | 145 | 123 | 144 | 45, 36 | 53 |

On blind same (the grammar's wording):
- The main read picks 258 and takes 204 a.
- -q falls to 104 picks and 98 a (o 166). The pairs it leaves out, such as
  (2997, 1541), tie the naming token to a question word the statement
  repeats.
- -b rises to 278 picks and 216 a (o 38). nq gives 231 and 187.
- On its 199 exact, (617, 1) wins all 103 wrong picks, and nq picks the
  asked statement on 17.

Guesses:

1. Instrument and controls: held.
2. The winner is question or value kind on at least half of the 112:
   failed (question 36, value 0).
3. -q takes at least 20 more answers than 162: failed (174, 12 more).
4. No read-time drop reaches 200 with o at most 30: held (best -q, 174 and
   88).
5. The asked region holds a counting name pair on at least half of the
   112: held (107).
6. Token 1 is wording: held.
7. nq picks the asked statement on at most six in ten of its one-statement
   picks: held (145 of 313; it picks one on all 313).
8. On the 199 exact, -w takes more than 66: held (82).

Reading:
- No single kind of pair misleads blind s's read. Four pairs of three kinds
  win the wrong picks:
  - two of the job question's own tokens, (652, 714);
  - a question token with id 1, a wording token, (617, 1);
  - the naming token with a base token, (2997, 440);
  - a question token with a wording token, (1541, 1146).
- Leaving out one kind gains at most 19 right picks (-q). Leaving out
  wording loses 44.
- D87 does hold counting pairs between the naming token and the statement
  words, but in both statements. On job, 2997's best counting pair is
  higher in the other statement on 151 of 256. A read that asks only
  whether a pair is over chance cannot tell the statements apart through
  it.
- On home and on the exact set, the read is settled by whether the asked
  statement holds id 0 or id 1. D87 sets those two ids beside 617 almost
  equally often (21,869 and 21,891 times).
- By the plan's rule (the second case, on a weak test), the next is a plan
  for a contrast read from the same count report, with no new pass over
  D87. It would score each pair against the same statement token's
  nearness to the other group's naming token.
- This count names two things that plan must meet: 2997's counting pairs in
  both statements, and the tie between ids 0 and 1.

## The name-contrast read: plan and expectations (2026-11-27)

After the owner's "Plan contrast read", following row 173. Written and
committed before any read on wick.

Row 173 found that the question's naming token has counting pairs in both
statements. Its pairs are over chance near the asked statement's words, and
just as often near the other statement's. A test against chance cannot
tell the statements apart through them. Row 173 also found that ids 0 and
1, which stand beside almost every token, settle home and the exact set by
a hair.

This read asks one thing of each statement token: does it stand nearer the
asked group's naming token than the other group's?

**No new pass over D87, no build.**
- It is jq over row 172's W 16 and W 4 count reports
  (`runs/c447/kind87/count-w16.json`, `count-w4.json`) on wick, with the
  panels, key and sets row 172 read. Both naming tokens are spans in both
  reports.
- It is not a model read and not a milestone count.

The read (`kindcon.jq`):
- For a prompt of group g, ng is g's naming token and no is the other
  group's (row 171: 2997 job, 2097 home).
- A token s that stands in exactly one statement region, other than ng and
  no, gets a contrast:
  c(s) = (near(ng, s) ÷ stands(ng)) ÷ (near(no, s) ÷ stands(no)).
  - It says how much nearer s stands to the asked name than to the other,
    per stand of each name.
  - The stands of s cancel. So a token that stands beside everything, as
    ids 0 and 1 do, scores near 1, and a rare token gains nothing from
    being rare.
- **Main:** s counts where near(ng, s) is at least 100 and c(s) is at least
  2. Each region's best is its highest c, compared by cross products. The
  read picks the region of the higher best: both on an exact tie, none
  where no token counts.
- If ng is not among the prompt's q4 tokens, the read picks none.
- **Also reported:** c over 1 (gt1), c at least 4 (ge4), and the main rule
  at W 4.
- The value read, bnone and right are row 167's.
- There is no test against chance. A token can count while it stands under
  chance near both names, if it stands at least twice as near the asked
  one.

What is counted besides the reads:
- On each miss of the main read (wrong, none or both): whether the asked
  statement holds a counting token. Prompts with no answer in reach are
  tallied apart.
- On the wrong picks: the winning token and its contrast, and the asked
  statement's best.
- For ids 0 and 1, 440, row 171's named statement tokens, 714 and 1146:
  near to each name, stands, and job over home in tenths.

The run (`kindcon-run.sh`, written to wick after this commit):
1. Hashes every input.
2. Reads blind s and blind same, each on row 171's 313 missed and 199
   exact, at W 16 and W 4.
3. On each of the eight outputs, checks that bnone and right repeat row 173
   prompt by prompt. At W 16 it also checks that nq repeats row 173's
   name-pair read prompt by prompt, pick and value taken. nq is computed
   here again, from the same pairs.

If that control is false anywhere, nothing else is quoted.

```
# claude-447: the name-contrast read. Row 173's name-pair read (nq) with each statement token scored against the other group's naming token in place of chance. For a prompt of group g, with naming token ng and the other group's no ($naming), a token s in exactly one statement region (not ng or no) has contrast c(s) = (near(ng, s) / stands(ng)) / (near(no, s) / stands(no)): how much nearer s stands to the asked name than to the other, per stand of each; the stands of s cancel. It counts where near(ng, s) is at least $least and c(s) is at least 2 (main), over 1 (gt1) or at least 4 (ge4). Each region's best is its highest c, compared by cross products; the read picks the region of the higher best, both on an exact tie, none where no token counts, and none where ng is not among the prompt's q4 tokens. The value read, bnone and right are row 167's. Control: nq, row 173's over-chance name-pair read, repeated. For each prompt $ix of one panel (input), $cnt a `kin-probe count` report. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
($key[0].roots) as $roots | ($R|tonumber) as $reach | ($least|tonumber) as $lst | [0, 1, 3] as $c
| $cnt[0] as $k | $k.tokens as $N | (2 * $k.window) as $W2
| ($k.spans | to_entries | map({key: (.value[0]|tostring), value: .key}) | from_entries) as $sidx
| ($k.words | to_entries | map({key: (.value|tostring), value: .key}) | from_entries) as $widx
| def blocks($tok; $bs): reduce $bs[] as $b (0; . * 16 + (($roots[$tok] // $roots[0])[$b]));
  def ckey($tok): blocks($tok; $c);
  def item($id): $id | split("-") | .[0:-3] | join("-");
  def flipg($s): $s[0:-1] + [(if $s[-1] == "job" then "home" else "job" end)];
  def flips($s): $s[0:-4] + [(if $s[-4] == "swap0" then "swap1" else "swap0" end)] + $s[-3:];
  def geo:
    (.prompt + .reference[0:3]) as $t | (.prompt|length) as $start | ($start - 4) as $a | .reference[3] as $w
    | [range(0; $a) as $j | select($t[$j] == $t[$a]) | $j] as $st
    | ([$st[] as $s | ([range(([$s-$reach, 0] | max); $s) as $k | select($t[$k] == $w) | $k] | last) as $l
         | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ans
    | {t: $t, st: $st, ans: $ans,
       A: [$t[range(0; $st[0])]], B: [$t[range($st[0] + 1; $st[1])]],
       Q: ([range($a - 4; $start + 3) as $j | select($j != $a and $t[$j] != $t[$a]) | $t[$j]] | unique)};
  def pairof($q; $s): ($sidx[$q|tostring]) as $si | ($widx[$s|tostring]) as $wi
    | if $si == null or $wi == null then empty
      else {k: "\($q) \($s)", n: $k.near[$si][$wi], sq: $k.span_stands[$si], ss: $k.word_stands[$wi], same: ($q == $s)} end;
  def counts: .sq > 0 and .ss > 0 and .n >= $lst and (.n * $N) > (.sq * .ss * $W2);
  def over($x; $y): ($x.n * $y.sq * $y.ss) > ($y.n * $x.sq * $x.ss);
  def best(f): reduce f as $x (null; if . == null or over($x; .) then $x else . end);
  def con($ng; $no; $s): ($sidx[$ng|tostring]) as $a | ($sidx[$no|tostring]) as $b | ($widx[$s|tostring]) as $wi
    | if $a == null or $b == null or $wi == null then empty
      else {s: $s, ng: $k.near[$a][$wi], no: $k.near[$b][$wi], tg: $k.span_stands[$a], to: $k.span_stands[$b]} end;
  def cpass($m; $strict): .tg > 0 and .to > 0 and .ng >= $lst
    and (if $strict then (.ng * .to) > ($m * .no * .tg) else (.ng * .to) >= ($m * .no * .tg) end);
  def cover($x; $y): ($x.ng * $y.no) > ($y.ng * $x.no);
  def cbest(f): reduce f as $x (null; if . == null or cover($x; .) then $x else . end);
  def ctenths: if .no == 0 or .tg == 0 then null else (.ng * .to * 10 / (.no * .tg)) | floor end;
  def pickby($r; $ba; $bb; ov):
    if $ba == null and $bb == null then {picked: [], by: null}
    elif $bb == null then {picked: [$r.st[0]], by: $ba}
    elif $ba == null then {picked: [$r.st[1]], by: $bb}
    elif ([$ba, $bb] | ov) then {picked: [$r.st[0]], by: $ba}
    elif ([$bb, $ba] | ov) then {picked: [$r.st[1]], by: $bb}
    else {picked: $r.st, by: null} end;
  def plabel($r; $picked):
    if ($picked|length) == 0 then "none" elif ($picked|length) > 1 then "both"
    elif $r.ans != null and $picked[0] == $r.ans.s then "one, right" else "one, wrong" end;
  def brief: if . == null then null else {s, ng, no, tenths: ctenths} end;
  . as $panel
| ($panel | map({key: .id, value: .reference[3]}) | from_entries) as $val
| ($panel | map({(.reference[3]|tostring): true}) | add) as $isval
| ($panel | map({item: item(.id), g: (.id|split("-")|.[-1]), v: .reference[3]}) | unique_by(.item + " " + .g)) as $vals
| ($panel | map(geo)) as $G
| [$ix[0][] as $i | $panel[$i] as $row | $G[$i] as $r
   | $r.t as $t | $row.reference[3] as $w | ($row.id|split("-")) as $id | item($row.id) as $it | $id[-1] as $g
   | $val[flipg($id)|join("-")] as $o | $val[flips($id)|join("-")] as $sv | $val[flipg(flips($id))|join("-")] as $x
   | $r.ans as $ans | $naming[$g] as $ng | $naming[if $g == "job" then "home" else "job" end] as $no
   | ([$vals[] | select(.g == $g and .item != $it) | .v | ckey(.)] | map({(tostring): true}) | add) as $has
   | [$t[] | ckey(.)] as $tk
   | def take($ss):
       ([$ss[] as $s
          | ([range(([$s-$reach, 0] | max); $s) as $k | select($has[$tk[$k]|tostring]) | $k] | last) as $l
          | if $l != null then {k: $l, d: ($s - $l), s: $s} else empty end] | sort_by(.d, -.s) | first) as $ch
       | if $ch == null then "none" else $t[$ch.k] as $tok
         | if $tok == $w then "a" elif $tok == $o then "o" elif $tok == $sv then "s" elif $tok == $x then "x"
           elif $isval[$tok|tostring] then "v" else "w" end end;
     def read($pp): {pick: plabel($r; $pp.picked), cat: (if ($pp.picked|length) == 1 then take($pp.picked) else "none" end)};
     (if $ans == null then null elif $ans.s == $r.st[0] then "A" else "B" end) as $asked
     | ($r.A | unique) as $ua | ($r.B | unique) as $ub
     | ($r.Q | any(.[]; . == $ng)) as $inq
     | ([($ua - $ub)[] | select(. != $ng and . != $no) | con($ng; $no; .) | . + {side: "A"}]
        + [($ub - $ua)[] | select(. != $ng and . != $no) | con($ng; $no; .) | . + {side: "B"}]
        | if $inq then . else [] end) as $cs
     | def cread($m; $strict): ($cs | map(select(cpass($m; $strict)))) as $p
         | pickby($r; cbest($p[] | select(.side == "A")); cbest($p[] | select(.side == "B")); cover(.[0]; .[1]));
       ([(($ua - $ub)[] | {s: ., side: "A"}), (($ub - $ua)[] | {s: ., side: "B"})]
        | map(.side as $sd | pairof($ng; .s) | . + {side: $sd}) | map(select(counts and (.same | not)))
        | if $inq then . else [] end) as $ps
     | pickby($r; best($ps[] | select(.side == "A")); best($ps[] | select(.side == "B")); over(.[0]; .[1])) as $nq
     | cread(2; false) as $main
     | ($cs | map(select(cpass(2; false)))) as $p2
     | {i: $i, g: $g, o: $id[-2], asked: $asked, name_in_q: $inq,
        bnone: take($r.st), right: (if $ans == null then "none" else take([$ans.s]) end),
        nq: read($nq),
        main: (read($main) + {by: ($main.by | brief)}),
        gt1: read(cread(1; true)), ge4: read(cread(4; false)),
        ask_best: (cbest($p2[] | select(.side == $asked)) | brief),
        other_best: (cbest($p2[] | select(.side != $asked)) | brief)}]
| . as $pp
| def sumread(f): {pick: tally(f | .pick), cat: tally(f | .cat),
                   a_by_order: (map(select((f | .cat) == "a")) | tally("\(.g) \(.o)"))};
  ($pp | map(select(.main.pick == "one, wrong"))) as $wrong
  | {prompts: length, tokens: $N, window: $k.window, least: $lst, by_group: tally(.g), asked: tally(.asked),
     name_absent: ($pp | map(select(.name_in_q | not)) | length),
     bnone: tally(.bnone), right: tally(.right),
     nq: sumread(.nq), main: sumread(.main), gt1: sumread(.gt1), ge4: sumread(.ge4),
     wrong: {n: ($wrong | length),
             asked_holds: ($wrong | tally(if .asked == null then "no answer" elif .ask_best == null then "no" else "yes" end)),
             top: ($wrong | map("\(.g) \(.main.by.s) \(.main.by.tenths)") | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:10]),
             asked_top: ($wrong | map(select(.ask_best != null) | "\(.g) \(.ask_best.s) \(.ask_best.tenths)") | group_by(.) | map({k: .[0], n: length}) | sort_by(-.n, .k) | .[0:10])},
     miss: ($pp | map(select(.main.pick != "one, right"))
            | {n: length, pick: tally(.main.pick), asked_holds: tally(if .asked == null then "no answer" elif .ask_best == null then "no" else "yes" end)}),
     named: ([0, 1, 440, 450, 2485, 582, 261, 280, 315, 714, 1146]
             | map(. as $s | ([con($naming.job; $naming.home; $s)] | first) as $x
                   | if $x == null then {s: $s, listed: false}
                     else {s: $s, listed: true, job: $x.ng, home: $x.no, stands: $k.word_stands[$widx[$s|tostring]], job_over_home: ($x | ctenths)} end)),
     per_prompt: $pp}
```

Checked before this plan, on row 171's hand-built paraphrase panel, with
synthetic count reports (naming tokens 46 and 47, 1,000 stands each, floor
30):
- **Name pairs at ten times chance.** Every read picks the asked statement
  on 16 of 16.
- **A statement token near both names** ((46, 20) and (47, 20) at ten times
  chance, beside (46, 30) and (47, 31)). nq ties on the 8 home prompts and
  picks both. The contrast gives 20 a c of 1, so it never counts, and every
  contrast read is right on 16.
- **A statement token that stands once in the count** (row 172's second
  test). nq is wrong on 8, because that token is far over chance near
  either name. Its contrast is 1, so the contrast reads are right on 16.
- **A token three times nearer the asked name.** It counts in the main read
  and gt1, but not in ge4, which picks none on those 8.
- **A token near both names in one statement only** (row 172's tie test).
  The job prompts are right. The home prompts have no token at least
  twice as near home, so the read picks none on 8. The miss tally reports
  "no" on those 8.
- On six reports and both hand-built panels, nq here equals row 173's nq
  prompt by prompt, and bnone and right repeat. The control fails when one
  pick is changed by hand.
- The table of named tokens gives 100 tenths for 320 near job against 32
  near home, and 5 for 32 against 64.

Expectations, my guesses:

1. Instrument: the control holds on all eight outputs, and every jq error
   file is empty. ng is among the q4 tokens on every prompt (name absent 0).
   If either fails, nothing else is quoted (9 in 10).
2. At W 16, ids 0 and 1 each stand between two thirds and one and a half
   times as near job as home (tenths 6 to 15), so neither counts in the
   main read (7 in 10).
3. The main read picks the asked statement on more of blind s's 313 than
   nq's 145 (7 in 10).
4. It picks the asked statement on at least 205 of the 313 (4 in 10).
5. It takes the answer on fewer than 200 of the 313 (8 in 10).
6. It picks none on at most 60 of the 313 (5 in 10).
7. On the 199 exact it takes the answer on at least 100 (4 in 10).
8. At W 4 the main rule picks the asked statement on fewer of the 313 than
   at W 16 (6 in 10).
9. Wherever job's answer count is at least 50, job's two orders are within
   two to one (8 in 10).
10. On at least half of the main read's misses with an answer, the asked
    statement holds a counting token (5 in 10).

What the read decides, judged on the main read on blind s (the 313 and the
199 exact):
- **The answer on at least 200 of the 313, with o at most 30 and job's
  orders within two to one, and at least 120 of the 199 exact.**
  - Then the naming contrast in ordinary D87 text carries blind s's link.
  - Next is a plan to read blind q and blind qs the same way. Their ids need
    a new count with the existing binary, so the plan comes first.
  - A pass there leads to a build plan for the contrast table in the
    reader: a sheet, a non-author FIT and the owner's word.
- **Otherwise, the asked statement holds no counting token on at least half
  of the misses with an answer.**
  - Then within 16 places D87 sets no token of those asked statements
    clearly nearer the asked name.
  - Next is a plan for a count at a wider window (W 64) with the existing
    binary. That is a new pass over D87, about a minute, and no build.
- **Otherwise.**
  - Then D87's name-near tokens stand in both statements, and the panel's
    wording is not tied to its name in D87.
  - The link must come from TRAIN in the panel's format. Next is a plan for
    TRAIN wording variety, which is a build: plan first, then the owner's
    word.
- A variant (gt1, ge4, W 4) that passes where the main read does not is
  named as a candidate for the next plan's sheet, never as this read's
  result.

### Result (2026-11-27)

Plan `0e6485fe1d4a`. wick host, `runs/c447/kindcon`, run script
`kindcon-run.sh` (68fb1218b112), `kindcon.jq` as committed (fe8a9ba778c6).
jq over row 172's W 16 and W 4 count reports: no new pass over D87, no
build, no train, no GPU. Development panels, no bar.
- The eight outputs took 2.0 s together. Every jq error file is empty, and
  every input is hashed in `inputs.sha256`.
- The control holds on all eight outputs. bnone and right repeat row 173
  prompt by prompt, and at W 16 nq repeats row 173's name-pair read prompt
  by prompt.
- ng is among the q4 tokens on every prompt (name absent 0).
- At W 4, nq on blind s's 313 again gives 145 right and 168 wrong. That is
  a coincidence of totals: the two reports' hashes differ, and the two
  reads differ on 120 prompts.
- The tables are counts read from the outputs. The split by group is a view
  of the per-prompt outputs, not a new count.

Negatives first:

- **The name contrast does not carry blind s.**
  - The main read (W 16, at least twice as near) picks the asked statement
    on 139 of the 313, under nq's 145. It takes the answer on 116, with o
    78. The bar was 200 and 30.
  - It picks none on 92.
  - On the 199 exact it picks the asked statement on 58 and takes the
    answer on 53, under row 172's 66 and bnone's 73.
- **No variant carries it either.** Over 1 picks 173 and takes 146 (o
  125). At least 4 picks 110. W 4 picks 120 on the 313, and on the exact
  set picks 103 and takes 84 (bar 120).
- **Job's statement holds no token clearly nearer the job name.**
  - On the 313, job picks the asked statement on 84 of 256, the other on
    80, and none on 92.
  - On 158 of job's 168 misses with an answer, the job statement holds no
    token with near at least 100 that stands at least twice as near 2997
    as 2097.
  - Its wrong picks are won by tokens in the home statement that stand
    nearer 2997: 388 (5.1 times) on 25, 440 (33.8 times) on 24 and 275 (5.9
    times) on 21.
- **Home splits by set.**
  - On the 313's 57 home prompts the contrast picks the asked statement on
    55.
  - On the 199 exact (all home) it picks it on 58. There the asked
    statement holds a counting token on all 138 misses with an answer, but
    the job statement holds one nearer 2097: 2175 (14.9 times), 919 (11.1)
    and 3099 (6.3).
  - 3099 wins on 26 of those and is the asked statement's best on 23
    others, so it stands in either statement.
- **The decision rule fires narrowly.** Its second case asks whether the
  asked statement holds no counting token on at least half of the misses
  with an answer.
  - On the 313 that is 158 of 169. On the 199 exact it is 0 of 138.
    Together it is 158 of 307, just over half.
  - The second case holds for job. Home's exact set is the third case.
- Guesses 3, 4, 6, 7 and 10 failed (below).
- One contrast rule over the whole TRAIN stream, with windows crossing
  records, and no test against chance. Ids and counts only.

What each read gives on blind s:

| read | 313: asked statement picked | other | none | a | o | 199 exact: picked | a |
|---|---|---|---|---|---|---|---|
| row 172's main (q4 other pairs, over chance) | 201 | 112 | 0 | 162 | 102 | 76 | 66 |
| nq (row 173: name pairs over chance) | 145 | 168 | 0 | 123 | 144 | 54 | 53 |
| contrast at least 2, W 16 (main) | 139 | 82 | 92 | 116 | 78 | 58 | 53 |
| contrast over 1, W 16 | 173 | 140 | 0 | 146 | 125 | 58 | 53 |
| contrast at least 4, W 16 | 110 | 72 | 131 | 91 | 67 | 58 | 53 |
| contrast at least 2, W 4 | 120 | 166 | 27 | 103 | 130 | 103 | 84 |

Job's answers by order in the main read: 36 forward and 37 reverse (W 4: 37
and 30).

The named tokens at W 16 (near each name, and job over home per stand of
each name, rounded down to the tenth; 2997 stands 98,673 times, 2097
43,898):

| token | near 2997 | near 2097 | stands | job over home |
|---|---|---|---|---|
| 0 | 1,394 | 533 | 519,606 | 1.1 |
| 1 | 1,381 | 546 | 519,581 | 1.1 |
| 440 | 1,371 | 18 | 15,556 | 33.8 |
| 450 | 5,850 | 2,716 | 2,807,824 | 0.9 |
| 2485 | 81 | 69 | 32,143 | 0.5 |
| 582 | 161 | 306 | 85,601 | 0.2 |
| 261 | 22,882 | 12,198 | 11,606,795 | 0.8 |
| 280 | 4,498 | 2,843 | 4,190,817 | 0.7 |
| 315 | 12,332 | 11,478 | 9,030,314 | 0.4 |
| 714 | 1,909 | 1,438 | 2,146,819 | 0.5 |
| 1146 | 553 | 918 | 391,491 | 0.2 |

On blind same, the W 16 main read picks the asked statement on 246 of the
313 and takes 197 (o 67). On its 199 exact it picks 118, where nq picked
17.

Guesses:

1. Instrument: held.
2. Ids 0 and 1 between two thirds and one and a half times as near job as
   home at W 16: held (1.1 each), so neither counts.
3. The main read picks the asked statement on more than nq's 145: failed
   (139).
4. At least 205: failed.
5. The answer on fewer than 200: held (116).
6. None on at most 60: failed (92).
7. At least 100 answers on the 199 exact: failed (53).
8. W 4 picks the asked statement on fewer than W 16: held (120 against
   139).
9. Job's orders within two to one wherever job's answer count is at least
   50: held (36 and 37; W 4 37 and 30).
10. The asked statement holds a counting token on at least half of the
    misses with an answer: failed on the 313 (11 of 169) and together (149
    of 307), held on the 199 exact (138 of 138).

Reading:
- The contrast does what it was built to do with ids 0 and 1: each stands
  1.1 times as near job as home, and neither counts.
- What D87 sets nearer one name than the other does not follow the panel's
  statements.
  - Job's statement mostly holds no such token.
  - Tokens D87 sets far nearer one name stand in the other group's
    statement: 440 (33.8 times nearer job) in home's, 2175 (14.9 times
    nearer home) in job's. 3099 stands in either: it wins 26 and is the
    asked statement's best on 23.
- Row 171's named job statement tokens stand nearer home's name: 450 at
  0.9 and 2485 at 0.5. Its home tokens stand nearer their own name: 582
  about four times, 315 about twice, 261 and 280 under one and a half
  times. Only 582 and 315 reach the main read's twice.
- Home on the 313 is the one place the contrast picks well (55 of 57).
  The same group on the 199 exact picks 58.
- By the plan's rule (the second case, narrowly), the next is a plan for a
  count at a wider window (W 64) with the existing binary: a new pass over
  D87, about a minute, and no build. It can only reach job's misses. Home's
  exact set, where the nearer tokens stand in the wrong statement, is the
  third case, which points to TRAIN wording variety.

## The W 64 count: plan and expectations (2026-11-27)

After the owner's "Plan W 64 count", following row 174. Written and
committed before any count on wick.

Row 174 found that on 158 of job's 168 misses with an answer, job's
statement holds no token standing at least twice as near 2997 as 2097
within 16 places. This count asks one thing: does a wider window, 64
places each side, bring job's statement tokens nearer the job name?

**No build.** It is a new pass over the D87 TRAIN stream with the existing
binary.
- `kin-probe count` on wick (`target/release/kin-probe`, sha256
  `e54b92a2d83ddb6503ab525ea425b33f4bf1da4ab2c33047b16b31e494c69a01`, as
  row 172). The run stops if the hash differs. The binary has no window
  limit: each stand of a span reads the places from W before it to W after
  it, cut at the stream's ends.
- The stream is wick's `data/src/train.tokens.u16`, as row 172. It is only
  read, and nothing leaves wick.
- The ids are row 172's (`runs/c447/kind87/ids.json`): 31 question tokens
  as spans and 258 statement tokens as words.
- Row 172's W 16 took 43 s at 8.17 GB peak. wick has about 35 GB free, and
  its GPU is in use by another job and is not touched.
- It is a host count, not a model read and not a milestone count. The
  count's instrument limits are row 172's: the header adds 32 words, a
  window crosses record boundaries, and a stand counts a word once. A
  window of 64 crosses more boundaries than 16.

The reads over the W 64 count, both unchanged programs:
- **Main:** row 174's contrast read (`kindcon.jq`, fe8a9ba778c6): near
  at least 100 and contrast at least 2, with the over 1 and at least 4
  variants and nq (row 173's name pairs over chance, now at W 64).
- **Also reported:** row 172's pair read (`kind87read.jq`, a2e1c6560899),
  q4, other, strict, at W 64.
- Both on blind s and blind same, each on row 161's 313 missed and 199
  exact. The value read, bnone and right are row 167's.

Why the contrast may flatten at a wider window: a token with no tie to
either name stands near each about in proportion to the window, so its
contrast tends to 1 as the window grows. A token with a real tie keeps a
contrast over 1, but each near count gains more untied stands. So a wider
window may give job's statement more tokens with near at least 100, and
fewer of them at twice.

The count control (`kind64cmp.jq`), against row 172's W 16 count:
- Same stream length, ids and stands.
- Every near at W 64 is at least its near at W 16, since every place within
  16 is within 64.
- No near passes its span's stands, since a stand counts a word once.
- If any of these is false, the run stops before any read.

```
# claude-447: the W 64 count against row 172's W 16 count ($a, $b: two `kin-probe count` reports). Same stream, ids and stands; a span's near can only grow with the window, since every place within 16 is within 64; and no near passes its span's stands, since a stand counts a word once. Counts only.
$a[0] as $x | $b[0] as $y
| {window: [$x.window, $y.window],
   same_ids: ($x.tokens == $y.tokens and $x.words == $y.words and $x.spans == $y.spans
              and $x.word_stands == $y.word_stands and $x.span_stands == $y.span_stands),
   grows: ([range(0; $x.near | length) as $i | range(0; $x.near[$i] | length) as $j
            | $y.near[$i][$j] >= $x.near[$i][$j]] | all),
   capped: ([range(0; $y.near | length) as $i | $y.near[$i][] <= $y.span_stands[$i]] | all),
   grew: ([range(0; $x.near | length) as $i | range(0; $x.near[$i] | length) as $j
           | select($y.near[$i][$j] > $x.near[$i][$j])] | length),
   cells: ([$x.near[][]] | length)}
| . + {ok: (.window == [16, 64] and .same_ids and .grows and .capped)}
```

The decision numbers (`kind64-sum.jq`), from the main read's two outputs on
blind s:

```
# claude-447: the W 64 count's decision numbers, from the contrast read's two outputs on blind s ($m: row 161's 313 missed; $e: the 199 exact). The main read is kindcon.jq's main (contrast at least 2, near at least 100). Job's misses with an answer: job prompts the main read does not pick right, where an answer is in reach; "holds none": the asked statement holds no counting token there. Counts only.
($m[0]) as $M | ($e[0]) as $E
| ($M.per_prompt | map(select(.g == "job" and .main.pick != "one, right" and .asked != null))) as $jm
| {window: $M.window, prompts: $M.prompts, exact_prompts: $E.prompts,
   picked: ($M.main.pick["one, right"] // 0), none: ($M.main.pick.none // 0),
   a: ($M.main.cat.a // 0), o: ($M.main.cat.o // 0),
   job_orders: [($M.main.a_by_order["job forward"] // 0), ($M.main.a_by_order["job reverse"] // 0)],
   exact_picked: ($E.main.pick["one, right"] // 0), exact_a: ($E.main.cat.a // 0),
   job_misses_with_answer: ($jm | length),
   job_asked_holds_none: ($jm | map(select(.ask_best == null)) | length)}
| . + {bar: (.a >= 200 and .o <= 30 and .exact_a >= 120
             and ((.job_orders | add) < 50 or ((.job_orders | min) * 2 >= (.job_orders | max))))}
| . + {rule: (if .bar then 1 elif .job_asked_holds_none * 2 <= .job_misses_with_answer then 2 else 3 end)}
```

Checked before this commit:
- `kind64cmp.jq` on hand-built counts: a count that grows passes. A near
  that falls, a near above its span's stands, a changed stand, and a W 16
  count read as W 64 each fail.
- `kind64-sum.jq` on row 174's W 16 and W 4 outputs on wick gives row 174's
  numbers exactly. At W 16: 139 picked, none 92, a 116, o 78, orders 36
  and 37, exact a 53, and 158 of job's 168 misses with an answer holding
  none, which is rule 3 under this plan's rules. At W 4: 120 picked, a 103,
  o 130, exact a 84, and 108 of 177, also rule 3.
- On hand-built outputs: the bar passes at its edges (a 200, o 30, orders
  40 and 20, exact a 120). It fails at o 31 or orders 40 and 19. Rule 2
  fires at exactly half holding none, and rule 3 above half.

The run (`kind64-run.sh`, 649cf680a944, written to wick after this
commit):
1. Stops if `runs/c447/kind64` exists or an earlier output is missing.
   Checks the binary's hash. Copies the programs and itself into the
   folder and hashes every input.
2. Counts row 172's nine-token stream at W 1 and W 64. It stops unless
   these give `[9,[4,1],[3],[[2,1]]]` (row 172's) and `[9,[4,1],[3],[[3,3]]]`
   (at W 64 every stand of 5 has both words in reach).
3. Counts D87 at W 64 with row 172's ids, with time and peak memory.
4. Runs the count control, and stops if it is false.
5. Reads blind s and blind same on the 313 and the 199 with both programs.
   On each, checks that bnone and right repeat row 173 prompt by prompt.
6. Writes `decision.json` from the main read on blind s.

If a control is false anywhere, nothing else is quoted.

Guesses, before the count:
1. The instrument holds: both fixtures, the count control, bnone and right
   on all four outputs, every error file empty, name absent 0, no id
   missing in the pair read (9/10).
2. The W 64 count takes under 3 minutes at under 9 GB peak (8/10).
3. Ids 0 and 1 stand between two thirds and one and a half times as near
   job as home (tenths 6 to 15) (8/10).
4. 440 stays at least 4 times nearer job than home (7/10).
5. The main read picks the asked statement on more than W 16's 139 of 313
   (4/10).
6. It takes the answer on fewer than 200 of 313 (9/10).
7. On the 199 exact it takes the answer at most W 16's 53 times (6/10).
8. The asked statement holds no counting token on more than half of job's
   misses with an answer, which is rule 3 (6/10).
9. Job's orders within two to one wherever job's answer count is at least
   50 (8/10).
10. Row 172's pair read at W 64 picks the asked statement on fewer than its
    W 16's 201 (6/10).

Decision rules, judged on the main read at W 64 on blind s, from
`decision.json`:
1. **Bar:** at least 200 answers of 313 with o at most 30. Job's orders
   within two to one where job's answers number at least 50. At least 120
   answers on the 199 exact.
   - Next: plan the blind q and qs counts (a new count of their ids with
     the existing binary), then a build plan.
2. **No bar, job reached:** the asked statement holds a counting token on
   at least half of job's misses with an answer. The window reaches job's
   statement, and the read still loses to the other statement's tokens.
   - Next: plan TRAIN wording variety. That is a build, so the owner's word
     comes first. The plan names the tokens that win wrong picks at W 16
     and W 64.
3. **Otherwise:** a wider window does not bring job's statement nearer the
   job name.
   - Next: plan TRAIN wording variety, a build, with the owner's word
     first.
   - The D87 name contrast closes at this configuration: these ids, the q4
     naming token, and windows of 4, 16 and 64. That closes the
     configuration, not the mechanism.
- Home's exact set is rule 3's situation of row 174 in any case. Rules 2
  and 3 both lead to a TRAIN plan. They differ in what that plan must
  meet, and in whether this line closes.
- A variant (over 1, at least 4) or row 172's pair read that passes where
  the main read does not is named as a candidate for the next plan's
  sheet, never as this count's result.

### Result (2026-11-27)

Plan `82d46aefa175`. wick host, `runs/c447/kind64`, run script
`kind64-run.sh` (649cf680a944), programs as committed (`kind64cmp.jq`
cb6818c42ae6, `kind64-sum.jq` 7ac271c5e6b8, `kindcon.jq` fe8a9ba778c6,
`kind87read.jq` a2e1c6560899). The existing `kin-probe` binary
(e54b92a2d83d, checked) over `data/src/train.tokens.u16` (c6cba29ead4c…, as
row 172). No build, no train, no GPU. Development panels, no bar.
- Both fixtures gave their hand counts: `[9,[4,1],[3],[[2,1]]]` at W 1,
  `[9,[4,1],[3],[[3,3]]]` at W 64.
- The W 64 count took 1 min 31 s at 8.17 GB peak.
- The count control holds. The stream length, ids and stands equal row
  172's, no near passes its span's stands, and every one of the 7,998
  nears is above its W 16 value.
- bnone and right repeat row 173 prompt by prompt on all four outputs.
  The naming token is among the q4 tokens on every prompt, no id is
  missing in the pair read, and every jq error file is empty.
- The decision numbers are `decision.json`. The splits by order and region
  below are a view of the per-prompt outputs, not a new count.

Negatives first:

- **The wider window does not carry blind s.**
  - The main read (contrast at least 2, W 64) picks the asked statement on
    181 of 313 and takes the answer on 152, with o 114. The bar was 200
    and 30.
  - On the 199 exact it takes 73 (bar 120).
  - Job's answers come 80 forward and 30 reverse, outside two to one.
- **Job's reach is ids 0 and 1, and it picks by position.**
  - At W 64, ids 0 and 1 stand 2.8 times as near 2997 as 2097, so both
    count. At W 16 they stood 1.1 times as near, and neither counted.
  - Id 0 decides 200 of job's 256 prompts. On all 200 it stands in region
    A, the first statement, so the read picks A: right on the 100 where
    the answer is in A, wrong on the 100 where it is in B.
  - Job splits 128 right and 128 wrong. Id 0 wins 100 of the 128 wrong
    picks, and 440 (10.1 times nearer job) wins 24.
- **Rule 2 fires on the letter, on a weak test.**
  - The asked statement holds a counting token on all 124 of job's misses
    with an answer, against 10 of 168 at W 16.
  - But on every one of the 124 its best is id 1 (112) or id 0 (12).
  - The output keeps only each region's best. So whether any job wording
    token counts beneath ids 0 and 1 is not known from it.
- **Home's exact set is not carried.** It takes 73 of 199 at W 64, against
  53 at W 16 and 84 at W 4. The job statement holds a token nearer 2097
  that beats the asked best on 112 of its 115 wrong picks: 1840 (7.7
  times) on 29, 1239 (7.2) on 27, 2175 (6.4) on 26, 816 (3.3) on 21.
- **Blind same falls.** Its main read picks 152 of 313 at W 64, against
  246 at W 16.
- Guesses 3, 7, 8, 9 and 10 failed (below).
- One window over the whole TRAIN stream, crossing records, and one
  contrast rule. Ids and counts only.

What each read gives on blind s:

| read | 313: asked statement picked | other | none | a | o | 199 exact: picked | a |
|---|---|---|---|---|---|---|---|
| contrast at least 2, W 16 (row 174's main) | 139 | 82 | 92 | 116 | 78 | 58 | 53 |
| contrast at least 2, W 64 (main) | 181 | 132 | 0 | 152 | 114 | 84 | 73 |
| contrast over 1, W 64 | 181 | 132 | 0 | 152 | 114 | 84 | 73 |
| contrast at least 4, W 64 | 81 | 32 | 200 | 70 | 32 | 59 | 53 |
| nq (name pairs over chance), W 64 | 181 | 132 | 0 | 152 | 114 | 80 | 70 |
| row 172's pair read, W 16 | 201 | 112 | 0 | 162 | 102 | 76 | 66 |
| row 172's pair read, W 64 | 204 | 109 | 0 | 164 | 99 | 82 | 74 |

The main read and nq agree on all 313 prompts at W 64, and differ on 102
of the 199 exact.

The named tokens at W 64 (near each name, and job over home per stand of
each name, rounded down to the tenth):

| token | near 2997 | near 2097 | stands | job over home | at W 16 |
|---|---|---|---|---|---|
| 0 | 14,387 | 2,226 | 519,606 | 2.8 | 1.1 |
| 1 | 14,381 | 2,236 | 519,581 | 2.8 | 1.1 |
| 440 | 1,691 | 74 | 15,556 | 10.1 | 33.8 |
| 450 | 15,506 | 8,806 | 2,807,824 | 0.7 | 0.9 |
| 2485 | 374 | 283 | 32,143 | 0.5 | 0.5 |
| 582 | 621 | 845 | 85,601 | 0.3 | 0.2 |
| 261 | 38,845 | 24,471 | 11,606,795 | 0.7 | 0.8 |
| 280 | 9,966 | 9,435 | 4,190,817 | 0.4 | 0.7 |
| 315 | 75,357 | 23,538 | 9,030,314 | 1.4 | 0.4 |
| 714 | 12,539 | 5,628 | 2,146,819 | 0.9 | 0.5 |
| 1146 | 2,218 | 2,679 | 391,491 | 0.3 | 0.2 |

From W 16 to W 64, near 2997 grew about ten times for ids 0 and 1 and six
times for 315. Near 2097 grew four and two times. The window moves these
common tokens toward the job name.

Guesses:

1. Instrument: held.
2. Under 3 minutes at under 9 GB: held (1 min 31 s, 8.17 GB).
3. Ids 0 and 1 between two thirds and one and a half times as near job as
   home: failed (2.8 each).
4. 440 at least 4 times nearer job: held (10.1).
5. The main read picks the asked statement on more than 139: held (181).
6. The answer on fewer than 200: held (152).
7. At most 53 answers on the 199 exact: failed (73).
8. The asked statement holds no counting token on more than half of job's
   misses with an answer: failed (0 of 124).
9. Job's orders within two to one: failed (80 and 30).
10. Row 172's pair read picks fewer than its 201: failed (204).

Reading:
- The wider window does reach job's statements, but through ids 0 and 1,
  which stand one in each statement region. A pick decided by them is a
  pick by position. That is the instrument's limit, not the statements'
  wording near the job name.
- The contrast cancels a token's own stands, but not a change in where a
  token stands relative to each name. At W 64, ids 0 and 1, and 315, stand
  in the job name's wider surroundings more than in the home name's.
- On home's exact set, the tokens that beat the asked statement change
  with the window (W 16: 2175, 919, 3099; W 64: 1840, 1239, 2175, 816). At
  every window they stand in job's statement.
- By the plan's rule (the second case, on the letter), the next is a plan
  for TRAIN wording variety. That is a build, so the owner's word comes
  first. The plan must name the tokens that win wrong picks at W 16 and
  W 64, and it must meet ids 0 and 1.
- A candidate for that plan's sheet, not a result here: the W 64 contrast
  read with ids 0 and 1 left out. It is jq over this count, with no new
  pass. It would tell whether any job wording token counts beneath them.

## TRAIN wording variety for the named reader: plan and expectations (2026-11-27)

After the owner's "Plan TRAIN variety", given in answer to "Plan TRAIN
wording variety, which is a build?". Written and committed before any
TRAIN is drawn, trained or read on wick. The sheet is
[m2-train-variety-named-reader-2026-11-27.md](../../../../harness/prep/m2-train-variety-named-reader-2026-11-27.md);
its FIT and my pre-run review come before the run.

Negatives first:

- Nothing is measured yet. No source change and no build: the binary is
  `conjunction-probe-v106` and the reader is `n2rf1`. "A build" here is a
  new TRAIN stream, not new code.
- This is not the first wording told in TRAIN. Rows 41 and 54 to 57 told
  one more job or home opening each, to an older reader (`68cacae1…`, frame
  tables and a kin table):
  - A told statement that shares no token with the question was not read.
  - `My home is in` cost 1,702 replies through a last word shared with the
    job statements and a value piece.
  - A clean third home wording cost nothing and gained nothing.

  The named reader has not been trained on more than the base grammar's
  two openings a role.
- The added wording is this lab's development wording and the fresh
  level's sixteen statements, by a fresh-context agent of the same lab.
  All of it was read and tuned against as development panels, and those
  panels become TRAIN wording for this reader. They are not read here.
- The blind and third q and qs panels ask four questions that also stand
  in the development levels. The rule below leaves them out of TRAIN, so
  those panels test only questions TRAIN still lacks.
- One draw of the variety stream; `base` and `n2` are not trained; the
  order-free and carry readers are not covered. Development panels, no
  milestone number.

What is fixed before this plan: the grammar, with ids and counts only,
and no panel or reader count.
- **Recipe.** `m2-format` reads no case to draw TRAIN. Row 41 made row
  33's stream again byte for byte from the old grammar with no cases.
  The run checks this first for the base grammar against `data/m2fmt`
  (`bfbf581256a1`).
- **The variety grammar** is `var-grammar.jq` below over the base grammar
  and the four development wording files: `reword-dev-20261121` (frame,
  near, relation), `20261122b` (relation questions), `20261123` (nohead)
  and `reword-fresh-20261124` (fresh).
  - It holds 19 job openings, 18 home openings and 20 questions a role,
    against the base's 2, 2, 6 and 6.
  - Before the left-out step, 1 opening and 4 questions equal one of the
    read panels' (blind and third, either role). The 4 are all of the read
    panels' questions. They are left out, and the check gives 0.
  - No opening or question stands in both roles. Exactly one last token
    ends an opening of each role (row 56's first cause, reported, not
    removed).
  - The pool falls from 2,534 to 2,443, and no opening token is in it.
  - sha256 `a7825f4e3490d772…`.
- **The tokens rows 174 and 175 named** (ids only):
  - Wrong picks at W 16: 440; on home's exact set, 2175, 919 and 3099.
    At W 64: 1840, 1239, 2175 and 816.
  - In the base grammar none of them stands in an opening or question.
    440, 2175, 919, 1840, 1239 and 816 are pool tokens, that is TRAIN
    values.
  - In the variety grammar, 919 stands in one job opening, and 1840 in
    one home opening and one job question; both leave the pool. 440, 2175,
    1239 and 816 stay values; 3099 is in neither.
  - The job name of rows 172 to 175, 2997, stands in no opening or
    question of either grammar, only in the job reply. The home name,
    2097, stands in 2 home openings and 4 home questions of the base and
    in 5 and 11 of the variety grammar.
- **Ids 0 and 1** (BOS and EOS) stand at fixed places of every turn, in
  both roles, in every TRAIN case and every panel prompt, so TRAIN gives
  them no role, with or without variety.
  - Rows 174 and 175 found them deciding by position in a D87 count. The
    reader does not read D87.
  - Whether a pair row on id 1 decides the reader's blind s picks is not
    counted here.
  - The candidate of row 175, the W 64 contrast read with ids 0 and 1
    left out, is a D87 count. It is not taken by this plan.

The run (wick 4090, `runs/c447/var1`, script `var1-run.sh`, laptop copy
`local/c443/r117/`; all steps and pins in the sheet):
1. The pins; the recipe check; the grammar, pinned, with its facts, the
   left-out check and the overlap of the read openings' ids.
2. The variety stream `data/m2fmt-var`: 20,000 cases, seed 1.
3. `n2rf1` trained on it (`var`) and on `data/m2fmt` (`ctl`), as the
   seed-2 run trained: host `reader-save`, `reader-gpu-train` against it,
   and `reader-gpu` on the fifteen panels.

Expectations, my guesses:

1. `RECIPE OK` (9 in 10).
2. Both GPU trains equal the host, the same on a second run, and all 30
   reads equal the host replay (9 in 10).
3. `ctl` gives seed 1's earlier counts on all fifteen panels, blind q 76
   and qs 11 included (8 in 10).
4. `var` keeps 512 on `m2-reply512` and both stated panels, and at least
   504 on blind same and third same (6 in 10).
5. `var` stays 0 on every swapped and untold panel (8 in 10).
6. `var` blind s above 199 (5 in 10); at least 231 (3 in 10); at least 256
   (2 in 10).
7. `var` third s at least 382 (5 in 10).
8. `var`'s q and qs counts within 16 of `ctl`'s on all four (6 in 10).
9. On blind and on third, more of the read job openings' distinct ids
   stand in job openings only than in home openings only, and the same
   for home (6 in 10).
10. `var`'s host file holds more held rows than `ctl`'s (8 in 10).

What the run decides, by the sheet's bar, on `var` against `ctl`:
- **Cost**: `var` under 504 on any of the five panels `ctl` answers in
  full, or above 0 on a swapped or untold panel.
  - Next: a trace of the lost prompts against row 56's two causes,
    before any other plan.
- **PASS**: no cost, `var` blind s at least 256, and third s at least
  `ctl`'s less 32. TRAIN in the panel's format carries the link for
  these wordings.
  - Next: a sheet for a panel whose statements a new hand writes, never
    in any TRAIN, read once by `var` and `ctl`.
- **Partial**: neither, and blind s or third s at least 32 above `ctl`.
  - Next: a trace of which bases gained, from the reports and host reads
    of `var`. No train.
- **None**: otherwise. TRAIN wording variety at this size closes for
  `n2rf1` at this configuration.
  - Next: a host trace of where `var`'s replies copy from on blind s's
    misses. No train.
- A `ctl` count that differs from seed 1's is reported first, and the
  comparison uses `ctl`'s counts.

The programs (`jq` 1.7 on wick). Fixtures checked by hand on the laptop,
from a base grammar with one opening and one question a role, two level
files and one read file:
- The grammar keeps the shared job opening once and leaves out the read
  opening and the read question.
- The pool keeps only the tokens of no opening or question.
- The check gives 1 opening and 1 question before the left-out step and
  0 after it.
- The facts report a question in both roles and a pool token in an
  opening.
- The overlap counts own 2 and neither 1 for each role.

`var-grammar.jq`:

```jq
# The variety grammar: the base grammar ($base) with the statement openings
# and questions of every wording level in the input files added to each role
# (index 0 job, 1 home), except any that equals an opening or question of a
# read panel's wording ($x, the read wording files, either role). An opening
# or question already there is not added twice; each role's list is sorted
# by id. Every token of an opening or question is taken out of the value
# pool.
# Use: jq -n --slurpfile base BASE --slurpfile x READ_LEVELS -f var-grammar.jq LEVELS...
$base[0] as $g
| [$x[] | .levels[]] as $xl
| def keyset(f): [f] | map({key: tojson, value: true}) | from_entries;
  {statements: keyset($xl[] | (.statements // [])[]?[]),
   queries: keyset($xl[] | (.queries // [])[]?[])} as $out
| [inputs | .levels[]] as $lv
| def grow(k): [range(0; 2) as $r
    | ($g[k][$r] + [$lv[] | ((.[k] // [])[$r] // [])[] | select($out[k][tojson] | not)])
    | unique];
  grow("statements") as $st
| grow("queries") as $q
| keyset($st[][][], $q[][][]) as $used
| $g + {statements: $st, queries: $q,
        pool: [$g.pool[] | select($used[tojson] | not)]}
```

`var-facts.jq`:

```jq
# Facts of a grammar, ids and counts only: openings and questions a role,
# the pool's size, openings and questions that stand in both roles, last
# tokens an opening of each role ends in that an opening of the other ends
# in too, and tokens of an opening or question still in the pool.
# Use: jq -c -f var-facts.jq GRAMMAR
. as $g
| def keyset(f): [f] | map({key: tojson, value: true}) | from_entries;
  keyset($g.statements[0][]) as $s0
| keyset($g.queries[0][]) as $q0
| keyset($g.statements[0][] | last) as $l0
| keyset($g.statements[1][] | last) as $l1
| keyset($g.statements[][][], $g.queries[][][]) as $used
| {statements: [$g.statements[] | length], queries: [$g.queries[] | length],
   pool: ($g.pool | length),
   shared_statements: [$g.statements[1][] | select($s0[tojson])] | length,
   shared_queries: [$g.queries[1][] | select($q0[tojson])] | length,
   shared_last: [$l1 | keys[] | select($l0[.])] | length,
   used_in_pool: [$g.pool[] | select($used[tojson])] | length}
```

`var-check.jq`:

```jq
# How many openings and questions of the variety grammar ($v) equal an
# opening or question, of either role, of the wording levels in the input
# files (the read panels' wordings). Counts only; the gate wants 0.
# Use: jq -n --slurpfile v GRAMMAR -f var-check.jq LEVELS...
$v[0] as $g
| [inputs | .levels[]] as $lv
| ([$lv[] | (.statements // [])[]?[]] | map({key: tojson, value: true}) | from_entries) as $ro
| ([$lv[] | (.queries // [])[]?[]] | map({key: tojson, value: true}) | from_entries) as $rq
| {statements: [$g.statements[][] | select($ro[tojson])] | length,
   queries: [$g.queries[][] | select($rq[tojson])] | length,
   read_statements: ($ro | length), read_queries: ($rq | length)}
| .equal = .statements + .queries
```

`var-overlap.jq`:

```jq
# For each role, the ids of the read panels' statement openings (input files)
# by where they stand among the variety grammar's ($v) openings: in an
# opening of the same role only, of the other role only, of both, of
# neither. Distinct ids, counts only.
# Use: jq -n --slurpfile v GRAMMAR -f var-overlap.jq LEVELS...
$v[0] as $g
| [inputs | .levels[]] as $lv
| def ids(r): [$g.statements[r][][]] | map({key: tostring, value: true}) | from_entries;
  [range(0; 2) as $r
   | ids($r) as $own | ids(1 - $r) as $other
   | [$lv[] | ((.statements // [])[$r] // [])[][]] | unique
   | {role: (["job", "home"][$r]), ids: length,
      own: [.[] | select(($own[tostring] // false) and ($other[tostring] | not))] | length,
      other: [.[] | select(($other[tostring] // false) and ($own[tostring] | not))] | length,
      both: [.[] | select(($own[tostring] // false) and ($other[tostring] // false))] | length,
      neither: [.[] | select(($own[tostring] | not) and ($other[tostring] | not))] | length}]
```

### Result (2026-11-27)

Plan `69c1dfb9c3b5`; sheet FIT at `2ffdf3ea37b4` (read 1, fresh
context, FIT WITH NOTES, no blocker, pre-run review passed; the notes
written in). wick 4090, `runs/c447/var1`, script `var1-run.sh`
(4f228da9ef94), `conjunction-probe-v106`, no build.

Negatives first:

- **By the sheet's bar the outcome is Cost (Not PASS): TRAIN variety
  costs replies in TRAIN's own wording.**
  - `var` answers `m2-reply512` 488 of 512, third same 492 and third
    stated 492, where `ctl` gives 512 on each. All three are under 504.
  - Every lost prompt still begins right: `first_right` is 512 on each.
  - 5 replies of `m2-reply512` and 2 of third same do not end within the
    limit.
  - On `m2-reply512` `var` writes 6,723 reply ids, against 6,664 in the
    references.
  - Blind same and blind stated stay 512.
- **Blind s does not move.** It is 199 of 512, the control's count, with
  the same 3,395 right leading ids. The replies hold 6,369 ids against
  the control's 5,969, so some replies change without becoming exact.
  Third s rises by 8 (390 against 382), under the 32 a gain needs. Without
  the cost the outcome would have been None.
- **The q panels lose.** Blind q is 48 against 76, blind qs 7 against 11,
  third q 8 against 16; third qs is 1 for both. These panels' questions
  are not in TRAIN.
- **The cost is not traced.** The reports hold counts, so which prompts
  were lost, and why, is not known.
  - Both of row 56's causes stand in the grammar: one last token is
    shared across roles, and 12 of `m2-reply512`'s 78 value ids and 11 of
    third's 80 stand in an added opening.
  - No lost prompt has been tied to either cause.
- **The run took about an hour** (23:55 to 00:57 UTC), over the sheet's
  40 minutes.
  - `var`'s GPU train took 533 s of kernel time against `ctl`'s 244 s,
    and its host train 17.7 s against 8.7 s.
  - The shared GPU caused one wait of 60 s.
- **Scope.** One draw of the variety stream; `n2rf1` only; development
  panels; no milestone number.

Instrument:
- `PINS OK inputs` (31 files) and `RECIPE OK`: the base grammar with no
  cases makes `data/m2fmt` again, byte for byte.
- `PINS OK grammar`, and the check gives `equal` 0.
- **The variety stream** (`data/m2fmt-var`): 20,000 cases, 1,685,334
  tokens (base 1,637,594), and 229,507 reply targets as before. Tokens
  `9d75fe250be3`, mask `381ff6a73bdb`.
- Both GPU trains equal the host file, give the same bytes on a second
  run, and the control written last differs.
- All 30 reads equal the host replay, with 0 prompts differing.

Readers:
- **`var` `f63e56e0836f`**: 34,500 forms, 1,903,700 held rows, 59,645
  slots anchored on the reply.
- **`ctl` `813187f374b3`**: 23,419 forms, 503,597 held rows, 13,702
  anchored. `ctl` is, byte for byte, the seed-1 `n2rf1` of
  `runs/c447/gput1` (binary v105), and it gives that reader's counts on
  all fifteen panels.

Exact of 512, read on the GPU:

| panel | `ctl` | `var` |
|---|---|---|
| m2-reply512 | 512 | 488 |
| blind same | 512 | 512 |
| blind s | 199 | 199 |
| blind swapped and untold | 0, 0 | 0, 0 |
| blind q | 76 | 48 |
| blind qs | 11 | 7 |
| blind stated swapped | 512 | 512 |
| third same | 512 | 492 |
| third s | 382 | 390 |
| third swapped and untold | 0, 0 | 0, 0 |
| third q | 16 | 8 |
| third qs | 1 | 1 |
| third stated swapped | 512 | 492 |

Overlap of the read openings' distinct ids with the variety openings
(own role only, other only, both, neither):

| | own | other | both | neither | ids |
|---|---|---|---|---|---|
| blind job | 14 | 6 | 13 | 47 | 80 |
| blind home | 18 | 7 | 17 | 34 | 76 |
| third job | 10 | 3 | 16 | 27 | 56 |
| third home | 12 | 4 | 8 | 9 | 33 |

Guesses:
- Held: 1 (`RECIPE OK`), 2 (bytes and reads equal), 3 (`ctl` repeats
  seed 1 on all fifteen), 5 (swapped and untold 0), 7 (third s at least
  382: 390), 9 (own above other for each role, on both sets) and 10 (more
  held rows: 1,903,700).
- Failed: 4 (488 on `m2-reply512`, 492 on third same and third stated),
  6 (blind s 199, not above it) and 8 (blind q 48 against 76).

Reading:
- **Variety buys rows, not replies.** Nineteen openings a role give the
  named reader almost four times the held rows and four times the slots
  anchored on the reply, and no blind s reply. Blind s's openings share
  ids with TRAIN's job and home openings; 14 and 18 of their distinct ids
  stand in the own role only. That is not enough for the reader to copy
  the asked value.
- **The loss is in TRAIN's own wording, of row 56's kind:** replies that
  begin right and end wrong, or do not end. Blind same keeps 512. Third
  same, whose values are the third hand's, loses 20, as `m2-reply512`
  loses 24.
- By the sheet's rule (Cost), the next is a trace of the lost prompts
  against row 56's two causes, before any other plan. It asks which of
  the 24 and 20 lost replies hold a value id that stands in an added
  opening, and which have a told turn ending in the shared last token. It
  is a host read with per-prompt replies, and no train.

## The cost trace: plan and expectations (2026-11-27)

After the owner's "Plan cost trace", following row 176. Written and
committed before any read on wick.

Row 176's `var` loses 24 replies on `m2-reply512`, 20 on third same and 20
on third stated, where `ctl` answers all 512 of each. This trace asks, from
the replies themselves, which of the 64 lost replies row 56's two causes
explain:
- **Cause 1, a shared last token:** a told turn whose opening ends in a
  token that also ends an opening of the other role. The reader then names
  the other told turn's value.
- **Cause 2, a value piece in an opening:** a value holding an id that
  stands in an opening. The reply then drops that piece (row 56's
  `iszure`) or begins its value again.

**No build, no GPU, no train.** It is a host read of row 176's two readers
with the existing binary, so it needs no sheet.
- `conjunction-probe-v106 reader-replies READER PANEL OUT 48
  trunk:data/seed1-trunk-key.json`. v106 is the binary that trained and
  read both readers. It writes every prompt's reply and, for each reply
  step, what named it: a form's own or shared row and its slot (`Token`,
  `Pointer` and so on), or `ladder`.
- Readers: `runs/c447/var1/var.uorrdr` (f63e56e0836f) and `ctl.uorrdr`
  (813187f374b3).
- Panels: `m2-reply512` (`data/m2fmt/panel.json`), third same and third
  stated (`runs/c447/stated1/third.swapped.stated.json`), the three that
  `var` loses on. No other panel is read.
- In row 176's run the host read of one panel took 22 to 44 ms.

Grammar facts, counted on wick from the two grammars alone (no panel read):
- **A:** 149 ids stand in a variety opening and in no base opening. 77 of
  them are base pool tokens, so values in panels built from the base pool
  can hold them. The variety pool holds none of them: it is 91 ids smaller
  than the base pool.
- 14 of the 19 job openings and 16 of the 18 home openings hold a base pool
  id. Without them, 5 and 2 would be left.
- **S:** one token, 268, ends an opening of both roles in the variety
  grammar: 2 job openings and 1 home opening. In the base grammar it ends
  one of the 2 job openings, so in `m2-reply512` a job turn with that
  opening ends in 268. It stands in neither pool.

What the trace reads on each of `var`'s lost replies (ids only):
- **Departure place `p`:** the first place where reply and reference
  differ. The value is the reference less its three reply-opening ids and
  its last two (period and end).
- **Kind**, the first that applies:
  - `opening`: p is under 3.
  - `again`: past the value's first place, the reply names the value's
    first id.
  - `skip`: the reply names the reference's next id, dropping the piece at
    p.
  - `closed`: the reply names the period or the end before the value is
    done.
  - `long`: the value is whole and the reply does not close it.
  - `other`.
  - Also whether the reply ends at all.
- **Cause 2 flags:**
  - `va`: the value holds an id of A.
  - `at_or_after_added`: the departure is at an id of A, or right after
    one.
  - `named_follows`: the named id follows the id before p in a variety
    opening, or the id before p ends a variety opening and the named id is
    the value's first.
- **Cause 1 flags:**
  - `sl`: a told turn holds 268.
  - Whether the asked turn's opening ends in 268.
  - `named_in_other`: the named id stands in the other told turn, is not in
    the value, and is not the period or the end.
- **What named the departing step** in `var`, and in `ctl` at the same
  place.
- Over all 512 rows of each panel it counts `va` and `sl`, so each cause's
  share of the losses is set against how often it stands.

The trace of one panel (`cost.jq`):

```
# claude-447: the replies var loses on one TRAIN-wording panel, against row 56's two causes. Input: var's reader-replies report; $g the base grammar, $v the variety grammar, $p the panel, $c ctl's reader-replies report on the panel. A: ids in a variety opening and in no base opening. S: the last token of both a job and a home variety opening. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
def has_id($set; $x): $x != null and ($set | bsearch($x)) >= 0;
def turns($G): . as $t | ($G.user|length) as $nu | ($G.assistant|length) as $na
  | [range(0; ($t|length) - $nu + 1) | select($t[.:(. + $nu)] == $G.user)]
  | map((. + $nu) as $s
        | ([range($s; ($t|length) - $na + 1) | select($t[.:(. + $na)] == $G.assistant)][0]) as $e
        | if $e == null then null else $t[$s:$e] end);
def step($t; $n; $q): ($t | if .[0] == "empty read" then .[1:] else . end) as $u
  | if ($u|length) != $n then "unaligned"
    else ($u[$q] | if startswith("form ") then (split(" ") | "\(.[2]) \(.[3] | sub("[({].*"; ""))") else . end) end;
$g[0] as $G | $v[0] as $V | $p[0] as $P | $c[0] as $C | . as $R
| (([$V.statements[][][]] | unique) - ([$G.statements[][][]] | unique)) as $A
| ([$V.statements[0][] | last] | unique) as $l0 | ([$V.statements[1][] | last] | unique) as $l1
| ($l0 - ($l0 - $l1)) as $S
| ([$V.statements[][] | last] | unique) as $lasts
| ([$V.statements[][] | . as $o | range(0; ($o|length) - 1) | [$o[.], $o[. + 1]]] | unique) as $F
| [range(0; $P|length) as $i
   | $P[$i].reference as $f | $R.replies[$i] as $r | $f[3:-2] as $val
   | ($P[$i].prompt | turns($G)) as $ts | ($ts[0:-1] | map(select(. != null))) as $told
   | [range(0; $told|length) | select(($told[.]|length) > ($val|length) + 1
         and $told[.][-(($val|length) + 1):] == $val + [$G.period])] as $ai
   | [$ai[] | $told[.]] as $asked
   | {i: $i, role: ([range(0; $G.replies|length) | select($G.replies[.] == $f[0:3])][0]),
      turns: ($ts|length), va: any($val[]; has_id($A; .)),
      sl: any($told[]; any(.[]; has_id($S; .))),
      asked_ends_s: (if ($asked|length) == 1 then has_id($S; $asked[0][-(($val|length) + 2)]) else null end),
      exact: ($r == $f)}
   | if .exact then . else
       (([range(0; [($r|length), ($f|length)] | min) | select($r[.] != $f[.])][0])
        // ([($r|length), ($f|length)] | min)) as $q
       | $r[$q] as $named | $f[$q] as $wanted
       | [range(0; $told|length) | select(. as $k | ($ai | index([$k])) == null) | $told[.]] as $others
       | . + {p: $q, len: ($val|length), ended: (($r|last) == $G.eos),
              kind: (if $q < 3 then "opening"
                     elif $q > 3 and $named == $val[0] then "again"
                     elif $named == $f[$q + 1] then "skip"
                     elif ($named == $G.period or $named == $G.eos) and $q < ($f|length) - 2 then "closed"
                     elif $q == ($f|length) - 2 then "long"
                     else "other" end),
              at_added: has_id($A; $wanted),
              after_added: ($q > 3 and has_id($A; $f[$q - 1])),
              named_follows: ($q > 3 and $named != null
                              and (has_id($F; [$f[$q - 1], $named])
                                   or (has_id($lasts; $f[$q - 1]) and $named == $val[0]))),
              named_in_other: ($named != null and $named != $G.period and $named != $G.eos
                               and ($val | index([$named])) == null
                               and any($others[]; index([$named]) != null)),
              by_var: step($R.trace[$i]; ($r|length); $q),
              by_ctl: step($C.trace[$i]; ($C.replies[$i]|length); $q)}
     end]
| . as $rows | map(select(.exact | not)) as $m
| {rows: ($rows|length), exact: ($rows|map(select(.exact))|length), lost: ($m|length),
   three_turns: ($rows|map(select(.turns == 3))|length),
   asked_found: ($rows|map(select(.asked_ends_s != null))|length),
   ctl_exact: ([range(0; $P|length) | select($C.replies[.] == $P[.].reference)] | length),
   added: ($A|length), shared_last: $S,
   kind: ($m|tally(.kind)), unended: ($m|map(select(.ended | not))|length),
   lost_role: ($m|tally(.role)),
   va_rows: ($rows|map(select(.va))|length), va_lost: ($m|map(select(.va))|length),
   sl_rows: ($rows|map(select(.sl))|length), sl_lost: ($m|map(select(.sl))|length),
   asked_s_rows: ($rows|map(select(.asked_ends_s == true))|length),
   asked_s_lost: ($m|map(select(.asked_ends_s == true))|length),
   va_or_sl_lost: ($m|map(select(.va or .sl))|length),
   at_or_after_added: ($m|map(select(.at_added or .after_added))|length),
   named_follows: ($m|map(select(.named_follows))|length),
   named_in_other: ($m|map(select(.named_in_other))|length),
   sl_and_other: ($m|map(select(.sl and .named_in_other))|length),
   by_var: ($m|tally(.by_var)), by_ctl: ($m|tally(.by_ctl)),
   lost_rows: $m}
```

The decision numbers, the three panels pooled (`cost-pool.jq`):

```
# claude-447: the cost trace's decision numbers, the three panels' cost.jq outputs pooled (jq -s). Cause 2: half the lost replies depart at or right after an added id, and rows whose value holds an added id are lost at least 4 times as often as the rest. Cause 1: half the lost replies hold S in a told turn and name a token of the other told turn, and rows holding S are lost at least 4 times as often as the rest. Rates are compared by cross products. Counts only.
def sum(f): map(f) | add;
{panels: length, rows: sum(.rows), lost: sum(.lost), unended: sum(.unended),
 va_rows: sum(.va_rows), va_lost: sum(.va_lost), sl_rows: sum(.sl_rows), sl_lost: sum(.sl_lost),
 asked_s_rows: sum(.asked_s_rows), asked_s_lost: sum(.asked_s_lost),
 va_or_sl_lost: sum(.va_or_sl_lost), at_or_after_added: sum(.at_or_after_added),
 named_follows: sum(.named_follows), named_in_other: sum(.named_in_other), sl_and_other: sum(.sl_and_other),
 kind: (map(.kind | to_entries[]) | group_by(.key) | map({(.[0].key): (map(.value) | add)}) | (add // {}))}
| . + {cause2: (.at_or_after_added * 2 >= .lost
                and .va_lost * (.rows - .va_rows) >= 4 * (.lost - .va_lost) * .va_rows),
       cause1: (.sl_and_other * 2 >= .lost
                and .sl_lost * (.rows - .sl_rows) >= 4 * (.lost - .sl_lost) * .sl_rows),
       spread: (.va_or_sl_lost * 2 <= .lost)}
| . + {rule: (if .cause2 and .cause1 then "both" elif .cause2 then "cause 2" elif .cause1 then "cause 1"
              elif .spread then "neither" else "partial" end)}
```

Checked before this commit:
- **`cost.jq` on seven hand-built rows** (`fx-*.json`): one exact, and one
  each of the following. Every count and flag equals the one worked by
  hand.
  - `again`, unended, right after an id of A that ends a variety opening.
  - `skip`, at an id of A.
  - `closed`.
  - `long`.
  - Two `other`: one names the id that follows in a variety opening, and
    one names a token of the other told turn under 268.
  - The departing step is offset by an `empty read` in one row and
    unaligned in another.
- **A first-draft fault, fixed.** The first draft chose the other told turn
  with `!=` between turns. The laptop's jq gives two slices of one prompt
  as equal, so the other told turn came out empty and `named_in_other` was
  0. The asked turn is now chosen by its index.
- **`cost-pool.jq` at its edges:**
  - Cause 2 holds at exactly half the lost replies and at exactly four
    times the rate. It fails one below either.
  - Cause 1 is the same.
  - `neither` fires at exactly half, and `partial` just above it.

The run (`cost1-run.sh`, bfe7d342c424, staged in `runs/c447/cost1` with
`pins.sha256` 8bd4d9cef4ba):
1. Stops if it has run. Checks every pinned input: the binary, the key,
   both grammars, the three panels, both readers, row 176's six GPU
   reports, the programs, the fixtures and itself.
2. Runs both programs on the fixtures with wick's jq. Stops unless the
   outputs equal the laptop's byte for byte.
3. Reads each panel with `var` and `ctl` on the host, one at a time, with
   time and peak memory.
4. Stops unless every host read matches its GPU read: the replies prompt by
   prompt, the counts field by field, the same reader file and panel, and
   one step list a reply.
5. Traces each panel, then pools the three into `decision.json`.

Guesses, before the read:
1. The instrument holds. The fixtures are equal and all six host reads
   equal their GPU reads. `ctl` is exact on 512 of each panel. Three turns
   and one asked turn are found on all 512 rows of `m2-reply512` and third
   same (8/10).
2. No lost reply departs in its opening: p is at least 3 on all 64 (8/10).
3. `skip`, `again` and `closed` together hold at least half of the 64
   (6/10).
4. At least three quarters of the lost replies hold an id of A in the value
   (7/10).
5. Cause 2's rule holds on the pooled numbers (5/10).
6. Cause 1's rule fails: fewer than half the lost replies hold 268 in a told
   turn and name a token of the other told turn (7/10).
7. On at least half the lost replies, `var`'s departing step is named by a
   `Token` slot and `ctl`'s step at the same place by a `Pointer` slot
   (4/10).
8. Neither role holds more than 18 of `m2-reply512`'s 24 lost (5/10).
9. Each host read takes under 10 s and under 4 GB peak (8/10).

Decision rules, from `decision.json` (the three panels pooled):
1. **Instrument.** If a pin, the fixtures or a host-against-GPU check
   fails, nothing is traced or quoted. Next is the instrument.
2. **Cause 2:** at least half the lost replies depart at or right after an
   id of A, and rows whose value holds one are lost at least four times as
   often as the rest.
   - Next: plan a variety TRAIN whose pool keeps the 91 ids the variety
     grammar took out, so every id of A that is a base pool token also
     stands in TRAIN values. One change against `var`. Dropping the
     openings that hold a pool id instead would leave 5 and 2, so it is not
     the next plan. It is a GPU train and needs a sheet with a FIT.
3. **Cause 1:** at least half the lost replies hold 268 in a told turn and
   name a token of the other told turn, and rows holding 268 are lost at
   least four times as often as the rest.
   - Next: plan a variety TRAIN without the home opening that ends in 268,
     so no last token ends both roles' openings. One change, with a sheet.
4. **Both:** one sheet with the two changes as two arms, each alone against
   `var`.
5. **Neither:** at most half the lost replies hold an id of A in the value
   or 268 in a told turn. Row 56's causes, as written, do not explain the
   cost.
   - Next: a host slot trace of `var`'s lost replies at the departure
     place.
6. **Partial (otherwise).** The flags that hold are named. Next as rule 5,
   with those rows first.
- Whatever the rule, the cost is one draw of one reader, `n2rf1`. A rule
  here closes a configuration, never a mechanism.

### Result (2026-11-27)

Plan `a6ca05e08a38`. wick host, `runs/c447/cost1`, script `cost1-run.sh`
(bfe7d342c424), `conjunction-probe-v106`, no build, no GPU, no train.

Negatives first:

- **The rule is partial: neither of row 56's causes, as written, explains
  the cost.**
  - Cause 2 fails on where the reply departs. 10 of the 64 lost replies
    depart at an id of A or right after one, and the rule needs 32. Its
    rate half holds: rows whose value holds an id of A are lost 56 of 880
    times, the rest 8 of 656, about five times as often.
  - Cause 1 fails outright. 96 rows hold 268 in a told turn, and none is
    lost.
  - Spread is false: 56 of the 64 hold an id of A in the value, so rule 5
    (neither) does not fire.
- **No lost reply is a skip, an again or a long.** 60 are `other` and 4
  `closed`, so guess 3 fails.
- **Guess 7 fails, reversed.** `var`'s departing step is named by a
  `Pointer` slot on 62 of the 64 and by the ladder on 2. `ctl`'s step at
  the same place is a `Next` slot on all 64. No `Token` slot names a
  departing step.
- 9 lost replies do not end: 5 on `m2-reply512` and 2 on each third panel,
  all of them job replies.
- **Scope.** One draw of one reader, `n2rf1`, on three development panels.
  No milestone number is changed.

Instrument:
- `PINS OK` and `FIXTURES OK`: wick's jq gives the laptop's fixture
  outputs byte for byte.
- All six host reads equal row 176's GPU reads: the replies prompt by
  prompt, the counts field by field, the same reader and panel hashes, and
  one step list a reply.
- `ctl` is exact on 512 of each panel. Three turns and one asked turn are
  found on all 512 rows of each.
- Each host read took 0.20 to 0.24 s at 183 to 193 MB peak.
- Outputs: `decision.json` 79f9dae9cab9, `cost.m2-reply512.json`
  dfc829248d39, `cost.third-same.json` 660645955bb4,
  `cost.third-stated.json` 74136e46f495, `outputs.sha256` 91d5edcfb5df.

The pre-registered numbers:

| | m2-reply512 | third same | third stated | pooled |
|---|---|---|---|---|
| lost of 512 | 24 | 20 | 20 | 64 |
| job, home lost | 6, 18 | 2, 18 | 2, 18 | 10, 54 |
| departure p | 3 (18), 4 (3), 6, 11, 15 | 3 (18), 11 (2) | 3 (18), 11 (2) | at least 3 on all |
| kind | other 24 | other 18, closed 2 | other 18, closed 2 | other 60, closed 4 |
| unended | 5 | 2 | 2 | 9 |
| rows with an id of A in the value; lost | 384; 20 | 248; 18 | 248; 18 | 880; 56 |
| at or right after an id of A | 6 | 2 | 2 | 10 |
| named id follows in a variety opening | 0 | 0 | 0 | 0 |
| rows holding 268; lost | 32; 0 | 32; 0 | 32; 0 | 96; 0 |
| asked opening ends in 268; lost | 16; 0 | 16; 0 | 16; 0 | 48; 0 |
| named id in the other told turn | 12 | 6 | 6 | 24 |
| of those, holding 268 | 0 | 0 | 0 | 0 |
| `var`'s departing step | own Pointer 18, shared Pointer 4, ladder 2 | own Pointer 18, shared Pointer 2 | own Pointer 18, shared Pointer 2 | Pointer 62, ladder 2 |
| `ctl`'s step there | own Next 18, shared Next 6 | own Next 18, shared Next 2 | own Next 18, shared Next 2 | Next 64 |

Every home loss departs at p = 3, the value's first place: the reply names
a wrong first id.

Guesses:
- Held: 1 (the instrument), 2 (p at least 3 on all 64), 4 (56 of 64 hold
  an id of A, more than three quarters), 6 (cause 1 fails), 8 (home holds
  18 of `m2-reply512`'s 24, not more) and 9 (under 0.25 s and 200 MB).
- Failed: 3 (no skip or again; closed 4), 5 (cause 2 fails on place) and 7
  (reversed: `var` Pointer, `ctl` Next).

By rule 6 (partial), the flag that holds is `va`'s rate. The next is a
host slot trace of `var`'s lost replies at the departure place, with the
56 rows that hold an id of A first.

**Read after the rule, not pre-registered.** `later.jq` (5132a652721a) ran
in `runs/c447/costlater1` on the same files. Outputs: `later.m2-reply512.json`
1d1ffd1b2537, and `later.third-same.json` and `later.third-stated.json`,
both f1cf48f8b2c7.
- **Home.** On all 256 home rows of each panel, `var` names the value's
  first id by a `Pointer` slot and `ctl` by a `Next` slot. The rows split
  by whether the asked opening's last token stands again later in the
  prompt, in the value or in the other told turn when the asked turn is
  the first:
  - Where it stands again later (18 rows a panel), all 18 are lost.
  - Where it does not (238 rows a panel), none is lost.
  - So on these panels the home loss is exactly the rows where a read of
    the opening's last token, taken at its latest stand, lands past the
    asked opening. 315 is not an id of A, so `va` marks these rows without
    naming their step.
- **Job.** Each of `m2-reply512`'s 6 lost job replies copies on from the
  later told turn: the id before p stands there, followed by the named id.
  Each of the 2 on third same and the 2 on third stated holds the id
  before p twice in the value, and the reply closes early (the `closed`
  4).
- So all 64 losses read an id that stands again later in the prompt. Taken
  against row 56, this is a third cause, not one of the two.
- A likely reason, not tested: both base home openings end in 315, the
  home reply's last token, but only 10 of the 18 variety home openings do.
  In `var`'s TRAIN the value does not always follow 315, and the form that
  names the value's first id learned a `Pointer` slot where `ctl` learned
  `Next`.

Next:
- By rule 6: the host slot trace of `var`'s lost replies at the departure
  place, with the rows that hold an id of A first. After the post-hoc
  read, it should read the `Pointer` slots' fields and the forms that hold
  them, and the same forms in `ctl`.
- A candidate for a later sheet only, never this trace's result: a variety
  TRAIN whose home openings all end in 315. It would need its own plan and
  FIT.

## The slot trace: plan and expectations (2026-11-27)

After the owner's "Plan slot trace", following row 177. Written and
committed before any trace on wick.

Row 177 read the cost of TRAIN variety after its rule. On every home row
`var` names the value's first id (place 3) with a `Pointer` slot and
`ctl` with a `Next` slot. `var` loses exactly the home rows where the asked
opening's last token, 315, stands again later in the prompt. 315 is also
the home reply's last id. That reading came from the slot kinds alone.
This trace reads the slots themselves, to test it and to find where the
two readers part.

What the code says (v106's source, `95d20f1fed87`, `conjunction.rs`):
- **A `Pointer { back, ahead, wide, before }`** anchors on a token. That
  is the token `back` places before the reply, or, from `back` 128 up, the
  reply's own id `back` − 128 places before its end. It reads the token
  `ahead` places after the latest earlier stand of the anchor token, with
  stands compared as the reader's stand codes them. Under that rule the
  token before the read must also be `before`.
- **`Next`** reads the token after the place the last pointer, copy or
  `Next` read. After an id a token slot named, it names nothing, since
  that id was read from no place.
- So if `var` names 315 at place 2 with a token slot, `Next` cannot read
  at place 3. Only a pointer or a token slot can then name the value's
  first id. `ctl` names it with `Next`, so `ctl` read 315 at place 2 from
  a place.
- Both base home openings end in 315, but only 10 of the 18 variety home
  openings do. In `var`'s TRAIN a read of 315 from the asked opening is
  wrong for 8 openings in 18, while a token slot naming 315 is never
  wrong. That is the reason row 177 guessed.

**No build, no GPU, no train.** The trace runs the existing binary on the
host, so it needs no sheet.
- The command is `conjunction-probe-v106 slot-trace READER
  data/seed1-trunk-key.json PANEL OUT 48 3`. v106's `slot-trace` command
  is the current source's. For each prompt it reads the reply as the
  reader does: again from the rows for an empty read, where the first
  pass met one.
- At the first place the reply leaves its reference, it records:
  - the row and the slot that named the id;
  - whether each reply id before it was read from a place (`copied`);
  - every pointer slot of the rows the place reads, what each names
    there, and its anchor: the token, its earlier stands, and which stand
    it reads, counted from the latest;
  - whether `Next`, `Copy` or a pointer TRAIN could write names the wanted
    id;
  - the best slot naming the wanted id in the answering row and in
    another row.
- At place 3, where the reply is right (the control place), it records
  the slot that named the id, `copied` before it, and the pointer slots
  with their anchors.
- v106 does not list the answering row's other slots; that came later
  (`460f70e5c`).
- Readers: `runs/c447/var1/var.uorrdr` (f63e56e0836f) and `ctl.uorrdr`
  (813187f374b3). Panels: `m2-reply512`, third same and third stated, as
  in row 177. No other panel is read.
- Every row is traced, so row 177's rows with an id of A are read with the
  rest.

What `slot.jq` reads on each row (ids and counts only):
- The role, and whether `var` loses the row (row 177's lost rows).
- **At place 3**, whether the reply departs there (`departs`), is right
  there (`right`) or left earlier (`none`). Then:
  - `p2`: whether the id at place 2 was read from a place (1) or named
    (0);
  - the slot that named place 3;
  - where that slot is a pointer, the answering row's lowest-ranked
    pointer naming the id: `back`, `ahead`, `wide`, its counts, its anchor
    token, the anchor's earlier stands, and which stand it read (`latest`,
    0 the latest);
  - `anchor_last`: whether the anchor token is the reply opening's last id
    (the reference's place 2, 315 for home).
- **Where the reply departs at place 3**: whether `Next` names the wanted
  id, whether some pointer TRAIN could write names it, whether the id
  stands in the prompt, and the kind of the best slot naming it in the
  answering row and in another row.
- **Where it departs later**: the place, the row and slot that named, and
  the naming pointer's `back`, stands and `latest`.
- **Groups**: home lost, home right, job lost and job right. `ctl` is
  grouped by `var`'s lost rows.

The tally of one trace (`slot.jq`):

```
# claude-447: one reader's slot-trace report (v106, control place 3) on one panel, tallied at place 3 (the value's first id) and at any later departure. Input: the report; $g the base grammar, $p the panel, $c cost.jq's output for the panel (var's lost rows); $r the reader (var or ctl), $t the panel's tag. Ids and counts only.
def tally(f): map(f) | group_by(.) | map({(.[0]|tostring): length}) | (add // {});
def count(f): map(select(f)) | length;
def best($list; $names): [$list[] | select(.answering_row and .names == $names)] | sort_by(.rank) | .[0];
def ptr($x): if $x == null then null else
  {back: $x.back, ahead: $x.ahead, wide: $x.wide, rank: $x.rank, right: $x.right, wrong: $x.wrong,
   token: $x.anchor.token, stands: $x.anchor.stands, latest: $x.anchor.read_from_latest} end;
. as $R | $g[0] as $G | $p[0] as $P | $c[0] as $C | $R.trace as $T
| ([$C.lost_rows[] | {key: (.i | tostring), value: .}] | from_entries) as $L
| [range(0; $P|length) as $i | $T[$i] as $s | $P[$i].reference as $f | $L[$i | tostring] as $l
   | ($s.outcome == "departs" and $s.place == 3) as $d3
   | ($s.control_by_slot != "") as $c3
   | {i: $i, role: ([range(0; $G.replies|length) | select($G.replies[.] == $f[0:3])][0]),
      lost: ($l != null), last: $f[2], outcome: $s.outcome, place: $s.place,
      at: (if $d3 then "departs" elif $c3 then "right" else "none" end),
      p2: (if $d3 then $s.copied[2] elif $c3 then $s.control_copied[2] else null end),
      slot: (if $d3 then $s.by_slot elif $c3 then $s.control_by_slot else null end),
      ptr: (if $d3 then ptr(best($s.pointers_held; "the id the reply named"))
            elif $c3 then ptr(best($s.control_pointers_held; "the wanted id"))
            else null end),
      next: ($d3 and $s.next_names_it), apn: ($d3 and $s.a_pointer_names_it),
      inp: ($d3 and $s.it_stands_in_the_prompt),
      in_row: (if $d3 then ($s.in_the_answering_row.kind // "none") else null end),
      in_other: (if $d3 then ($s.in_another_row.kind // "none") else null end),
      dep: (if $s.outcome == "departs" and ($d3 | not)
            then {place: $s.place, slot: $s.by_slot, row: $s.by_row,
                  ptr: ptr(best($s.pointers_held; "the id the reply named"))}
            else null end),
      step: (if $s.outcome != "departs" then null elif $s.by_slot == "ladder" then "ladder"
             else "\($s.by_row) \($s.by_slot)" end),
      cost_step: ($l.by_var // null | if . == null then null else ascii_downcase end)}]
| . as $rows
| def group(f): [$rows[] | select(f)]
    | {rows: length, at: tally(.at), p2: tally(.p2), slot: tally(.slot),
       back: tally(.ptr.back), ahead: tally(.ptr.ahead), wide: tally(.ptr.wide),
       anchor: tally(.ptr.token), anchor_last: count(.ptr != null and .ptr.token == .last),
       stands: tally(.ptr.stands), stands2: count(.ptr != null and .ptr.stands >= 2),
       latest: tally(.ptr.latest), next: count(.next), apn: count(.apn), inp: count(.inp),
       in_row: tally(.in_row), in_other: tally(.in_other),
       dep_place: tally(.dep.place), dep_slot: tally(.dep.slot), dep_row: tally(.dep.row),
       dep_back: tally(.dep.ptr.back), dep_stands: tally(.dep.ptr.stands),
       dep_latest: tally(.dep.ptr.latest)};
  {reader: $r, panel: $t, prompts: ($T | length), exact_reader: $R.replies_exact_by_the_reader,
   exact_trace: ($rows | count(.outcome == "exact")),
   exact_expected: (if $r == "var" then $C.exact else $C.ctl_exact end),
   stops_short: ($rows | count(.outcome == "stops short")),
   no_form: ($rows | count(.outcome == "no form")),
   departs: [$rows[] | select(.outcome == "departs") | [.i, .place]],
   lost: [$C.lost_rows[] | [.i, .p]],
   same_steps: ($rows | count(.step != null and .step == .cost_step))}
  | . + {ok: (.prompts == ($P | length) and .exact_reader == .exact_trace
              and .exact_trace == .exact_expected and .stops_short == 0 and .no_form == 0
              and (if $r == "var" then .departs == .lost and .same_steps == (.departs | length)
                   else .departs == [] end))}
  | . + {groups: {home_lost: group(.role == 1 and .lost), home_right: group(.role == 1 and (.lost | not)),
                  job_lost: group(.role == 0 and .lost), job_right: group(.role == 0 and (.lost | not))}}
```

The decision (`slot-pool.jq`):

```
# claude-447: the slot trace's decision, the six slot.jq summaries pooled (an array: jq -s). Home rows only decide. Set up at place 2: var names the reply opening's last id by a token on 9 in 10 of its home rows, ctl reads it from a place on 9 in 10, and the pointer that names var's wrong id anchors on that id on 9 in 10 of the lost. Ranked: var reads it from a place on 9 in 10 and Next names the wanted id on 9 in 10 of the lost. Shares are compared by cross products. Counts only.
def tot(f): map(f) | add // 0;
def n($t; $k): ($t[$k] // 0);
map(select(.reader == "var")) as $V | map(select(.reader == "ctl")) as $W
| {summaries: length, ok: all(.[]; .ok),
   var_home: ($V | tot(.groups.home_lost.rows + .groups.home_right.rows)),
   var_home_p2_named: ($V | tot(n(.groups.home_lost.p2; "0") + n(.groups.home_right.p2; "0"))),
   var_home_p2_read: ($V | tot(n(.groups.home_lost.p2; "1") + n(.groups.home_right.p2; "1"))),
   ctl_home: ($W | tot(.groups.home_lost.rows + .groups.home_right.rows)),
   ctl_home_p2_read: ($W | tot(n(.groups.home_lost.p2; "1") + n(.groups.home_right.p2; "1"))),
   lost_home: ($V | tot(.groups.home_lost.rows)),
   lost_home_departs3: ($V | tot(n(.groups.home_lost.at; "departs"))),
   lost_home_pointer: ($V | tot(n(.groups.home_lost.slot; "pointer"))),
   lost_home_anchor_last: ($V | tot(.groups.home_lost.anchor_last)),
   lost_home_latest0: ($V | tot(n(.groups.home_lost.latest; "0"))),
   lost_home_stands2: ($V | tot(.groups.home_lost.stands2)),
   lost_home_next: ($V | tot(.groups.home_lost.next)),
   lost_home_apn: ($V | tot(.groups.home_lost.apn)),
   lost_home_in_row_none: ($V | tot(n(.groups.home_lost.in_row; "none"))),
   right_home_anchor_last: ($V | tot(.groups.home_right.anchor_last)),
   right_home_stands1: ($V | tot(n(.groups.home_right.stands; "1")))}
| . + {last: (.lost_home_anchor_last * 10 >= 9 * .lost_home),
       var_named: (.var_home_p2_named * 10 >= 9 * .var_home),
       var_read: (.var_home_p2_read * 10 >= 9 * .var_home),
       ctl_read: (.ctl_home_p2_read * 10 >= 9 * .ctl_home),
       next_there: (.lost_home_next * 10 >= 9 * .lost_home)}
| . + {rule: (if (.ok | not) then "instrument"
              elif (.last | not) then "not the last token"
              elif .var_named and .ctl_read then "set up at place 2"
              elif .var_read and .next_there then "ranked"
              else "partial" end)}
```

Checks done before this commit:
- Both programs ran with the laptop's jq on five hand-built rows, read by
  `var` and by `ctl`. They gave what I worked out by hand:
  - A departure at place 3 whose answering row holds two pointers naming
    the reply's id. The one ranked 1 is taken over the one ranked 2. A
    pointer ranked 0 that names another id, and a pointer of another row,
    are passed over.
  - A row right at place 3 by a pointer.
  - A job row right at place 3 by `Next` that departs at place 5.
  - A row right at place 3 by `Copy`.
  - A departure at place 1 (`none`).
  - `ctl`'s rows are all exact.
- The decision program gives "not the last token" on those six summaries
  (3 of 6). On four built sets it gives "set up at place 2", "ranked",
  "partial" and "instrument"; the first three sit at exactly nine in ten.

The run (`slot2-run.sh`, fc28e0472842, staged in `runs/c447/slot2` with
`pins.sha256` fa0132136913, 34 files):
1. Stops if it has run. Checks every pinned input: the binary
   (5676c369c6e2), the key, the base grammar, the three panels, both
   readers, row 177's three cost outputs, the programs, the hand-built rows
   with their expected outputs, and itself.
2. Runs both programs on the hand-built rows with wick's jq. Stops unless
   every output equals the laptop's byte for byte.
3. Traces each panel with `var` and `ctl`, one at a time, with time and
   peak memory.
4. Tallies each trace. Stops unless each passes these checks:
   - the trace's exact count equals the reader's own
     (`replies_exact_by_the_reader`) and row 176's (`var` 488, 492, 492;
     `ctl` 512);
   - no prompt has no form or stops short;
   - for `var`, the departing rows, their places and the slots that named
     them equal the cost trace's 64;
   - `ctl` departs on none.
5. Pools the six into `decision.json`.

Guesses, before the trace:
1. The instrument holds (8/10).
2. On `var`'s 54 lost home rows, the pointer that names the wrong id
   anchors on 315 on at least nine in ten (7/10).
3. On those it reads the latest stand (0), and 315 stands at least twice
   before the anchor. On `var`'s right home rows, the pointer naming the
   right id anchors on 315 with one stand. Each holds on at least nine in
   ten (6/10).
4. `var` names 315 at place 2 with a token slot (p2 0) on at least nine in
   ten of its 768 home rows (6/10).
5. `ctl` reads it from a place (p2 1) on at least nine in ten of its home
   rows (9/10).
6. On the 54, `Next` does not name the wanted id, and the answering row
   holds no slot naming it, each on at least nine in ten (6/10).
7. Some pointer TRAIN could write names the wanted id on all 54 (7/10).
8. On job rows at place 3, `var` names the value's first id with a pointer
   and `ctl` with `Next`, each on at least nine in ten (4/10).
9. Each of `var`'s 10 job departures is named by a pointer whose anchor
   stands at least twice before it (6/10).
10. Each trace takes under 30 s and 4 GB peak (9/10).

Decision rules, from `decision.json` (home rows of the three panels,
pooled), in this order:
1. **Instrument.** If a pin, the hand-built rows or a step 4 check fails,
   nothing is quoted. Next is the instrument.
2. **Not the last token:** on fewer than nine in ten of the 54, the
   pointer that names `var`'s wrong id anchors on 315. Row 177's post-hoc
   account is then wrong about the read.
   - Next: a host count of what those pointers anchor on, and that token's
     stands, from this trace's outputs.
3. **Set up at place 2:** guess 2 holds; `var` names 315 with a token slot
   on at least nine in ten of its home rows; and `ctl` reads it from a
   place on at least nine in ten of its.
   - Then the departure is fixed one place early. `var`'s token slot for
     315 leaves `Next` nothing to read, so the value's first id falls to a
     latest-stand pointer.
   - Next: a sheet for a variety TRAIN whose home openings all end in 315.
     The 8 that do not are left out and 10 are kept. That is one change
     against `var`, a GPU train with a FIT; its bar is written there.
4. **Ranked:** `var` reads 315 from a place on at least nine in ten of its
   home rows, and `Next` names the wanted id on at least nine in ten of the
   54. The row had the right read and ranked the pointer above it.
   - Next: the answering rows' slots with TRAIN's counts, from the current
     source's `slot-trace`, which lists them. That is a build, so the
     owner's word comes first.
5. **Partial (otherwise).** The parts that hold are named. Next as rule 4,
   on the rows that fit neither.
- Whatever the rule, this is one draw of one reader, `n2rf1`. A rule here
  closes a configuration, never a mechanism.

### Result (2026-11-27)

Plan `3cf9c2894f40`. wick host, `runs/c447/slot2`, script `slot2-run.sh`
(fc28e0472842), `conjunction-probe-v106 slot-trace`, no build, no GPU, no
train.

Negatives first:

- **The rule is partial.** The departure is not set up at place 2.
  - `var` names 315 at place 2 with a token slot on 648 of its 768 home
    rows (84 in 100), under the nine in ten the rule needs. It reads it
    from a place on 120.
  - The token at place 2 does not separate lost rows from right ones: 39 of
    the 54 lost rows and 609 of the 714 right rows.
  - Ranked does not fire either. `Next` names the wanted id on 15 of the
    54, the 15 where `var` read 315 from a place.
- **Guess 6 fails.** The answering row holds a live slot naming the wanted
  id on 39 of the 54, a `Copy` slot each time. It holds none on 15.
- **Guess 8 fails.** On job rows at place 3, `var` uses a pointer on 654 of
  768 (85 in 100) and `Copy` on 114. `ctl` uses `Copy` on 716, a pointer on
  48 and `Next` on 4, not `Next`.
- **Guess 9 fails.** 8 of `var`'s 10 job departures are named by a
  pointer whose anchor stands twice before it; the other 2 are ladder
  steps.
- **Scope.** One draw of one reader, `n2rf1`, on three development panels.
  No milestone number is changed.

What holds:
- **The pointer that names `var`'s wrong id anchors on 315 on all 54 lost
  home rows.** It is the same pointer each time: anchored on the reply's
  own place 2 (`back` 128), reading one place ahead, not wide.
  - It reads the latest earlier stand of 315, and 315 stands twice before
    it on all 54.
  - On `var`'s 714 right home rows the same pointer names the right id. 315
    stands once there on 696 and twice on 18.
- `ctl` reads 315 from a place on all 768 of its home rows, and names the
  value's first id with `Next` on all 768.
- Some pointer TRAIN could write names the wanted id on all 54.

Instrument:
- `PINS OK` and `FIXTURES OK`: wick's jq gives the laptop's outputs on the
  hand-built rows byte for byte.
- Each trace's exact count equals the reader's own and row 176's: `var`
  488, 492 and 492; `ctl` 512 on each.
- No prompt has no form or stops short.
- `var`'s departing rows, their places and the slots that named them equal
  the cost trace's 64. `ctl` departs on none.
- Each trace took 0.26 to 0.44 s, at 237,636 to 261,780 kB peak.
- Outputs: `decision.json` f722a3cbd4bd, `outputs.sha256` ac25067bf17c.

The pre-registered numbers (home rows unless named):

| | m2-reply512 | third same | third stated | pooled |
|---|---|---|---|---|
| `var` lost home, departing at place 3 | 18 | 18 | 18 | 54 |
| wrong id's pointer: anchor 315, latest stand, 2 stands | 18 | 18 | 18 | 54 |
| right rows: same pointer names place 3 (one stand, two) | 238 (232, 6) | 238 (232, 6) | 238 (232, 6) | 714 (696, 18) |
| `var` place 2 named by a token, read from a place | 216, 40 | 216, 40 | 216, 40 | 648, 120 |
| the same on the lost rows | 9, 9 | 15, 3 | 15, 3 | 39, 15 |
| `ctl` place 2 read from a place; place 3 by `Next` | 256; 256 | 256; 256 | 256; 256 | 768; 768 |
| lost: `Next` would name the wanted id | 9 | 3 | 3 | 15 |
| lost: answering row holds a slot naming it | `Copy` 9 | `Copy` 15 | `Copy` 15 | 39 |
| lost: a pointer TRAIN could write names it | 18 | 18 | 18 | 54 |
| job place 3, `var`: pointer, `Copy` | 218, 38 | 218, 38 | 218, 38 | 654, 114 |
| job place 3, `ctl`: `Copy`, pointer, `Next` | 240, 16, 0 | 238, 16, 2 | 238, 16, 2 | 716, 48, 4 |
| `var`'s job departures | pointer 4, ladder 2 | pointer 2 | pointer 2 | pointer 8, ladder 2 |

Guesses:
- Held: 1 (the instrument), 2 (anchor 315 on 54 of 54), 3 (latest stand
  with two stands on 54 of 54; one stand on 696 of 714 right rows), 5
  (`ctl` 768 of 768), 7 (54 of 54) and 10 (0.44 s and 261,780 kB at
  most).
- Failed: 4 (648 of 768), 6 (`Next` names it on 15; a `Copy` slot does on
  39), 8 (`var` pointer 654 of 768; `ctl` `Copy`) and 9 (8 of 10).

By rule 5 (partial), the part that holds is the read: all 54 lost home
rows read 315 at its latest stand. Neither account of why `var`'s row picks
that read holds as written.

**Read after the rule, not pre-registered.** `later.jq` (ab2a33d381bc) ran
in `runs/c447/slotlater1` on the same trace files, after their hashes were
checked. Outputs: `outputs.sha256` b912bb8eeeb8.
- **`var`'s 54 lost home rows**, by place 2:
  - 15 read 315 from a place. `Next` would name the value's first id, and
    the row holds `Copy` at rank 1 naming it.
  - 24 named 315 with a token. `Next` names nothing, and the row holds
    `Copy` at rank 1 naming it.
  - 15 named 315 with a token, and no live slot in the row names the
    wanted id. `Copy` would name it on all 15.
- On all 54 the narrow pointer is first in the answering row (rank 0). It
  records 206 to 276 right reads and 0 wrong. `Copy`, where held, records
  58 to 83 right and 0 wrong.
- **`ctl`** on the same 54 prompts answers with `Next`. Its answering row
  holds two pointers of the same `back` and `ahead`:
  - the wide one, at rank 2, naming the wanted id;
  - the narrow one, at rank 3, naming another id.
  - On every row the two record the same right count, 217 to 1,760, and 0
    wrong.
- The trace cannot say whether a wide pointer would name the wanted id for
  `var`. Its list of pointers TRAIN could write stops at the first 3
  (`POINTERS_ADDED`), question anchors first, and reaches no reply anchor
  on these rows. That field is not used.
- So in both readers' rows the narrow pointer has never been wrong in
  TRAIN. `ctl` answers with `Next`, ranked above it. `var` ranks it first,
  even on the 15 rows where `Next` would have read the value. Where 315
  stands again later in the prompt, the narrow pointer reads past the asked
  opening.

Next:
- By rule 5, as rule 4: the current source's `slot-trace`, which lists the
  answering row's slots with TRAIN's counts (`460f70e5c`). It would show
  whether `var`'s row holds `Next` at all, and with what counts. That is a
  build, so the owner's word comes first.
- This trace does not support row 177's later-sheet candidate as written.
  15 of the 54 read 315 from a place and still lost to a pointer with no
  wrong read. A candidate for a later sheet only, never this trace's
  result: a variety TRAIN where 315 also stands between the asked opening
  and the reply, so the narrow pointer can meet a wrong read. It would need
  its own plan and FIT.

## The answering rows' slots: plan and expectations (2026-11-27)

After the owner's "Yes, build it", the answer to "Build the current
source's slot-trace to list var's answering-row slots?". Following row
178. Written and committed before any trace on wick.

A correction first:
- **No build is needed, and row 178 was wrong to say one was.** Its rule 4
  and its Next said the slot listing "is a build, so the owner's word comes
  first". `conjunction-probe-v117` on wick (824358bc602b) already lists the
  slots.
  - It was built from `4ad4943f5c68`, the last commit that touches
    `conjunction.rs` or `conjunction-probe.rs`. It is this document's v117,
    first used in `runs/c447/nt1`.
  - The lists came in `460f70e5c`, before it.
  - The discrete crate's later commits (`8ade2e19a`, #4312, and the merge
    `4c9c53397`) touch only `corpus.rs`, `driver_source_pin.rs`,
    `rowsk_device.rs`, `rowsk_source.rs` and `training.rs`. None of them is
    on the trace's path.
  - So the owner's word is used for the run, and nothing is built.
- **Staging.** The macOS tar pipe left 29 `._` metadata files in
  `runs/c447/slot3`. They were mine and unpinned, and were removed before
  this commit. The pins were checked again after.

The question. After its rule, row 178 found the narrow reply-anchored
pointer first in `var`'s answering row on all 54 lost home rows, with no
wrong read. `Copy` names the wanted id at rank 1 on 39 of them. v106 lists
only the pointers and the best slot naming the wanted id. It could not say
whether `var`'s row holds `Next`, or with what counts. `ctl` answers the
same prompts with `Next`.

What the code says (`conjunction.rs` at `4ad4943f5c68`):
- `row_slots` (2398–2460) lists the slots of the row that answered. It
  lists every slot with at least one right read in TRAIN, in the order
  `ranked` gives (1160–1180).
- With `precise` on, as in `n2rf1`, a slot ranks above another when its
  right/(right+wrong+1) is larger. Ties go first to a slot that is not a
  token, then to more rights. With no wrongs, more rights rank first.
- Each listed slot carries:
  - its kind (`token`, `pointer`, `next`, `copy`);
  - its rank over all listed slots, 0 first;
  - its right and wrong counts;
  - whether it is read (right at least `ROW_RIGHT`, 2);
  - what it names here ("nothing", "the wanted id", "the id the reply
    named", "another id");
  - a pointer's `[back, ahead, wide, before]`, or a token slot's id.
- A row holds at most 8 slots (`MAX_SLOTS`).
- Where the reply departs, the list is `answering_row_slots`. At the
  control place, where the reply is right, it is `control_row_slots`, and
  the right id shows as "the wanted id". Each reads the same row as
  `pointers_held` or `control_pointers_held` (2572–2588, 2672–2687).
- Those older fields, and `in_the_answering_row`, rank read slots only.
  `rows.jq` adds `rank_read`, a read slot's place among read slots, to
  compare them.

**No build, no GPU, no train.** The trace runs the existing binary on the
host, so it needs no sheet.
- The command is `conjunction-probe-v117 slot-trace READER
  data/seed1-trunk-key.json PANEL OUT 48 3`, row 178's with v117.
- Readers and panels are row 178's: `var` (f63e56e0836f) and `ctl`
  (813187f374b3), on `m2-reply512`, third same and third stated. No other
  panel is read.

The instrument (`same.jq`): each v117 trace must equal row 178's v106
trace, prompt by prompt, on every field but the two lists. It must also
equal it on the reader's exact count. The new lists then stand on the
trace row 178 checked.

What `rows.jq` reads on each row, at place 3 (ids and counts only):
- **The list** read: the answering row's where the reply departs at place
  3, the control list where it is right there, and none otherwise. `p2` is
  read as in row 178.
- **The row's shape:** the number of slots and of read slots, and the first
  read slot's kind, what it names and, for a pointer, its `back`, `ahead`
  and `wide`.
- **Four slots:** the narrow pointer (`back` 128, `ahead` 1, not wide), the
  wide one of the same `back` and `ahead`, `Next` and `Copy`. For each it
  reads the rank, `rank_read`, the counts, whether it is read and what it
  names. It also counts the narrow pointers the list holds.
- **Other slots:** token slots naming the wanted id, and whether any read
  slot with no wrong names it.
- **`class`:**
  - "missing" where no `Next` is read;
  - "no narrow" where `Next` is read and the list holds no narrow pointer;
  - "outcounted" where `Next` is read with fewer rights than the narrow
    pointer;
  - "order" where it has at least as many.
  - A read `Next` counts whatever it names; the summaries carry what it
    names.
- **`next_over_narrow`:** a read `Next` with more rights than the narrow
  pointer.
- **Cross-checks**, each to hold on every row:
  - c0: a list wherever a row named place 3, rather than a ladder step;
  - c1: at a departure, the best pointer naming the reply's id in
    `pointers_held` equals the first read pointer naming it in the list
    (rank, `back`, `ahead`, `wide`, counts);
  - c2: at a departure, `in_the_answering_row` equals the list's first read
    slot naming the wanted id (kind, rank, counts);
  - c3: at the control place, c1's check for the wanted id against
    `control_pointers_held`.
- **Groups:** `var`'s lost home rows that depart at place 3 (`home_lost3`),
  home lost, home right, job lost and job right. `ctl` is grouped by
  `var`'s lost rows.

The check against row 178's trace (`same.jq`):

```
# claude-447: the row-slot trace's instrument. One v117 slot-trace report against v106's on the same reader and panel ($o): every field but the two new slot lists, prompt by prompt, and the reader's exact count. Counts only.
. as $N | $o[0] as $O
| {prompts: ($N.trace | length), exact_new: $N.replies_exact_by_the_reader,
   exact_old: $O.replies_exact_by_the_reader,
   differ: [range(0; $N.trace | length) as $i
            | select(($N.trace[$i] | del(.answering_row_slots, .control_row_slots)) != $O.trace[$i]) | $i]}
| . + {ok: (.prompts == ($O.trace | length) and .exact_new == .exact_old and .differ == [])}
```

The tally of one trace (`rows.jq`):

```
# claude-447: one reader's v117 slot-trace report (control place 3) on one panel: the slots of the row that answers place 3, the value's first id. answering_row_slots where the reply departs there, control_row_slots where it is right there. Each slot's rank among read slots is checked against the v106 fields (pointers_held, in_the_answering_row, control_pointers_held). Input: the report; $g the base grammar, $p the panel, $c cost.jq's output for the panel (var's lost rows); $r the reader (var or ctl), $t the panel's tag. Ids and counts only.
def tally(f): map(f | tostring) | group_by(.) | map({key: .[0], value: length}) | from_entries;
def tallyj(f): map(f | tojson) | group_by(.) | map({key: .[0], value: length}) | from_entries;
def count(f): map(select(f)) | length;
def narrow: .kind == "pointer" and .pointer[0] == 128 and .pointer[1] == 1 and .pointer[2] == 0;
def wide1: .kind == "pointer" and .pointer[0] == 128 and .pointer[1] == 1 and .pointer[2] == 1;
def listed: . as $L | [range(0; $L | length) as $k | $L[$k]
                       + {rank_read: (if $L[$k].read then ([$L[0:$k][] | select(.read)] | length) else null end)}];
def pick(f): [.[] | select(f)][0] | if . == null then null else {rank, rank_read, right, wrong, read, names} end;
def ph($l; $n): [$l[] | select(.answering_row and .names == $n)] | sort_by(.rank) | .[0]
  | if . == null then null else {rank, back, ahead, wide, right, wrong} end;
def lp($n): [.[] | select(.read and .kind == "pointer" and .names == $n)][0]
  | if . == null then null
    else {rank: .rank_read, back: .pointer[0], ahead: .pointer[1], wide: (.pointer[2] == 1), right, wrong} end;
def lin: [.[] | select(.read and .names == "the wanted id")][0]
  | if . == null then null else {kind, rank: .rank_read, right, wrong} end;
. as $R | $g[0] as $G | $p[0] as $P | $c[0] as $C | $R.trace as $T
| ([$C.lost_rows[] | {key: (.i | tostring), value: .}] | from_entries) as $LO
| [range(0; $P | length) as $i | $T[$i] as $s | $P[$i].reference as $f
   | ($s.outcome == "departs" and $s.place == 3) as $d3
   | ($s.control_by_slot != "") as $c3
   | ($s.answering_row_slots | listed) as $A
   | ($s.control_row_slots | listed) as $K
   | (if $d3 then $A elif $c3 then $K else [] end) as $L
   | ($L | pick(.kind == "next")) as $nx
   | ($L | pick(narrow)) as $na
   | {i: $i, role: ([range(0; $G.replies | length) | select($G.replies[.] == $f[0:3])][0]),
      lost: ($LO[$i | tostring] != null),
      src: (if $d3 then "answering" elif $c3 then "control" else "none" end),
      p2: (if $d3 then $s.copied[2] elif $c3 then $s.control_copied[2] else null end),
      n: ($L | length), nread: ($L | count(.read)),
      first: ([$L[] | select(.read)][0] | if . == null then null else {kind, names, p: ((.pointer // []) | .[0:3])} end),
      nar: $na, nar_n: ($L | count(narrow)),
      wid: ($L | pick(wide1)), nxt: $nx, cpy: ($L | pick(.kind == "copy")),
      tok: ($L | count(.kind == "token" and .names == "the wanted id")),
      held_right: ($L | any(.[]; .read and .wrong == 0 and .names == "the wanted id")),
      class: (if $nx == null or ($nx.read | not) then "missing"
              elif $na == null then "no narrow"
              elif $nx.right < $na.right then "outcounted" else "order" end),
      next_over_narrow: ($nx != null and $nx.read and $na != null and $nx.right > $na.right),
      c0: (if $d3 then ($s.by_slot == "ladder" or ($A | length) > 0)
           elif $c3 then ($s.control_by_slot == "ladder" or ($K | length) > 0) else true end),
      c1: (if $s.outcome == "departs" then ph($s.pointers_held; "the id the reply named") == ($A | lp("the id the reply named")) else true end),
      c2: (if $s.outcome == "departs"
           then ($s.in_the_answering_row | if . == null then null else {kind, rank, right, wrong} end) == ($A | lin)
           else true end),
      c3: (if $c3 then ph($s.control_pointers_held; "the wanted id") == ($K | lp("the wanted id")) else true end)}]
| . as $rows
| def group(f): [$rows[] | select(f)]
    | {rows: length, src: tally(.src), p2: tally(.p2), class: tally(.class), first: tallyj(.first),
       nar_rank: tally(.nar.rank_read), nar_n: tally(.nar_n), nar_wrong0: count(.nar != null and .nar.wrong == 0),
       nxt: tallyj(.nxt | if . == null then null else {read, rank_read, names} end),
       next_over_narrow: count(.next_over_narrow),
       wid: tallyj(.wid | if . == null then null else {read, rank_read, names} end),
       cpy: tallyj(.cpy | if . == null then null else {read, rank_read, names} end),
       tok: count(.tok > 0), held_right: count(.held_right), full: count(.n == 8), slots: tally(.n),
       counts: tallyj([.nar.right, .nar.wrong, .nxt.right, .nxt.wrong, .cpy.right, .cpy.wrong, .wid.right, .wid.wrong])};
  {reader: $r, panel: $t, prompts: ($T | length),
   checks: {c0: ($rows | count(.c0 | not)), c1: ($rows | count(.c1 | not)),
            c2: ($rows | count(.c2 | not)), c3: ($rows | count(.c3 | not))}}
  | . + {ok: (.prompts == ($P | length) and .checks == {c0: 0, c1: 0, c2: 0, c3: 0})}
  | . + {groups: {home_lost3: group(.role == 1 and .lost and .src == "answering"),
                  home_lost: group(.role == 1 and .lost), home_right: group(.role == 1 and (.lost | not)),
                  job_lost: group(.role == 0 and .lost), job_right: group(.role == 0 and (.lost | not))}}
```

The decision (`rows-pool.jq`):

```
# claude-447: the row-slot trace's decision, the six rows.jq summaries and the six same.jq outputs pooled (an array: jq -s). var's lost home rows that depart at place 3 decide: whether the row that answers there holds a read Next slot, and how its rights stand against the narrow reply-anchored pointer's (back 128, one ahead, not wide). Shares are compared by cross products. Counts only.
def tot(f): map(f) | add // 0;
def n($t; $k): ($t[$k] // 0);
map(select(has("groups"))) as $S | map(select(has("differ"))) as $D
| ($S | map(select(.reader == "var"))) as $V | ($S | map(select(.reader == "ctl"))) as $W
| ({kind: "next", names: "the wanted id", p: []} | tojson) as $NEXT
| ({kind: "pointer", names: "the wanted id", p: [128, 1, 0]} | tojson) as $NARROW
| {summaries: ($S | length), sames: ($D | length),
   ok: (($S | length) == 6 and ($D | length) == 6 and all($S[]; .ok) and all($D[]; .ok)),
   lost3: ($V | tot(.groups.home_lost3.rows)),
   missing: ($V | tot(n(.groups.home_lost3.class; "missing"))),
   outcounted: ($V | tot(n(.groups.home_lost3.class; "outcounted"))),
   order: ($V | tot(n(.groups.home_lost3.class; "order"))),
   no_narrow: ($V | tot(n(.groups.home_lost3.class; "no narrow"))),
   lost3_p2_read: ($V | tot(n(.groups.home_lost3.p2; "1"))),
   held_right: ($V | tot(.groups.home_lost3.held_right)),
   tok: ($V | tot(.groups.home_lost3.tok)),
   full: ($V | tot(.groups.home_lost3.full)),
   var_right: ($V | tot(.groups.home_right.rows)),
   var_right_narrow_first: ($V | tot(n(.groups.home_right.first; $NARROW))),
   var_right_missing: ($V | tot(n(.groups.home_right.class; "missing"))),
   ctl_lost: ($W | tot(.groups.home_lost.rows)),
   ctl_lost_next_first: ($W | tot(n(.groups.home_lost.first; $NEXT))),
   ctl_lost_next_over: ($W | tot(.groups.home_lost.next_over_narrow)),
   ctl_home_next_first: ($W | tot(n(.groups.home_lost.first; $NEXT) + n(.groups.home_right.first; $NEXT)))}
| (.outcounted + .order) as $rn
| . + {read_next: $rn,
       missing9: (.missing * 10 >= 9 * .lost3),
       read9: ($rn * 10 >= 9 * .lost3),
       outcounted9: (.outcounted * 10 >= 9 * $rn),
       order9: (.order * 10 >= 9 * $rn)}
| . + {rule: (if (.ok | not) or .lost3 == 0 then "instrument"
              elif .missing9 then "Next missing"
              elif .read9 and .outcounted9 then "Next outcounted"
              elif .read9 and .order9 then "order"
              else "partial" end)}
```

Checks done before this commit:
- All three programs ran with the laptop's jq on seven hand-built rows,
  read by `var` and by `ctl`. They gave what I worked out by hand:
  - Row 0 departs at place 3. A pointer naming another id ranks first. The
    row holds two narrow pointers, a read `Next` naming nothing with fewer
    rights, and unread `Copy`, wide and token slots naming the wanted id,
    eight slots in all. The first narrow pointer is taken, and the class
    is "outcounted".
  - Row 1 is right at place 3, with the narrow pointer first.
  - Row 2 is a job row right at place 3 by `Next` that departs at place 5.
    The control list is read.
  - Row 3 is a job row right at place 3 by `Copy`.
  - Row 4 departs by a ladder step at place 1, with no list.
  - Row 5 departs at place 3 with no `Next`, and `Copy` is held at rank 1
    ("missing").
  - Row 6 departs at place 3 after a place 2 read from a place. `Next` has
    90 right and 5 wrong against the narrow pointer's 70 and 0 ("order").
  - `ctl`'s rows are all exact, with control lists.
  - Every cross-check holds on them.
- `same.jq` passes both traces against copies without the lists. It names
  prompt 2 when that prompt's `control_by_slot` is changed.
- The decision gives "partial" on those six summaries with six `same.jq`
  outputs: 9 rows, 3 missing, 3 outcounted and 3 order. On five built sets
  it gives:
  - "Next missing" (27 of 30);
  - "Next outcounted" (30 of 30 read, 27 of those);
  - "order" (30 of 30 read, 27 of those);
  - "instrument" (one `same.jq` output not ok);
  - "partial" (24 of 30 missing).
  The first three sit at exactly nine in ten.

The run (`slot3-run.sh`, 48f906fd7f2e, staged in `runs/c447/slot3` with
`pins.sha256` d127a9be3848, 45 files):
1. Stops if it has run. Checks every pinned input: the binary
   (824358bc602b), the key, the base grammar, the three panels, both
   readers, row 178's six v106 traces, row 177's three cost outputs, the
   programs, the hand-built rows with their expected outputs, and itself.
2. Runs the three programs on the hand-built rows with wick's jq. Stops
   unless every output equals the laptop's byte for byte.
3. Traces each panel with `var` and `ctl`, one at a time, with time and
   peak memory.
4. For each trace, runs `same.jq` against row 178's trace and stops unless
   it holds. Then runs `rows.jq` and stops unless every cross-check holds.
5. Pools the six summaries and the six `same.jq` outputs into
   `decision.json`.

Guesses, before the trace:
1. The instrument holds (8/10).
2. `var`'s answering row holds no read `Next` on at least nine in ten of
   the 54 (5/10).
3. It holds a read `Next` naming the wanted id on at least 10 of the 54
   (4/10).
4. On the same 54 prompts, `ctl`'s row puts `Next` first, with more rights
   than its narrow pointer, on at least nine in ten (6/10).
5. On `var`'s 714 right home rows, the first read slot is the narrow
   pointer naming the wanted id on at least nine in ten (8/10).
6. `var`'s row holds a read wide pointer (128, 1) naming the wanted id on
   at least half of the 54 (4/10).
7. No token slot in `var`'s answering row names the wanted id on any of
   the 54 (7/10).
8. At least one of the 54 rows is full, at 8 slots (5/10).
9. Each trace takes under 1 s and 1 GB peak (9/10).

Decision rules, from `decision.json` (`var`'s lost home rows that depart at
place 3, pooled over the three panels), in this order:
1. **Instrument.** A pin, the hand-built rows, `same.jq` or a cross-check
   fails, or no lost row departs at place 3. Nothing is quoted. Next is the
   instrument.
2. **Next missing:** no read `Next` on at least nine in ten. `Next` then
   has fewer than two right reads in those rows.
   - Next: a sheet for a variety TRAIN whose home openings all end in 315,
     so 315 is read from a place and `Next` can earn rights there. That is
     one change against `var`, a GPU train with a FIT; its bar is written
     there.
3. **Next outcounted:** a read `Next` on at least nine in ten, with fewer
   rights than the narrow pointer on at least nine in ten of those.
   - Next: a sheet for a variety TRAIN where 315 also stands between the
     asked opening and the reply. The narrow pointer then meets wrong reads
     and falls below a `Next` that has none.
4. **Order:** a read `Next` on at least nine in ten, with at least the
   narrow pointer's rights on at least nine in ten of those. Ranked below
   it, `Next` has wrong reads.
   - Next: a host read of where `var`'s `Next` was wrong in TRAIN, with its
     own plan.
5. **Partial (otherwise).** The parts that hold are named. Next as the
   nearest rule.
- Whatever the rule, this is one draw of one reader, `n2rf1`. A rule here
  closes a configuration, never a mechanism. Any sheet needs its own plan
  and FIT.

### Result (2026-11-27)

Plan `33f1b7758435`. wick host, `runs/c447/slot3`, script `slot3-run.sh`
(48f906fd7f2e), `conjunction-probe-v117 slot-trace`, no build, no GPU, no
train.

Negatives first:

- **The rule is partial.** Neither "Next missing" nor "Next outcounted"
  fires.
  - On 24 of the 54 lost home rows (44 in 100), `var`'s answering row holds
    no read `Next`. That is under the nine in ten rule 2 needs. On those 24
    the row holds no `Next` slot at all.
  - It holds a read `Next` on 30 (56 in 100), under the nine in ten rule 3
    needs. On all 30, `Next` has fewer rights than the narrow pointer.
  - On 15 of the 30, `Next` names nothing, because place 2 was named by a
    token.
- **Guess 2 fails:** 24 of the 54 hold no read `Next`, not 49.
- **Guess 4 fails.** `ctl`'s row puts `Next` first on all 54 prompts, but
  never with more rights than its narrow pointer.
  - `Next`, `Copy`, the wide pointer and the narrow pointer record the same
    right count on every row, 217 to 1,760, with no wrong.
  - `ranked`'s sort is stable, so on that tie `Next` comes first by its
    place in the row.
- **Guess 8 fails.** None of the 54 rows is full; each holds 5 or 7 slots.
- **Row 178 was wrong** that listing the slots needed a build. The plan
  above corrects it.
- **Scope.** One draw of one reader, `n2rf1`, on three development panels.
  No milestone number is changed.

What holds:
- **No slot in `var`'s answering row has a wrong read, on any of the 54.**
  The narrow pointer is first on all 54 by right count alone. It has 206 to
  276 right reads, against 57 to 83 for every slot naming the wanted id.
- On 39 of the 54 the row holds read slots naming the wanted id, with no
  wrong:
  - `Copy` at read rank 1 and the wide pointer at read rank 2, each with 58
    to 83 right reads;
  - on 15 of the 39, `Next` too, at read rank 3, with 57 or 80.
- On the other 15 the row holds no read slot naming the wanted id. Place 2
  was named by a token, `Next` names nothing, and the row holds no `Copy`
  or wide pointer.
- No token slot names the wanted id on any of the 54.
- On `var`'s 714 right home rows the narrow pointer is the first read slot
  on all 714.

Instrument:
- `PINS OK` and `FIXTURES OK`.
- Each v117 trace equals row 178's v106 trace on every field but the two
  lists, on all 512 prompts. The exact counts are the same: `var` 488, 492
  and 492; `ctl` 512 on each.
- Every cross-check (c0 to c3) holds on every row of the six traces.
- Each trace took 0.28 to 0.52 s, at 242,720 to 267,408 kB peak.
- Outputs: `decision.json` 37c7ddb0b7ee, `outputs.sha256` 7da1398147f8.

The pre-registered numbers (`var`'s lost home rows that depart at place 3,
unless named):

| | m2-reply512 | third same | third stated | pooled |
|---|---|---|---|---|
| lost home rows, departing at place 3 | 18 | 18 | 18 | 54 |
| place 2 named by a token, read from a place | 9, 9 | 15, 3 | 15, 3 | 39, 15 |
| no read `Next` | 0 | 12 | 12 | 24 |
| read `Next` with fewer rights than the narrow pointer | 18 | 6 | 6 | 30 |
| of those, `Next` names the wanted id | 9 | 3 | 3 | 15 |
| narrow pointer first, with no wrong | 18 | 18 | 18 | 54 |
| read `Copy` and wide pointer naming the wanted id | 9 | 15 | 15 | 39 |
| no read slot naming the wanted id | 9 | 3 | 3 | 15 |
| token slot naming the wanted id; full rows | 0; 0 | 0; 0 | 0; 0 | 0; 0 |
| `var` right home: narrow pointer first | 238 | 238 | 238 | 714 |
| `ctl` on the 54: `Next` first; with more rights than the narrow pointer | 18; 0 | 18; 0 | 18; 0 | 54; 0 |
| `ctl` right home: the same | 238; 0 | 238; 0 | 238; 0 | 714; 0 |

Right reads in `var`'s answering row on the 54, by place 2 (every count
with 0 wrong):

| place 2 | rows | narrow pointer | `Next` | `Copy` and wide pointer |
|---|---|---|---|---|
| read from a place | 15 | 276 (9), 206 (6) | 80, 57; names the wanted id | 81, 58 |
| named by a token, `Next` held | 15 | 261 (9), 207 (6) | 30, 24; names nothing | none |
| named by a token, no `Next` | 24 | 238 (12), 266 (12) | none | 83, 77 |

Guesses:
- Held: 1 (the instrument), 3 (15 of the 54), 5 (714 of 714), 6 (39 of
  the 54), 7 (none) and 9 (0.52 s and 267,408 kB at most).
- Failed: 2 (24 of the 54), 4 (`Next` first on 54, with more rights on
  none) and 8 (no row full).

By rule 5 (partial), what holds is that the narrow pointer outranks by count
alone. On all 54 no slot has a wrong read, and every slot naming the wanted
id has fewer rights. The nearest rule is 3: a read `Next` on 30 of the 54,
outcounted on all 30. Rule 2's share stands at 24 of the 54.

**Read after the rule, not pre-registered.** This is arithmetic from
`ranked` on these counts; nothing ran.
- Take a slot with no wrong read. The narrow pointer falls below it once
  its own wrongs w give right_other × (w + 1) > right_narrow.
- On the 39 rows with `Copy` and the wide pointer, that is 2 wrong reads
  where the counts are 238 and 83. It is 3 on the rest: 276 and 81, 206 and
  58, 266 and 77.
- On the 15 rows with no read slot naming the wanted id, no order of the
  row's slots gives the wanted id.
- `ctl`'s order rests on a tie. Four slots have the same record, and
  `Next` is first by its place in the row.

Next:
- By rule 5, as rule 3: a sheet for a variety TRAIN where 315 also stands
  between the asked opening and the reply, so the narrow pointer meets
  wrong reads.
  - By the arithmetic above, 2 or 3 such reads per row would put `Copy` or
    the wide pointer first on the 39.
  - Whether `Copy` and the wide pointer stay free of wrong reads there is
    for that sheet to measure.
  - It is a GPU train, one change against `var`, with its own plan and
    FIT; its bar is written there.
- It would not reach the 15 rows with no read slot naming the wanted id.
  Those fit rule 2's step: home openings that all end in 315, so place 2 is
  read from a place. A sheet could carry both changes only as two arms,
  each against `var`.

## 315 between the opening and the reply: plan and expectations (2026-11-27)

After the owner's "Plan that sheet", the answer to "Plan the sheet for a
variety TRAIN where 315 stands between the opening and the reply?" (the
other choice was "Plan both arms"). So this is one arm against `var`.
Following row 179. The sheet is
[m2-train-variety-315-between-2026-11-27.md](../../../../harness/prep/m2-train-variety-315-between-2026-11-27.md).
Written and committed before any run on wick.

The question. On all 54 lost home rows, `var`'s answering row ranks the
narrow pointer first with no wrong read (row 179), and those rows are the
ones where 315 stands again after the asked opening (row 177). `var`'s
TRAIN never puts 315 in a value. Does a TRAIN that does give the narrow
pointer wrong reads, put `Copy` or the wide pointer first, and win the rows
back?

What the code says (`conjunction-probe.rs`, `m2_format`, 185–298):
- Each case draws, per role, a value of 1 + `below(12)` ids, each
  `pool[below(pool.len())]`: uniform by pool place (246–248). The opening,
  the order of the told turns, the asked role and the question follow.
- Each `below` call takes the next word of one splitmix64 sequence,
  whatever its bound. The number of calls a case makes does not depend on
  the pool. So with a longer pool, each case's value lengths, openings,
  turn order, asked role and question come out as `var`'s. Only the value
  ids differ: the same word taken mod 2,464 instead of 2,443.
- The variety pool holds 2,443 distinct ids and no 315. Replacing entries
  would keep every other value id but take the replaced ids out of TRAIN's
  values. So the change appends.

The one change: 21 more pool entries, each 315 (`v315-grammar.jq`).
- 21 is the whole number nearest to the bar panels' share of 315: 72 of
  8,424 value ids (24 of 4,104 on `m2-reply512`, 24 of 2,160 on each third
  panel). That gives 21 of 2,464 places, 0.85%. The rate is tuned to the
  bar panels, and the sheet says so.
- Expected from the draw (arithmetic): a value holds 315 about 5.3% of the
  time over lengths 1 to 12. A home-asked case has 315 between the opening
  and the reply about 8% of the time: in its home value, or in the job
  value told after it.
- So the answering rows' 206 to 276 cases would give 16 to 22 wrong reads,
  where 2 or 3 put a slot with no wrong read first. That holds only if
  those cases reach the same rows.
- Not known: whether `Copy` and the wide pointer also meet wrong reads.

Checked on wick through pipes before this plan (nothing written but the
staged files):
- The 315 grammar hashes to fba07bc0c35b. `v315-check.jq` gives `ok`
  true: pool 2,464, 21 added, all 315; 18 home openings, 10 ending in 315.
- `won.jq` gives the laptop's outputs on the hand-built rows, and the known
  answers on `var1`'s reads. With `var` as the arm: 18 lost home rows on
  each bar panel, 0 won. With `ctl` as the arm: 18 won, 0 new losses.
- Its recount from reply ids equals the printed counts (488, 492, 492;
  `ctl` 512).
- The 315 stream itself, drawn once by v106 in a wick temp folder outside
  the run folder, then removed:
  - its mask equals the variety stream's byte for byte, with the same
    1,685,334 tokens;
  - 387,898 places differ, all value ids, and 3,376 of them are now 315;
  - 315 holds 25,489 places there, against 22,113 in the variety stream.
  - About 3,324 was expected: about 19.5 value places a case (two told
    values and the reply's copy of the asked one), times 20,000, times
    21/2,464.
  - The run draws the stream again and prints the same comparison.

Fitness read 1 (fresh context, same lab, not the author): FIT WITH NOTES,
no blocker. Its four notes are written into the sheet:
- a failed read is logged and does not stop the run;
- `var`'s count in PASS and Cost is the one read again;
- the reply repeats the asked value;
- the UORT header is 64 bytes.
The skeleton finding and step 5's printed comparison came after the read,
and the sheet records that. My pre-run review passed (sheet).

Guesses (written before the run):
1. Instrument: `PINS OK inputs`, `RECIPE OK base` and `var`, `PINS OK
   grammar`, `FIXTURES OK`.
2. `var` read again gives `var1`'s reply ids on all fifteen panels.
3. `v315`'s GPU-written file equals its host file and is the same on a
   second run; every read is `equal`.
4. The run's 315 stream equals the temp draw: `MASK SAME AS var`, 387,898
   places differing, 3,376 of them 315. This is checked, not guessed.
5. `v315` gives 0 on the four swapped and untold panels.
6. `v315` wins back 9, 15 and 15. Those are all the lost rows where row
   179 found `Copy` naming the wanted id, and none of the others: PASS.
7. The 15 rows with no read slot naming the wanted id (9, 3, 3) stay lost.
8. No cost: blind same, both stated and both s panels within 16 of `var`.
9. At most 4 new losses on each bar panel.
10. q and qs within 16 of `var`.

Rules (the sheet's bar):
1. **Valid run:**
   - every OK line above;
   - the host save exiting 0;
   - the GPU train exiting 0 with its four parity flags true;
   - every read `equal`;
   - `ok` true on the three `won` lines.
   A parity failure is Not PASS and a finding for the kernel tests. A tool
   stop gives no count.
2. **Control first.** `var` read again should give `var1`'s counts. A
   difference is reported first, and the counts read again are used.
3. **Cost** (outranks any gain), either of:
   - `v315` more than 16 under `var` on `m2-reply512`, blind or third same,
     s or stated;
   - `v315` above 0 on any swapped or untold panel.
4. **PASS:** no cost, and on `m2-reply512`, third same and third stated:
   - won back at least 6, 10 and 10, which is two-thirds of 9, 15 and 15;
   - the count at least `var`'s plus the same number.
5. **Partial:** neither cost nor PASS, and won back summed over the three
   is at least 13, a third of the 39.
6. **None:** otherwise. Its cause comes from `v315`'s saved slot traces,
   read on the host:
   - if the narrow pointer still holds no wrong read in the answering row
     of more than half of the 54, the change did not reach the rows, which
     is a finding of the draw (L-007);
   - otherwise it reached them and did not win them back, for this
     configuration.
7. **Reported only:** the q and qs counts, new losses, other wins, the 315
   counts and the traces.

Next, by outcome (the sheet's stop rule):
- **PASS:** a sheet for the other step (home openings that do not all end
  in 315), as its own arm against `var`, and a second draw of the 315
  stream before any wider claim.
- **Partial:** a host read of the traces.
- **None:** the cause read.
- **Cost:** a trace of the new losses.

No milestone number changes.

### Result (2026-11-27)

Negatives first:
- **Guess 6 failed.** `v315` won back 18, 18 and 18 lost home rows, not
  9, 15 and 15. Every lost home row on the three bar panels came back,
  including those where row 179 found no `Copy` naming the wanted id.
- **Guess 7 failed.** The 15 rows with no read slot naming the wanted id
  (9, 3, 3) did not stay lost. They came back with the rest.
- **One new loss on each third panel** (third same row 107, third stated
  row 99; 0 on `m2-reply512`). Both are home rows. In both, the reply
  leaves the reference at place 3, the value's first id; the id there is
  not 315, and the reply is one id longer. Its cause is not read.
- The rate (21 of 2,464 pool places) was set from the bar panels' own share
  of 315. It is one TRAIN draw at seed 1. All fifteen panels are
  development panels; no sealed panel was read.
- The trace reading below came after the result and was not pre-registered.

The verdict by the sheet's bar: **PASS.**

| panel | `var` (read again) | `v315` | change |
|---|---|---|---|
| `m2-reply512` | 488 | 512 | +24 |
| blind same | 512 | 512 | 0 |
| blind s | 199 | 199 | 0 |
| blind swapped, untold | 0, 0 | 0, 0 | 0 |
| blind q, qs | 48, 7 | 48, 7 | 0 |
| blind stated | 512 | 512 | 0 |
| third same | 492 | 511 | +19 |
| third s | 390 | 390 | 0 |
| third swapped, untold | 0, 0 | 0, 0 | 0 |
| third q, qs | 8, 1 | 8, 1 | 0 |
| third stated | 492 | 511 | +19 |

| bar panel | lost home rows | won back | new losses | other wins |
|---|---|---|---|---|
| `m2-reply512` | 18 | 18 | 0 | 6 |
| third same | 18 | 18 | 1 | 2 |
| third stated | 18 | 18 | 1 | 2 |

- Rule 3 (Cost): not met. No count fell; the four swapped and untold
  panels stay at 0.
- Rule 4 (PASS): met. Won back 18, 18, 18 against 6, 10, 10; counts 512,
  511, 511 against at least 494, 502, 502.
- The other wins are exactly `var`'s lost job rows from the cost trace:
  272, 280, 324, 332, 368 and 376 on `m2-reply512`; 368 and 370 on third
  same; 376 and 378 on third stated.

Instrument (guesses 1 to 5 held):
- `PINS OK inputs`, `RECIPE OK base`, `RECIPE OK var`, `PINS OK grammar`,
  grammar check `ok`, `FIXTURES OK` (known answers held on all three bar
  panels).
- The 315 stream equals the temp draw: `MASK SAME AS var`; 315 in 22,113
  places in the variety stream and 25,489 in the 315 stream; 387,898
  places differ, 3,376 of them now 315. Tokens sha256 e48f0736e115, mask
  sha256 381ff6a73bdb (the variety stream's).
- `var` read again gives `var1`'s reply ids on all fifteen panels.
- Host save exit 0. GPU train exit 0, with `equal`, host is file, GPU is
  file, same on a second run and control differs all true. Reader
  57931a9fb20b; 34,471 forms; 1,919,443 held rows; kernel 555,026 ms;
  host train 14,762 ms.
- All fifteen reads `equal`. `won` `ok` true on all three. The three slot
  traces exit 0.
- Guesses 8, 9 and 10 held: no cost, at most 1 new loss per bar panel, q
  and qs unchanged.

The traces, read after the result (v117 slot-trace at place 3, summed by
row 179's `rows.jq` with the cost trace's lost rows, into
`runs/c447/v315post`; host only):
- On all 54 lost home rows, the narrow pointer in the row that now answers
  place 3 holds 42 to 50 wrong reads, where `var`'s held none (row 179).
  It now ranks third to sixth among the read slots.
- The first read slot now names the wanted id on all 54: on `m2-reply512`,
  `Copy` on 9 and the wide pointer on 9; on each third panel, `Copy` on 15
  and the wide pointer on 3.
- On `m2-reply512` all 18 rows now hold seven slots, with the wide pointer
  naming the wanted id at read rank 0 or 1. In `var`, 9 of them held five
  slots with neither the wide pointer nor `Copy` (row 179). So the 315
  stream changed which slots those rows hold, as well as their order. That
  is why guess 7 failed.
- On `var`'s lost job rows, the first slot is a pointer (back 7, ahead 4)
  naming nothing. `Copy` (read rank 2) and the wide pointer (read rank 3)
  name the wanted id. How these rows came back is not read.

What this says, scoped: on one draw of a variety TRAIN at seed 1, 21 pool
entries of 315 gave the narrow pointer wrong reads on the answering rows.
`Copy` or the wide pointer then ranked first, and every lost home row on
the three bar panels came back at no cost. It does not say the same holds
at another seed, another rate, or on panels not read here.

Next (the sheet's PASS unlock):
- a second draw of the 315 stream before any wider claim;
- a sheet for the other step (home openings that do not all end in 315),
  as its own arm against `var`. With all 54 lost home rows back, that arm
  has nothing left to win on these panels; it would test the step on its
  own.
- the two new losses are a trace read of their own.

No milestone number changes.

## The 315 arm at seed 2: plan and expectations (2026-11-27)

After the owner's "Plan seed 2 draw", the answer to "Plan a second draw of
the 315 stream at seed 2 before any wider claim?" (the other choice was
"Trace new losses"). Following row 180. The sheet is
[m2-train-variety-315-seed2-2026-11-27.md](../../../../harness/prep/m2-train-variety-315-seed2-2026-11-27.md).
Written and committed before any run on wick.

The question. Row 180 is one draw, and so is `var`'s cost (row 176). At
seed 2, does the variety TRAIN lose the same home rows, and does the 315
TRAIN win them back at no cost?

The design: two new readers at seed 2.
- `var-s2` is `n2rf1` on the variety grammar's seed-2 stream, and
  `v315-s2` is `n2rf1` on the 315 grammar's seed-2 stream.
- They are compared with each other. At one seed both grammars give the
  same case skeleton, and only value ids differ. A seed-2 reader against a
  seed-1 reader would mix the 315 change with the draw.
- The lost rows are `var-s2`'s home rows that the seed-2 base reader
  (`runs/c447/seed2/n2rf1`, row 134) answers. That reader answers all 512
  of each bar panel.
- `v315`'s file (seed 1) is read again first, as the control.

Checked on wick before this plan (a temp folder, then removed; and pipes):
- The base grammar at seed 2 makes `data/m2fmt-s2` again, byte for byte.
- The variety and 315 grammars at seed 2:
  - give one mask (`707b18684a6e…`) and 1,685,687 tokens each;
  - 387,852 places differ, 3,288 of them now 315;
  - 315 stands in 22,155 places in the variety stream and 25,443 in the
    315 stream.
  - The run checks both streams' sha256 against this draw.
- `won.jq` on `v315`'s reads gives row 180's three `won` lines again, byte
  for byte.
- With the seed-2 base reader as the control, `var1`'s `var` gives the same
  18, 18 and 18 lost home rows.

Fitness read 1 (fresh context, same lab, not the author): FIT WITH NOTES,
no blocker. Its four notes are written into the sheet:
- replies that differ from row 180's are the control-first finding, not a
  failed valid run;
- the printed parity flags and read lines are read in full before any
  count;
- the 315 grammar equals the variety grammar but for the pool (checked
  through pipes), so `won.jq` takes one home opening for all nine lines;
- No test outranks Cost and PASS.
The reader left two points open, and the author checked both after it:
`Draw::below` takes one word per call, and the pin path list on wick is
the laptop's. My pre-run review passed (sheet).

Guesses (written before the run):
1. Instrument: `PINS OK inputs`, the four `RECIPE OK` lines, `FIXTURES OK`
   and `STREAMS OK`.
2. `v315` read again gives row 180's reply ids on all fifteen panels.
3. Both seed-2 files equal their host files and are the same on a second
   run; all 45 reads are `equal`.
4. `var-s2` loses home rows again: L is 18, 18 and 18. On the three bar
   panels, `var-s2` gets none of seed 1's 54 lost rows right (`varon1` won
   0, 0, 0). The loss belongs to the grammar and the panels (rows 177 and
   178), not to the draw.
5. `var-s2` gives 488, 492 and 492 on the bar panels, as `var` did.
6. `v315-s2` wins back 18, 18 and 18 (`won2`): PASS.
7. At most 2 new losses on each bar panel.
8. No cost: `v315-s2` is within 16 of `var-s2` on the seven cost panels,
   and 0 on the four swapped and untold panels.
9. `won1`: `v315-s2` also wins back 18, 18 and 18 of seed 1's lost rows.
10. Off the bar panels, `var-s2` differs from `var` by at most 16 on blind
    and third same, s and stated. q and qs may move more, as the base
    reader's blind q did from seed 1 to seed 2 (76 to 60).

Rules (the sheet's bar):
1. **Valid run.**
   - every OK line above;
   - both host saves exiting 0;
   - both GPU trains exiting 0 with their four parity flags true;
   - all 45 reads `equal`;
   - `ok` true on all nine `won` lines.
   A parity failure is Not PASS and a finding for the kernel tests. A tool
   stop gives no count.
2. **Control first.** `v315` read again should give row 180's reply ids. A
   difference is reported first.
3. **No test.** A bar panel counts when `var-s2` loses at least 6 home
   rows on it (L, `won2`'s `home_lost`). If none counts, the seed-2
   variety draw does not lose these rows. That is a finding about `var`'s
   cost, not a result for 315.
4. **Cost** (outranks any gain), either of:
   - `v315-s2` more than 16 under `var-s2` on `m2-reply512`, blind or
     third same, s or stated;
   - `v315-s2` above 0 on any swapped or untold panel.
5. **PASS:** no cost, at least one bar panel counts, and on each that
   counts, both:
   - won back at least ⌈2L/3⌉;
   - `v315-s2`'s count at least `var-s2`'s plus ⌈2L/3⌉.
6. **Partial:** none of the above, and won back summed over the counting
   panels is at least ⌈ΣL/3⌉.
7. **None:** otherwise. Its cause comes from the saved traces, read on the
   host. If the narrow pointer still holds no wrong read in the answering
   row on more than half the lost rows, the change did not reach them at
   this draw (L-007).
8. **Reported only:**
   - `var-s2` against the seed-2 base reader and against `var`;
   - `won1` and `varon1`;
   - `v315-s2` against `v315`;
   - q and qs, new losses and other wins;
   - the 315 counts and the traces.

Next, by outcome (the sheet's stop rule):
- **PASS:** the 315 result holds over two draws, scoped to development
  panels and this rate. Then a sheet for the other step (home openings
  that do not all end in 315) as its own arm, and a host trace read of the
  new losses on both draws.
- **No test:** a host read of `var-s2`'s replies against row 177's rule.
- **Partial:** a host read of both seed-2 readers' traces.
- **None:** the cause read.
- **Cost:** a trace of `v315-s2`'s new losses.

No milestone number changes.

### Result (2026-11-28)

Negatives first:
- **Guess 5 failed.** `var-s2` gave 494, 494 and 494 on the bar panels,
  not 488, 492 and 492. At seed 2 the variety TRAIN loses only the 18 home
  rows on each. It does not lose the job rows `var` lost at seed 1 (6, 2,
  2): `varon1` has `var-s2` right on all of them, with no new loss. That
  part of `var`'s cost came from the seed-1 draw.
- **Guess 7 failed on `m2-reply512`:** 3 new losses (rows 224, 320 and
  380), not at most 2. None is a home row. The reply leaves the reference
  at place 5 or 6, and the id there is not 315.
- **Two new losses on each third panel** (third same rows 47 and 283, third
  stated rows 39 and 275). All four are home rows. The reply leaves the
  reference at place 3, the value's first id, and the id there is not 315.
- **The new losses moved with the draw.** `v315` at seed 1 is right on all
  seven, and seed 1's two losses (rows 107 and 99) are right at seed 2. So
  `v315-s2` is 3, 2 and 2 short of 512, where `v315` was 0, 1 and 1. The
  cause is not read.
- `var-s2` falls to 32 on blind q, against 60 for the seed-2 base reader
  and 48 for `var`. `v315-s2` gives 48 there. q is reported only.
  `v315-s2` is 2 under `var-s2` on third s (383 against 385), inside the
  margin of 16.
- Seeds 1 and 2 are two points, not a spread. The rate is still tuned to
  the bar panels' share of 315. All fifteen panels are development panels;
  no sealed panel was read. The six slot traces were written but are not
  read here.

The verdict by the sheet's bar: **PASS.**

| panel | seed-2 base | `var-s2` | `v315-s2` | `v315` (seed 1) |
|---|---|---|---|---|
| `m2-reply512` | 512 | 494 | 509 | 512 |
| blind same | 512 | 512 | 512 | 512 |
| blind s | 199 | 199 | 199 | 199 |
| blind swapped, untold | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| blind q, qs | 60, 9 | 32, 5 | 48, 7 | 48, 7 |
| blind stated | 512 | 512 | 512 | 512 |
| third same | 512 | 494 | 510 | 511 |
| third s | 382 | 385 | 383 | 390 |
| third swapped, untold | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| third q, qs | 16, 1 | 8, 1 | 8, 1 | 8, 1 |
| third stated | 512 | 494 | 510 | 511 |

| bar panel | L (`won2`) | won back | new losses | other wins | `won1` won back | `varon1` won back, other wins |
|---|---|---|---|---|---|---|
| `m2-reply512` | 18 | 18 | 3 | 0 | 18 | 0, 6 |
| third same | 18 | 18 | 2 | 0 | 18 | 0, 2 |
| third stated | 18 | 18 | 2 | 0 | 18 | 0, 2 |

- Rule 3 (No test): not met. All three bar panels count (L is 18, at
  least 6).
- Rule 4 (Cost): not met. The largest fall against `var-s2` on the seven
  cost panels is 2 (third s). The four swapped and untold panels stay at 0.
- Rule 5 (PASS): met. ⌈2L/3⌉ is 12. Won back 18, 18 and 18; counts 509,
  510 and 510, against at least 506, 506 and 506.
- **The same rows at both seeds.** On each bar panel, `var-s2`'s 18 lost
  home rows are the 18 that `var` lost at seed 1: `won2` and `won1` give
  one `lost_rows` list. Guess 4 held. The home loss belongs to the grammar
  and the panels, not to the draw.

Instrument (guesses 1, 2, 3, 8, 9 and 10 held):
- `PINS OK inputs`; `RECIPE OK` for base1, base2, var1 and v3151;
  `FIXTURES OK`; `STREAMS OK`. Both streams match the temp draw. 315
  stands in 22,155 and 25,443 places; 387,852 places differ, 3,288 of
  them now 315.
- Control first: `v315` read again gives row 180's reply ids on all
  fifteen panels.
- `var-s2`: host save exit 0. Reader 5596140cdb60; 34,463 forms;
  1,900,663 held rows. GPU train exit 0, with `equal`, host is file, GPU is
  file, same on a second run and control differs all true. Kernel
  527,879 ms; host train 14,620 ms.
- `v315-s2`: host save exit 0. Reader 840780fa0092; 34,427 forms;
  1,925,254 held rows. GPU train exit 0, with the same five flags true.
  Kernel 549,598 ms; host train 14,258 ms.
- All 45 reads `equal`. `ok` true on all nine `won` lines. The six slot
  traces exit 0. The run went from 04:36:46Z to 05:59:52Z.
- Guess 10: off the bar panels, `var-s2` is within 5 of `var` on blind and
  third same, s and stated. The largest gap is third s (385 against 390).

The new-loss read came after the result and is host only (`newlost.jq`,
into `runs/c447/v315s2post`). It gives row numbers, whether the row is a
home row, the first place the reply leaves the reference, and whether 315
stands there in the reference or the reply. On both third panels the new
losses come in pairs 8 rows apart (47 and 39, 283 and 275), as 107 and 99
did at seed 1. Whether they are the same cases is not checked.

What this says, scoped: at a second draw (seed 2), the variety TRAIN lost
the same 18 home rows on each bar panel. 21 pool entries of 315 won all 54
back, at no cost. So the result holds at two seeds, at one rate, on
development panels. Each draw left a few new losses, on different rows:
2 at seed 1 and 7 at seed 2. It does not say the same holds at another
rate or on panels not read here.

Next (the sheet's PASS unlock):
- a sheet for the other step (home openings that do not all end in 315),
  as its own arm;
- a host trace read of the nine new losses on both draws: rows 107 and 99
  at seed 1, and the seven above at seed 2. The slot traces are already
  written (`runs/c447/v315` and `runs/c447/v315s2`).

No milestone number changes.

## The nine new losses: plan and expectations (2026-11-28)

After the owner's "Trace new losses", the answer to "Which comes next: a
trace read of the nine new losses, or the other-step sheet?" (the other
choice was "Plan other step"). This is a host read of saved v117 slot
traces, plus two host re-traces. There is no training, no GPU and no
sheet. Written and committed before the read.

The question: why does the 315 reader go wrong on nine rows that the
variety reader at the same seed gets right? The nine:
- seed 1, `v315` against `var`: third same row 107 and third stated row 99;
- seed 2, `v315-s2` against `var-s2`: `m2-reply512` rows 224, 320 and 380,
  third same rows 47 and 283, third stated rows 39 and 275.

The read:
- **The 315 reader.** On each row, the 315 reader's own trace gives the
  slots of the row that answers the place where the reply departs
  (`answering_row_slots`).
- **The variety reader, home rows.** On the six home rows (place 3), the
  variety reader's trace at control place 3 gives the slots of its row
  that answers place 3 (`control_row_slots`). At seed 1 that trace is
  `runs/c447/slot3/var.*`, from row 179; at seed 2 it is
  `runs/c447/v315s2/trace.var-s2.*`.
- **The variety reader, the three non-home rows** (places 5 and 6). These
  have no saved trace at those places. `var-s2` is traced again on the
  host with v117 `slot-trace` (limit 48) on `m2-reply512` at control
  places 5 and 6, into `runs/c447/v315s2post`.
- For each row, both readers' slots are listed in rank order, each with:
  - kind;
  - pointer back, ahead and wide;
  - what it names;
  - read or not;
  - right and wrong reads.
- One host check asks whether the third-panel pairs (107 and 99, 47 and 39,
  283 and 275) are the same cases. It compares their reference ids for
  equality, without printing them.
- `newtrace.jq` writes row numbers, kinds, counts and the names categories
  only.

Seen before these guesses: `v315-s2`'s third-same trace departs only with
`by_slot` "pointer" and `by_row` "own". Guess 3 is scored on the other
seven rows only.

Classes (fixed before the read):
- **order:** a read slot in the 315 reader's answering row names the
  wanted id, but a read slot naming the id the reply named ranks above it;
- **missing:** no read slot in that row names the wanted id;
- **instrument:** the trace disagrees with `newlost.jq` (no departure, or
  another place), or the first read slot names the wanted id. This is a
  finding about the trace, not about the reader.

Guesses (written before the read):
1. Instrument: every trace and jq exits 0. The 315 reader's trace departs
   on all nine at the places `newlost.jq` found (3 and 3; 5, 6, 6, 3, 3,
   3, 3). The variety reader's trace is exact on all nine.
2. Order, not missing, on at least 7 of the 9. The wanted id is still in
   a read slot.
3. The 315 reader's first read slot is a pointer in its own row on the
   other seven too (`by_slot` pointer, `by_row` own).
4. On the six home rows, the first read slot is not the narrow pointer
   (back 128, ahead 1, not wide). The narrow pointer there holds at least
   40 wrong reads, as on the 54 won-back rows (row 180).
5. In the variety reader, the first read slot names the wanted id on all
   nine. On the six home rows it is the narrow pointer.
6. The third-panel pairs are the same cases: equal reference ids, and the
   same first read slot (kind and pointer) in the 315 reader within each
   pair.

Next, by outcome:
- If one cause (the same outranking slot shape) covers at least 5 of the
  9, write a sheet for a change aimed at that slot. It comes from the
  geometry, with its own FIT, and is not a change of rate.
- If the nine are mostly missing, the 315 stream changed which slots those
  rows hold, as for the 15 at seed 1 (row 180). Then the other-step sheet
  comes first.
- Otherwise the nine are scattered. They are left as a reported cost, and
  the other-step sheet comes next.

No milestone number changes.

### Result (2026-11-28)

Negatives first:
- **Guess 3 failed.** The wrong id comes from a pointer on all nine, but on
  `m2-reply512` rows 224, 320 and 380 that pointer is in a shared row
  (`by_row` shared), not the row's own. On 107 and 99 it is the row's own,
  but the first read slot there is `Next`, which names nothing.
- **Guess 5 failed on rows 224, 320 and 380.** There `var-s2`'s first read
  slot is the narrow pointer, and it names nothing. `Next` answers with the
  wanted id at read rank 1. On the six home rows guess 5 held.
- **No single outranking slot shape covers 5 of the 9.** The wide pointer
  back 9, ahead 4 answers on 2 rows (seed 1). The pointer back 8, ahead 4
  answers on 4 (seed 2). The narrow pointer answers on 3 (seed 2). By the
  plan's Next rule the nine are scattered. They stay a reported cost, and
  the other-step sheet comes next.
- Why `v315-s2`'s narrow pointer reads an id on rows 224, 320 and 380 is
  not read (below).
- One draw at each seed. Development panels only. The pattern under
  "After the read" was not pre-registered.

By the plan's classes, all nine are **order**. On every row, a read slot
in the 315 reader's answering row still names the wanted id. A read slot
naming the reply's id ranks above it.

| rows (seed) | cases | 315 reader: the slot that answers (right, wrong) | the slot naming the wanted id (right, wrong), read rank | variety reader: first read slot |
|---|---|---|---|---|
| 107, 99 (1) | 1 | pointer back 9, ahead 4, wide (33, 0) | narrow pointer (248, 40), 4 | narrow pointer, the wanted id (225, 0) |
| 47, 39 and 283, 275 (2) | 2 | pointer back 8, ahead 4 (46, 1) | narrow pointer (273, 44), 5 | narrow pointer, the wanted id (232, 0) |
| 224; 320, 380 (2) | 2 | narrow pointer, shared row (7, 0) | `Next` (1,044, 153), 1 | narrow pointer naming nothing (13, 0), then `Next` |

Guesses:
1. Held. Every trace and jq exits 0. The 315 reader's trace departs on
   all nine at the places `newlost.jq` found; the variety reader's is
   exact on all nine.
2. Held: order on 9 of 9.
3. Failed (above).
4. Held. On the six home rows the first read slot is `Next` (seed 1) or
   the pointer back 5, ahead 3 (seed 2); both name nothing. The narrow
   pointer holds 40 and 44 wrong reads, at read rank 4 and 5.
5. Failed on 224, 320 and 380 (above); held on the six home rows.
6. Held. 107 and 99, 47 and 39, and 283 and 275 have equal reference ids
   and equal slot lists. 47 and 283 are different cases with one slot
   list: the same answering row. 320 and 380 are one case; 224 is another,
   with the same slot list.

After the read (post-hoc; host only; `runs/c447/v315s2post`, 19 outputs
in `outputs.sha256`):
- **The rank.** On all 18 rows listed (both readers), the read slots stand
  in the order of right/(right+wrong+1). A slot naming nothing passes, and
  the first slot naming an id answers.
- **One pattern on all nine.**
  - The slot that answers has few reads and almost no wrong reads: 7 to
    46 right, 0 or 1 wrong, scores 0.875 to 0.971.
  - The slot naming the wanted id has many reads and some wrong: 248 to
    1,044 right, 40 to 153 wrong, scores 0.858 to 0.871.
  - It is a property of the score, not of one slot shape.
- **The home rows.**
  - The narrow pointer is anchored at 315, one ahead: the value's first id
    after the home opening. In the variety reader it holds no wrong read
    and ranks first.
  - With 315 in the pool it holds 40 and 44 wrong reads, which drop it to
    0.858. That is the change that won back the 54.
  - On these three cases, the first read slot that names an id is a
    pointer anchored at id 349, four ahead. It is not in the variety
    reader's row for that case (`var-s2` holds one slot list on all four
    seed-2 home rows).
  - On the two seed-2 cases, the row also holds no `Copy` and no wide reply
    pointer. In `var-s2`'s row both name the wanted id (69, 0).
- **Rows 224, 320 and 380.**
  - Both readers anchor the shared row's narrow pointer at id 280 (not
    315), and it stands 3 times in both.
  - In `v315-s2` it stands with the word 3 times and reads an id; in
    `var-s2`, 0 times, and it reads nothing. One prompt, one anchor; why
    the count differs is not read.
  - The pointer's 7 rights then outrank `Next`'s 1,044 rights with 153
    wrong.

What this says, scoped: 315 in the pool wins back the lost home rows by
giving the narrow pointer wrong reads, so that another slot ranks first.
The nine new losses are rows where the slot that then ranks first names
another id. On all nine it ranks first because it has few reads and no
wrong read, not because of its shape or what it names. That is the same
property that let `Copy` and the wide pointer win back the 54.

Next (by the plan's rule): the nine stay a reported cost of the 315 arm.
The other-step sheet comes next. The post-hoc pattern (few reads outrank
many reads with a few wrong) is a candidate for its own plan, from the
geometry, after that.

No milestone number changes.

## Home openings that end in 315: plan and expectations (2026-11-28)

After the owner's "Plan other step", the answer to "Plan the other-step
sheet next, as the rule says?" (the other choice was "Plan few-reads
read"). The sheet is
[m2-train-variety-home-end-315-2026-11-28.md](../../../../harness/prep/m2-train-variety-home-end-315-2026-11-28.md).
Written and committed before any run on wick.

Negatives first:
- **Erratum.** Rows 180, 181 and 182 called the other step "home openings
  that do not all end in 315". So did their notes above, their PR comments
  and the seed-2 sheet's stop rule. That names `var`'s problem, not the
  change. The step, as rows 177 to 179 define it, is a variety TRAIN whose
  home openings all end in 315. Those rows stand as written; this corrects
  them.
- **Row 179's reason for the step is incomplete.** It held that home
  openings ending in 315 let place 2 be read from a place. A host trace of
  `ctl` and `var` at control place 2, run before this plan (below), shows
  `ctl`'s read anchors on the id before 315, not on 315 itself. Appending
  315 alone gives that id after only 3 of the 18 openings, as in `var`.
  So this sheet runs the step as named, and a second arm that gives every
  opening the id before 315 as well.

The question: does a variety TRAIN let `n2rf1` read place 2 (the home
reply opening's 315) from the asked opening, as `ctl` does? If it does,
does `Next` then name the value's first id at place 3 and win back
`var`'s 54 lost home rows?

What the code says (`conjunction.rs`, `Entry::name` and
`HeldRow::ranked`):
- A pointer reads the token `ahead` places after the latest earlier stand
  of its anchor. The anchor is a question token (`back` under 128) or the
  reply's own id (`back` 128 and up).
- `Copy` reads the token after the latest earlier stand of the context's
  last two ids, above the read floor. Under the `stay` read, it reads
  after the place the token before was read from, where the pair stands
  there.
- `Next` reads the token after the place the last pointer, copy or `Next`
  read. After a token slot names an id, `Next` names nothing.
- A row ranks its slots by right/(right+wrong+1). On a tie, a read comes
  before a token, then the slot with more rights, then the lower slot.

The control-place-2 trace (host, `conjunction-probe-v117 slot-trace ... 48
2`, `m2-reply512`, into `runs/c447/vend-pre2`; ids and counts only):
- **`ctl`, all 256 home rows.** The first read slot at place 2 is a pointer
  ahead 1, anchored on the home reply opening's middle id, 2097, which has
  one earlier stand:
  - question-anchored, back 7 on 88 rows and back 8 on 88;
  - the reply-anchored narrow pointer on 80.
  - Each ties the slot naming 315 as a token: 211, 248 or 224 rights, no
    wrong. It ranks first because, on a tie, a read comes before a token.
  - So place 2 is read from the asked opening's 315, and `Next` follows
    from there.
- **`var`, all 256 home rows.** The control record names place 2 with the
  token slot.
  - Not resolved: on 9 of the 18 lost rows, the place-3 trace's `copied`
    flags say place 2 was read from a place. The two records disagree; the
    reader reads a second time where the first pass meets an empty read,
    and which pass each record keeps is not read. The cause rule below
    uses the place-3 flags, as row 179 did.

The grammars (counts only):
- **Base.** Both home openings end in (2097, 315). Four of the 6 home
  questions hold 2097, 2 or 3 places from their end. No job opening, job
  question or pool entry holds 2097.
- **`var`.** Of the 18 home openings, 10 end in 315, 3 end in (2097, 315)
  and 5 hold 2097. Eleven of the 20 home questions hold 2097. Two hold 315,
  second from their end. The pool holds neither id.
- So in `var`, a read of 315 anchored on 2097 is right after 3 openings in
  18, wrong after 2, and names nothing after 13. The token slot is right
  after all 18 and outranks it.

The two arms, each one change against `var`'s grammar, each drawn as
20,000 cases at seed 1:
- **`vend`, the step as rows 177 to 179 name it.** 315 is appended to the 8
  home openings that end in another id (`vend-grammar.jq`, 7ed7f05f4f1d).
  All 18 end in 315; still 3 end in (2097, 315).
- **`vpair`, every opening as the base openings end.** Every home opening
  ends in (2097, 315) (`vpair-grammar.jq`, 3edff804666f). Of the 18:
  - 3 already end so and are kept;
  - 7 end in 315 after another id, and get 2097 inserted before it;
  - 8 end in another id, and get both appended.
- Nothing else changes; the checks (`vend-check.jq`, `vpair-check.jq`)
  give `ok` true.
- `m2_format` draws an opening by its place among the 18, and every
  `below` call takes one splitmix64 word whatever the bound. So each case
  draws the same opening place, value, order, role and question as in
  `var`'s stream.

The two streams, drawn once by v106 before this plan (`runs/c447/vend-pre`
and `vend-pre2`, kept; `align.awk` walks each against `var`'s stream):
- **`vend`.** 1,694,255 tokens, against `var`'s 1,685,334: 8,921 ids
  inserted, all 315. About 8,889 was expected (20,000 × 8/18). Tokens
  d24c64ea030f, mask a5e455f6a972.
- **`vpair`.** 1,710,995 tokens: 25,661 ids inserted, 16,740 of them 2097
  and 8,921 of them 315. Tokens 808c4e587154, mask 8b80f88167cd.
- In both, nothing else changes. The mask holds 229,507 ones, as `var`'s
  does, and every inserted place is outside the reply.
- The run draws both again; their sha256 must equal these, or it stops.

What each arm should do, read from the code before the run:
- **`vend`.** The read at place 2 still finds 2097 before 315 after only 3
  openings in 18, so the token slot keeps place 2 and `Next` names nothing
  at place 3. Now every opening ends in 315, so the narrow pointer at place
  3 (anchored on 315, one ahead) reads on every home case and is never
  wrong in TRAIN. It should still rank first. On the 54, where 315 stands
  again later in the prompt, it reads the wrong id: `vend` should lose
  them as `var` does.
- **`vpair`.** After every opening, the read anchored on 2097 finds 315. It
  should tie the token slot at place 2 and rank first, as in `ctl`. `Next`
  then reads the value's first id at place 3, right on every home case.
  `Copy`, the wide pointer and the narrow pointer are right there too. In
  `ctl` that tie fell to `Next` by its place in the row (row 179); whether
  it falls the same way in `vpair` is not known.

The panels' home rows (`panelhome.jq`, 256 a panel; counts of where the
told value follows 315):
- `m2-reply512`, and blind and third same, q and stated: 256 after 315;
- blind and third s and qs: 199 after 315, 57 after another id;
- swapped: 256 after another id; untold: not told.
- The 57 risk a cost for both arms: their TRAIN no longer tells a home
  value after any id but 315.

Fitness reads (fresh context, same lab, not the author; the sheet has the
detail):
- Read 1 ran out of context and gave no verdict. What it checked holds.
- Read 2 (the script) and read 3 (the code and the draws): FIT WITH NOTES,
  no blocker.
- The notes are written in:
  - the script asserts the middle id is 2097;
  - `vend` is walked against 315 alone;
  - the `Copy` line above is corrected.
- My pre-run review passed (sheet).

Guesses (written before the run):
1. Instrument: `PINS OK inputs`, `RECIPE OK base` and `var`, `PINS OK
   grammar` and `STREAMS OK` for both arms, both checks `ok`, `FIXTURES
   OK`.
2. `var` read again gives `var1`'s reply ids on all fifteen panels.
3. Each arm's GPU-written file equals its host file and is the same on a
   second run; every read is `equal`.
4. **`vend`: None.** At most 3 won back on each bar panel. On more than
   half of the 54, place 2 is not read from a place in `vend`'s place-3
   trace.
5. **`vpair`: PASS.** 18, 18 and 18 won back.
6. On all 54, `vpair`'s place-3 trace reads place 2 from a place, and the
   first read slot at place 3 is `Next`, naming the wanted id.
7. Neither arm costs: within 16 of `var` on `m2-reply512`, blind same, s
   and stated, third same, s and stated; 0 on swapped and untold.
8. At most 2 new losses on each bar panel, for each arm.
9. Other wins: at most 2 on each bar panel, for each arm. `var`'s lost job
   rows (6, 2 and 2) stay lost.
10. q and qs within 16 of `var`, for each arm (reported only).

Rules, for each arm on its own (the sheet's bar):
1. **Valid run:**
   - every OK line above;
   - the arm's host save exiting 0;
   - its GPU train exiting 0 with its four parity flags true;
   - its fifteen reads, and `var`'s, `equal`;
   - `ok` true on its three `won` lines.
   A parity failure is Not PASS for that arm and a finding for the kernel
   tests. A tool stop gives no count.
2. **Control first.** `var` read again should give `var1`'s counts. A
   difference is reported first, and the counts read again are used.
3. **Cost** (outranks any gain), either of:
   - the arm more than 16 under `var` on `m2-reply512`, blind same, s or
     stated, or third same, s or stated;
   - the arm above 0 on any swapped or untold panel.
4. **PASS:** no cost, and on each of `m2-reply512`, third same and third
   stated:
   - won back at least 12, ⌈2L/3⌉ with L = 18;
   - the arm's count at least `var`'s plus 12.
5. **Partial:** neither cost nor PASS, and won back summed over the three
   is at least 18, ⌈54/3⌉.
6. **None:** otherwise. Its cause comes from the arm's saved place-3
   traces, read on the host. On the 54, take `copied[2]` from a row that
   departs at place 3 and `control_copied[2]` from a row exact there:
   - if place 2 is not read from a place on more than half, the change did
     not move place 2;
   - otherwise place 2 moved, and a slot naming another id outranks `Next`.
   Either way it closes this configuration, not the mechanism (L-007).
7. **Reported only:** `vpair` against `vend`; the q and qs counts, new
   losses and other wins; the 315 and 2097 counts; the traces.

Next, by outcome:
- **`vpair` PASS:** a second draw at seed 2 (`vpair-s2` against `var-s2`)
  before any wider claim. After it, the few-reads plan.
- **`vpair` Partial:** a host read of its traces: on which of the 54 does
  `Next` lead at place 3, and what outranks it where it does not.
- **`vpair` None:** the cause read above.
- **Either arm, Cost:** a trace of its losses on the panel that costs,
  before any other plan.
- **`vend`:** reported with its cause either way. If it passes, the code
  reading above is wrong, and the place-2 trace of `vend` comes first.

No milestone number changes.

### Result (2026-11-28)

Negatives first:
- **`vend` won back none:** 0, 0 and 0 of 18 on the bar panels. Its count
  equals `var`'s on all fifteen panels. Appending 315 to the 8 variety
  home openings that end in another id does not move place 2. On the 54
  lost rows, place 2 is not read from a place on 39 (9, 15 and 15).
  `var`, traced the same way after the run, gives the same 9, 3 and 3. On
  all 54 both readers leave the reference at place 3, led by a pointer
  naming the id the reply gave. So the step as rows 177 to 179 named it
  (every home opening ends in 315) is the arm that does nothing.
- **Replies change off the bar with no count moving.** `vend`'s replies
  differ from `var`'s on blind s (18 rows), third s (14), blind untold
  (88) and third untold (84). `vpair`'s differ on blind s (18), third s
  (37), third swapped (18) and both untold panels (88 each). Of these,
  only third s moves a count (+1 for `vpair`). Which rows, and why, is not
  read.
- `vpair` is still 6, 2 and 2 short of `ctl` on the bar panels. Those are
  `var`'s lost job rows, and `vpair` does not win them back (other wins
  0). `v315` (row 180) did win them. Neither arm changes q or qs, where
  `ctl` gives 76 and 16 on blind and third q against `var`'s 48 and 8.
- **The arm narrows the variety.** Every `vpair` home opening ends in the
  same two ids as the panels' home openings. On the s panels, 57 home rows
  follow another id. No reader gets them: `ctl` too gives 199 on blind s.
  So the s panels do not show whether `vpair` grounds the value or matches
  the openings.
- One draw, at seed 1, on development panels; no sealed panel was read.
  The place-2 reading uses host traces at control place 3 (`copied[2]`,
  `control_copied[2]`, rule 6's fields). `var`'s trace was added after the
  run, host only. The plan's open disagreement is not read: `var`'s
  control-place-2 trace names place 2 by the token on all 256 home rows,
  yet `copied[2]` is 1 on 9 lost rows of `m2-reply512`.
- Another lab's job shared the GPU for the whole run (9.2 GB at one
  point). Reads waited 60 to 120 s at times, so the kernel times are not a
  clean speed measure.

The verdict by the sheet's bar: **`vpair` PASS; `vend` None.** `vend`'s
cause: the change did not move place 2.

| panel | `ctl` (`var1`) | `var` (read again) | `vend` | `vpair` |
|---|---|---|---|---|
| `m2-reply512` | 512 | 488 | 488 | 506 |
| blind same | 512 | 512 | 512 | 512 |
| blind s | 199 | 199 | 199 | 199 |
| blind swapped, untold | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| blind q, qs | 76, 11 | 48, 7 | 48, 7 | 48, 7 |
| blind stated | 512 | 512 | 512 | 512 |
| third same | 512 | 492 | 492 | 510 |
| third s | 382 | 390 | 390 | 391 |
| third swapped, untold | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| third q, qs | 16, 1 | 8, 1 | 8, 1 | 8, 1 |
| third stated | 512 | 492 | 492 | 510 |

| bar panel | L | `vend` won back, new losses, other wins | `vpair` won back, new losses, other wins | `vpair` count against its bar |
|---|---|---|---|---|
| `m2-reply512` | 18 | 0, 0, 0 | 18, 0, 0 | 506, at least 500 |
| third same | 18 | 0, 0, 0 | 18, 0, 0 | 510, at least 504 |
| third stated | 18 | 0, 0, 0 | 18, 0, 0 | 510, at least 504 |

The 54 lost rows, from host slot traces at control place 3
(`place23.jq`). Each count is per bar panel, out of 18:

| reader | place 2 read from a place | first read slot at place 3 | rows exact |
|---|---|---|---|
| `var` | 9, 3, 3 | a pointer naming the id the reply gave (all 54) | 0 |
| `vend` | 9, 3, 3 | a pointer naming the id the reply gave (all 54) | 0 |
| `vpair` | 18, 18, 18 | `Next`, naming the wanted id (all 54) | 54 |

- Rule 1 (valid run): met for both arms.
- Rule 2 (control first): `var` read again gives `var1`'s reply ids on
  all fifteen panels.
- Rule 3 (cost): met by neither arm. No panel falls under `var`, and the
  four swapped and untold panels stay at 0.
- Rule 4 (PASS): `vpair` meets it. It won back 18, 18 and 18 (at least 12
  each). Its counts are 506, 510 and 510, against at least 500, 504 and
  504. `vend` does not meet it.
- Rule 5 (Partial): `vend` does not meet it; it won back 0 in all, against
  18.
- Rule 6 (None): `vend`. Place 2 is not read from a place on 39 of the 54,
  more than half, so the change did not move place 2. On `m2-reply512`
  alone it is exactly half (9 of 18). This closes the configuration
  `vend`, not the mechanism.

All ten guesses held:
- guess 4: 0 won back on each bar panel, and place 2 not read from a place
  on 39 of 54;
- guess 6: `vpair` reads place 2 from a place, and leads with `Next`, on
  all 54;
- guesses 8 and 9: 0 new losses and 0 other wins for both arms.

Instrument (guesses 1 to 3):
- `PINS OK inputs`; `RECIPE OK base` and `var`; `PINS OK grammar` for
  both arms; both grammar checks `ok`; `FIXTURES OK`; `STREAMS OK` for
  both arms.
- The inserted ids are exactly the plan's, with no other change and none
  in a reply:
  - `vend`: 8,921 of 315;
  - `vpair`: 16,740 of 2097 and 8,921 of 315;
  - mask ones 229,507 in all three streams.
- 315 stands in 22,113 places in `var`'s stream and 31,034 in each arm's.
  2097 stands in 21,116 (`var`, `vend`) and 37,856 (`vpair`).
- `vend`:
  - host save exit 0: reader ec8e5748da97, 34,679 forms, 1,568,108 held
    rows;
  - GPU train exit 0, with `equal`, host is file, GPU is file, same on a
    second run and control differs all true;
  - kernel 460,980 ms; host train 17,324 ms.
- `vpair`:
  - host save exit 0: reader d5c33ee249ea, 34,910 forms, 1,547,835 held
    rows;
  - GPU train exit 0, with the same five flags true;
  - kernel 434,278 ms; host train 16,641 ms.
- Stream tokens over kernel time, on a shared GPU: `vend` 1,694,255 in
  461.0 s (about 3,675 tokens/s); `vpair` 1,710,995 in 434.3 s (about
  3,940 tokens/s).
- All 45 reads `equal`; `ok` true on all six `won` lines; the six slot
  traces exit 0. The run went from 07:08:56Z to 08:07:42Z.
- Run folder `runs/c447/vhome`: `inputs.sha256` 70a0d248ffa5…,
  `outputs.sha256` 42fa399dd26d…. Post-hoc folder `runs/c447/vhome-post`
  (`place23.jq`, `var`'s three traces, the reply diffs): `outputs.sha256`
  12f1eb9592a5….

What this says, scoped. In the variety TRAIN at seed 1, giving every home
opening the base openings' last two ids (2097, then 315) won back all 54
lost home rows on the three bar panels, at no cost. On all 54, place 2 is
now read from a place and `Next` leads at place 3, as `ctl` reads. 315
appended alone changed none of it. So the place-2 pointer needs the pair as
its anchor; 315 on its own is not enough. This was one draw, on
development panels, with home openings narrowed to the panels' own ending.
It does not say the same holds at another seed or on home openings that end
in another id.

Next (the sheet's PASS unlock): `vpair-s2` against `var-s2`, a second draw
at seed 2, before any wider claim; after it, the few-reads plan. `vend` is
reported with its cause above.

No milestone number changes.
