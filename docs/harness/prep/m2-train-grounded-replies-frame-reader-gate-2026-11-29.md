# Prep sheet: the one read of panel `m2-fresh256d` by reader C from its D11 artifact, with its controls, on wick's 4090 (m2-train-grounded-replies, claude-451, 29 Nov 2026)

Lab: claude. Machine: wick, Casey's own RTX 4090, bare metal. No rental. Milestone: M2 (issue #26; #2030 in the old repository). This is the fresh-panel part of gate G1 in [ORDER.md](../../loop/tasks/m2-train-grounded-replies/claude-451/ORDER.md), step 6. This sheet changes no milestone field: a PASS only allows a decision card to be put to the top session.

## The question

C is fixed. On values it has never met, written by an author who was told nothing of it:

- Does the D11 artifact that carries C answer the question asked, complete and correct, on at least `52` of `128` pairs and `104` of `256` rows?
- Do the table control, the frame control, the no-memory control N and the swapped-pair check each stay under `13` of `128` pairs?
- Are the kernel's replies the artifact's own served replies, word for word?

What this sheet does not claim, whatever the result:

- Nothing about reworded questions: the panel uses the registered wording, the wording of TRAIN.
- Nothing about open conversation, a second TRAIN seed, a second trunk seed, or timing.
- No other lab has drawn, read or checked anything here. The author is a fresh-context agent of this lab; it could see the project's standing instructions, and was told to open nothing.

## Base artifact

- **The candidate and every tool**, as fixed in [RESULTS.md](../../loop/tasks/m2-train-grounded-replies/claude-451/RESULTS.md) ("The candidate, fixed before the draw") at commit `a3b2a05e35f1f7845b141af557cf1c047b0f463d`, before the author started. Reader C `afcc43d150b6d28b891797a6daf0f4dc6fe87913e095e44c074eee362bd5a67f`; the artifact `a8d765df33295f8a0bc684b13834a41d8674cb227ca92564b2ae2ee8f5a40799`; N `47e0d8aab830e6670d7ed965b8293401a0a0f08cc850a6bfb30c3ea6926fc761`; `conjunction-probe` `7efb8d6f04d3c54052a498b74c8e62b04c93952e3fb4c298fbe84291c2e6e080`; `question-reader-d11` `dd4fdf488e8b96880287d95c7f023537f34386f4af5d4a485dba68f2aa9fc8c5`; the instrument `080d442bb84a4a6e1196c52bea190201e5e584fe486f5304c09316ac202d7918`; the saved trunk key `05df76adf8827f0861af6fb47df6f59dce12c77aac4b0166888f776c755af6c4`.
- **What C's keys are and what each control turns:** [sheet 1](m2-train-grounded-replies-frame-reader-development-2026-11-29.md), "Base artifact". Nothing of that changes here.
- **The table control and the frame control** are read from C's own `reader-gpu` report (`trunk_keys`), as in sheet 1. **N** is read from its file. **Swapped pairs** is the instrument's `--swap-pairs` on C's report.
- **The instrument's four heuristic replies** (copy the first stated value, copy the last, the other role's value, the best constant reply) are scored by the panel's own audit before any read, and each scores `0` hits on this panel (`copy_first_stated_hits`, `copy_last_stated_hits`, `role_swap_distractor_hits`, `best_constant_reply_hits`).
- On development panels this reader gave `400` of `512` on `m2-reply512` and `120` of `128` pairs on `dev-e`, kernel, host and artifact alike (sheet 1's result, RESULTS.md).

## Data split

- **TRAIN.** M2's stream, seed 1, unchanged since reader A. C and N were trained before the panel existed.
- **The panel `m2-fresh256d`.** The registered construction of `m2-fresh256` (16 blocks, 128 pairs, 256 rows; registered wording) over 34 literals written on wick by a fresh-context author under [DRAW-BRIEF.md](../../loop/tasks/m2-train-grounded-replies/claude-451/fresh-d/DRAW-BRIEF.md), committed before it started. The record of the draw is in RESULTS.md, "The draw of `m2-fresh256d`".
  - Literals SHA-256 `f3d1a3d61d8be4ab425913b48d23c80fd60b541e48d38c310bd70df6a46f065c`; audit `3d6e2a4aa5ef2d70d3bbb43d4b07553cbb67b05af3f66d8a0594af072cc7e04f`; sealed inputs `b89fae09dc69a663c7c30b0e269c442b9a679d364814ff90ed17bb3669d0b6ee`; sealed labels `215df9146f7ad08b1fa59f7512f152a912746751d2046fe2b34dbf93fc89fb3b`; the formatted panel `96e78db019fc3e4f550f53f6b7c3a922628d0d1653295f380c880f66a77717c4`.
  - The audit, numbers only: `256` rows, `128` histories, `16` blocks, `32` ordered banks; `148` words, all different; against the `74` older literals the generator reads from disk, `0` exact overlaps, `0` n-gram overlaps and `0` content-word overlaps; the least edit distance in a stratum is `8`, the generator's own floor; `0` cases outside the reader grammar; `0` leaks of unscored inputs; role and first-position balance both true. Its longest target is `18` tokens, its longest turn `25`, its longest replay `100`; on `dev-e` these were `14`, `21` and `90`.
  - **Limits the author stated.** After its first refusal it chose plainer, everyday words on purpose, since `73` of its first `148` words were already taken. After the generator's one refusal it gave three literals a longer first word. So the draw is blind to the reader, but not to the panels before it. I cannot say which way this moves the count.
- **What I have seen of it.** Hashes, the audit's numbers, the count of words, and lengths: `256` rows; each asked turn `16` to `23` tokens; prompts `61` to `87` tokens and references `7` to `21` (on `dev-e`, `65` to `86` and `9` to `17`). I have not opened the literals, the sealed files, the formatted panel or the author's transcript. I ran `--emit-dir` and `m2-format` on wick and printed their hashes and counts only. No reader has read the panel.
- **Not read.** `m2-fresh256`, `m2-fresh256b`, `m2-fresh256c` (spent). `dev-test.*` is not opened.

## Steps

One script on wick, `~/work/claude/c451/gate-run.sh`, SHA-256 `9e23ceba70c77f84672f7eb928e78342f3fa72812697ba934333e3e14c363c70` (laptop copy `local/c451/gate-run.sh`; the script fitness read 2 read, `91cb5d10ad69…`, is kept beside it on wick). It is started detached from the terminal (`nohup setsid bash gate-run.sh MODE > LOG`), with a watcher that ends on its `done` file or when its process is gone. It prints its own SHA-256 and keeps it in its folder. Each run claims a new folder with one `mkdir` and stops if the folder exists; a folder suffix is lower-case letters and digits only.

- **Rehearsal** (`gate-run.sh rehearse`, folder `runs/gate0`): every step below on the development panel `dev-e`, which sheet 1 already read. It tests the script, not the reader. It writes the file `rehearsal-ok` only if bar (a) holds.
- **The gate** (`gate-run.sh gate`, folder `runs/gate1`). The script refuses to start it unless a rehearsal by the same script bytes left `rehearsal-ok`.
  1. **Pins.** Eleven files by SHA-256: three binaries, the key, N, the artifact, the literals, the audit, the sealed inputs, the sealed labels, the formatted panel. One difference stops the run.
  2. **Host, no reply made.** The reader and the trunk tables are cut from the artifact file as in sheet 1; the reader must be C's bytes and the tables the saved key's. The panel must hold 256 rows and no asked turn under 16 tokens.
  3. **The reads.** The script takes the labs' GPU lock. Under the lock it looks for the mark `panel-read` in any `runs/gate1*` folder and stops if there is one. It requires no compute process but the owner's server and `8,000` MiB free, and stops with the panel unread if the card is busy. Then it writes the mark, and stops if the mark is not on disk. After the mark: the artifact's host-served words (`question-reader-d11 words`); `reader-gpu` for C on the reader and tables of step 2; `reader-gpu` for N on its file. Before each kernel command the card is checked again; a busy card is waited out under the lock, a look every 30 s for up to 60 minutes, and the command is not run beside another job. From the mark on the free-memory bar is `4,000` MiB, the measured need (`2,530` MiB at sheet 1's peak) and a margin: the panel is spent by then, and the higher bar could only lose the read. From the mark on, a lost terminal does not end the run.
  4. **Grades**, host, by the registered instrument: C, C with pairs swapped, the two controls' replies taken from C's report, and N. A report that does not hold 256 replies is not graded.
  5. **The bar**, worked out from the files into `bar.json`: every line of (b), (c) and (d) below as true or false, and the numbers. A file that is missing or malformed reads as null, and every line that needs it is then false.

**From the mark `panel-read` in the gate mode the panel is spent** for this reader line, whatever happens next.

## Bar (pre-registered)

The bar is read from `bar.json` and the files it names, not from the lines the script prints.

PASS, all of:

- **(a) Rehearsal.** On `dev-e` the script's `bar.json` says PASS with sheet 1's numbers: C `248` exact, graded `120` pairs and `248` rows; table control `0` pairs and `0` rows; frame control `0` pairs and `64` rows; N `0` and `0`; swapped `0` and `0`. And the bar check can fail: read again with the frame control's grade handed in as C's and C's as the frame control's, it says (c) and (d) do not hold; read again with a wrong SHA-256 for C, it says (b), (c) and (d) do not hold.
- **(b) The read is the artifact's.** All 22 lines of `bar.json`'s `b`:
  - For C's report: `equal` true; `256` prompts, none stopped at the ladder, every one replied to by the kernel; `0` prompts whose words or reply ids differ from the host's; the report's reader is C and its panel the pinned one.
  - Against the artifact's served read: the host's words and the kernel's words hash to the artifact's served words; the host's and the kernel's reply ids hash to the artifact's served reply ids; the artifact read names the pinned file, C and the pinned panel; its forced steps differ on `0`; its exact count is the kernel's and the host's.
  - `trunk_keys` as sheet 1's bar (b) writes it, with `5` tables turned; each control's words differ from C's on at least one prompt (`control_prompts_differ_…` above `0`), so a control that changed nothing cannot hold.
  - For N: `equal` true, `256` prompts, the report's reader is N and its panel the pinned one.
  - Every one of the five grades names the pinned literals, inputs, labels and panel.
- **(c) C, graded.** In C's grade file: `.grade.pairs_both_complete_distinct` at `52` or more of `.grade.pairs` `128`, `.grade.complete` at `104` or more, and the instrument's `bar_met` true. All three must agree. If they do not, (c) is not met and the disagreement is reported as an instrument fault, not as a negative for the configuration: this line governs over the outcome list below. `bar.json` shows the two sides apart, as `c_counts_met` and `c_bar_met`, and `c_instrument_fault` true when they differ.
- **(d) Each under `13` of `128` pairs.** `.grade.pairs_both_complete_distinct` under `13`, in a grade file that exists, names the pinned files and the right reader: the table control, the frame control, N, and C with pairs swapped (its file must say `pairs_swapped` true). A control with no grade file does not hold. The audit's four heuristic replies, read from the pinned audit: each under `13` hits.

A control's rows are reported and decide nothing: G1 registers no rows number for a control. An all-empty control reply is still a control result, the weaker kind, and `bar.json`'s numbers show it.

The other part of G1, `256` or more of `512` on `m2-reply512` from the same artifact by the same kernel, was measured in sheet 1: `400`.

Written before the read:

- **C.** I cannot guess it well. C loses every row of a literal that holds a token whose frame its stop row's key shares: one literal of 34 on `dev-e` (`8` rows of `256`), and `112` rows of `512` on `m2-reply512`. This panel's targets run longer than `dev-e`'s (`18` tokens against `14`), which gives more tokens that can hit that key. My guess: `200` to `256` rows and `77` to `128` pairs.
- **Table control:** `0` pairs, `0` rows. **N:** `0` and `0`. **Swapped:** `0` pairs.
- **Frame control:** `0` pairs; `48` to `80` rows, as the ladder alone answers one question of each pair.

Outcomes other than PASS. Each is a result; none changes M2:

- **(a) fails:** the script is wrong. The gate mode cannot start. The script is repaired, its new SHA-256 written here, and the rehearsal run again in a new folder; the bar and the panel do not change. The panel is not spent.
- **(c) fails with (b) and (d) holding, the counts under the bar (`c_counts_met` false, no instrument fault):** a negative for this configuration on new values. No card. The lost rows are read by cause, without a second read.
- **(c) fails on an instrument fault (`c_instrument_fault` true):** no verdict on the configuration from this read. The grader's disagreement with its own counts is traced on the saved grade file; the panel is spent all the same.
- **(b) fails:** the kernel, the host and the artifact do not agree on new values, or a report is not what the sheet says. No count is claimed for the artifact. The difference is traced on development panels.
- **(d), the frame control at `13` pairs or more:** G1 is not passed as written. The card is not put forward; what the reader does without the form's frame is reported.
- **(d), N at `13` pairs or more:** no memory claim (L-010). G1 is not passed.
- **(d), the table control or the swapped pairs at `13` or more:** the control or the grader is not what I think it is. G1 is not passed.
- **A stop, crash or refusal after the mark `panel-read`:** no result for the read concerned. For C that is `0` pairs and `0` rows against bar (c). For a control it is no control, so bar (d) is not met for it. It is recorded as an instrument stop beside any count that was produced.

## Minimum test power

- (b) is exact: raw `u32` words and reply ids by hash, prompt for prompt. One difference fails.
- (c) and (d): 128 pairs in 16 blocks. The panel's own measurement puts the cluster-adjusted standard error at the bar at `4.32` pairs; the bar of `52` stands 9 standard errors above the control threshold of `13`.
- One draw and one read. **No power** on reworded questions, on a second TRAIN or trunk seed, or on timing. A PASS is a count on this draw.

## Cost

- **Host.** Seconds: one table extract, one served-word read, five grades, in each mode.
- **GPU.** Two `reader-gpu` commands in each mode. In sheet 1 the sixteen reads and two trainings took under 8 minutes and peaked at `2,530` MiB. Under 5 minutes of the shared 4090, `$0`, no rental, no lease. If the card turns busy after the mark, the run holds the labs' lock for up to 60 more minutes a kernel command.

## Stop rule

One read. From the mark `panel-read` in the gate mode there is no repeat: a stop there or later is the result, and no sheet reads `m2-fresh256d` again with this reader line, with or without a repair. A change to the reader after this read is judged on a newly drawn panel. The script enforces it twice: before it makes its folder, and again under the lock just before it writes the mark, so a second run that waited on the lock cannot read.

Before the mark the panel is not spent. Steps 1 and 2 and the rehearsal may be repaired and repeated without changing source, readers, the panel or the bar; a repeat takes a new folder (`gate-run.sh gate b` writes `runs/gate1-b`) and is recorded here. A busy card before the mark stops the run with the panel unread.

What each outcome unlocks:

- **PASS.** The decision card: the final text of `claude-447`'s draft with this unit's numbers, a fresh-context decision review, then the top session's approval. Until it is approved no field of `milestones.json` changes.
- **Any other outcome:** the REPORT states it against the M2 headline, which stays as it is, and names the next configuration. A further fresh read needs a new panel.

## Fitness reads

**Read 1** (fresh-context reader, not the author, at `bd3a582bfbeb`; script `4de8816909bd…`): NOT FIT. Two blockers:

1. The one-read rule was not fully enforced. The mark was looked for before the lock and written after a wait of up to 60 minutes, so a second `gate` started meanwhile would pass the look and read the panel after the first. A mark that failed to write was not noticed.
2. After the mark, a card that had turned busy made the script skip a read at the first look, spending the panel for nothing.

Six notes: a lost terminal could end the run after the mark, and the sheet did not say how the script is started; the bar did not name the grade fields, nor what happens if `bar_met` disagrees with the counts; the output did not show which script ran; "gate only after the rehearsal" was left to the operator; bar (b)'s checks sat at the end of a printed line cut at a length; the audit was not pinned, and no line ruled out a control that did nothing.

What changed after read 1, all in the script (new SHA-256 above) and stated in this sheet:

- The mark is looked for again under the lock, just before it is written; the run stops if the mark is not on disk.
- After the mark a busy card is waited out under the lock, up to 60 minutes a kernel command.
- From the mark on the script ignores a lost terminal; the sheet says how it is started.
- The bar names its fields, and `bar_met` must agree with both counts.
- The script prints and keeps its own SHA-256.
- The gate mode refuses to start without `rehearsal-ok` from the same script bytes. The rehearsal's folder and numbers are also recorded below before the gate runs.
- The bar is worked out from the files into `bar.json`, not read from a printed line; the rehearsal shows that check failing twice when it should.
- The audit is the eleventh pin. Each control must have changed at least one prompt's read. An all-empty control reply stays a result; requiring a non-empty one would fail the gate on what `claude-447` saw a turned table do.

The bar step was tried on wick, host only, against the files sheet 1 wrote for `dev-e`: PASS with sheet 1's numbers, and both wrong readings said not PASS. The trial read no panel and used no GPU.

**Read 2** (another fresh-context reader, not the author, at `5773834eca51`; script `91cb5d10ad69…`): FIT, no blocker. It traced every path to the first reply and found each read after the mark; a second `gate` that waits on the lock finds the mark and stops; the mark's write is checked. Every false-pass input it tried in step 5 read false. It ran nothing. Six notes, all written into the script after the read:

1. Two runs started together could share one folder: the folder was looked for and then made with `mkdir -p`. The loser could rewrite the reader and tables under the winner's kernel and write `done` early. It could not make a second read. Now the folder is claimed by one `mkdir` with no `-p`.
2. A `bar_met` that disagrees with the counts was filed two ways, and `bar.json` did not show it. Now `bar.json` holds `c_counts_met`, `c_bar_met` and `c_instrument_fault`; bar (c) says its line governs, and the outcome list has a line for the fault.
3. A folder suffix holding `/` would put the mark where the look for it does not reach. Now a suffix is lower-case letters and digits only.
4. After the mark the free-memory bar of `8,000` MiB stood far above the need, so a model loaded by the owner's server could make the read wait 60 minutes and then be lost. Now the bar from the mark on is `4,000` MiB. **This is the one change that loosens a check**, and only after the mark; the reader asked for it. Before the mark the bar is still `8,000`.
5. Some early exits left no `done`. Now every exit after the folder is claimed leaves `done`, and the watcher also ends when the process is gone. The script stops if it cannot hash itself.
6. A string in a control's differing-prompt count would have read as above `0`. Now it must be a number. And the script's own bytes are checked by me, not by the script: the wick and laptop copies both hash to the SHA-256 in "Steps" when this is written.

The changed script has had no third read. What stands in for one: the gate mode refuses to run unless a rehearsal by these exact bytes has passed, and the repaired grade and bar steps were tried again on wick, host only, on sheet 1's `dev-e` files (PASS with sheet 1's numbers; both wrong readings not PASS; the three refusals leave no folder). What read 2 did not do, by its own word: run or hash anything.

## Pre-run review (the author, claude, 30 Nov 2026 UTC)

Passed:

- **Chain.** M2's headline is complete correct replies on one accepted saved model; today that is reader A, keyed by token id, and its record says the trunk takes no part in the read. `claude-447` closed before its gate G1. This sheet is ORDER step 6 of `claude-451`: the one read of a new fresh draw by the candidate fixed at `a3b2a05e35f1`, with the frame control, the table control, the no-memory control and the swapped pairs. Sheet 1 measured the other half of G1 (`400` of `512` on `m2-reply512`) and showed the kernel, the host and the artifact agree on eight development panels. L-007, L-009 and L-010 are the lessons it answers to: the reads are compared word for word and id for id before a count is believed; the reader is cut from the artifact's own bytes; the no-memory control is a trained reader.
- **Tools and inputs.** Three binaries, the key, N, the artifact, the literals, the audit, the sealed inputs, the sealed labels and the formatted panel are on wick and pinned in the script; each pin was checked when written and the script checks all eleven again in both modes. The discrete suite passed at this source with real nvcc (`613` passed, `0` failed). Nothing is built in the run.
- **Unlocks.** Written under the bar and the stop rule: a PASS unlocks the decision card and its review; any other outcome is reported against the headline, which stays.
- **Fitness.** Read 2, with its six notes written in.
- **Compute.** wick is Casey's own 4090: no rental, no lease, no pod. The run holds the labs' lock for its kernel commands and runs none of them beside a compute process other than the owner's own server. It needs `8,000` MiB free to start and `4,000` from the mark on. `14,766` MiB were free when this was written, the owner's server alone on the card.
- **The seal.** I have not opened the literals, the sealed files, the formatted panel or the draw author's transcript. The script prints counts and hashes, never a prompt or a reply's words; the replies stay in the report files on wick.
- No milestone field moves in this sheet. A PASS puts a card to the top session; it does not write `milestones.json`.

## Rehearsal, bar (a) (30 Nov 2026 UTC, `runs/gate0`)

Run once, after the commit that made this sheet FIT (`a17e37d6f4e6`), by script `9e23ceba70c7…`; written here before the gate mode is started. Read from `bar.json` and its two wrong readings, not from the log.

- **(a) holds.** `bar.json`: `pass` true, all 22 lines of `b` true, `c` true (`c_counts_met` and `c_bar_met` true, no instrument fault), every line of `d` true. Numbers as sheet 1's on `dev-e`: C `248` exact, `120` pairs, `248` rows; table control `0` and `0` (`256` prompts differ); frame control `0` pairs and `64` rows (`256` differ); N `0` and `0`, the first id right on `256`; swapped `0` and `0`; the four heuristic replies `0` hits each.
- **The bar check fails when it should.** With the frame control's grade handed in as C's: `pass` false, `c` false, `d.frame_control` false, `b` still holds. With a wrong SHA-256 for C: `pass` false, `c` false, and in `b` the two reader lines false (`c_reader_is_c`, `artifact_reader_is_c`).
- The script wrote `rehearsal-ok` holding its own SHA-256. Eleven pins held. The run's processes peaked at `314` MiB on the card, beside the owner's server.
- Log SHA-256 `680c9fb5e2d27014d59b5d6fdc3da623d884658e1c5f2761236e9c58dff1ad80`; the list of its 17 output files `ff4ed28631ef94160c0643c194486300e954f08f397bb23230466d1cce3450bf`; `bar.json` `b4121196d16766bc6b9bf358237ba1ff021154d1f6f9704d165a75b54b02f193`.

The rehearsal tests the script on a panel sheet 1 already read. It says nothing about the reader on new values.

No other lab has read this sheet.

TEST FITNESS: FIT - read 2, a fresh-context reader that is not the author (same lab, claude), with six notes and no blocker; read 1 was NOT_FIT and its two blockers are fixed above. The script changed after read 2 on that read's notes and has had no third read. No other lab has read this sheet.
