# Prep sheet: the 315 arm at a second TRAIN draw (seed 2), named reader `n2rf1`, trained and read on wick's 4090 (m2-train-grounded-replies, claude-447, 27 Nov 2026)

Lab: claude. Machine: wick, Casey's own RTX 4090, bare metal. No rental. Milestone: M2 (#2030). Casey's words in chat: "Plan seed 2 draw", in answer to "Plan a second draw of the 315 stream at seed 2 before any wider claim?" (the other choice was "Trace new losses"). The plan, guesses and rules are in [NATIVE-CHECK.md](../../loop/tasks/m2-train-grounded-replies/claude-447/NATIVE-CHECK.md), section "The 315 arm at seed 2".

## The question

Notebook row 180: `v315`, `n2rf1` trained on the variety TRAIN with 21 more value-pool entries of 315, won back every lost home row on the three bar panels at seed 1. That is 18 of 18 on each of `m2-reply512`, third same and third stated. It cost nothing on the other development panels.
- That was one draw.
- `var`'s cost itself (row 176) is also one draw.

So, at a second draw (seed 2) of both streams:
- Does the variety TRAIN lose the same home rows again?
- Does the 315 TRAIN win them back again, at no cost?

The two seed-2 readers are compared with each other: `v315-s2` against `var-s2`. They are drawn from the same seed, so they share one case skeleton (below).

What this sheet does not claim, whatever the result:

- **No milestone number moves.**
  - Every panel read here is a development panel, read many times by this unit's readers.
  - `m2-fresh256`, `m2-fresh256b` and `m2-fresh256c` are spent and are not read.
- **The rate stays tuned to the bar panels.** It is the same 315 grammar as row 180: 21 of 2,464 pool places, set from the bar panels' share of 315. This sheet tests a second draw, not a second rate.
- **Two draws, not a spread.** Seeds 1 and 2 are two points. No interval is claimed.
- **No no-memory control.** The reader is memory. The comparison is reader against reader with the same binary and choices; at one seed, the grammar's pool is the only change. On the panels with values exchanged (`swapped`) and with the asked statement left out (`untold`), any exact reply is wrong, so they are the controls.
- **Only `n2rf1`, in order.** The order-free and carry readers are not covered.

## Base artifact

No model file is loaded as a starting point. Two readers (`var-s2`, `v315-s2`) are counted from TRAIN streams in this run. `v315`'s file is read again, not retrained. The pins:

| | sha256 |
|---|---|
| `runs/conj/bin/conjunction-probe-v106` | `5676c369c6e2d9317e850c694701539b430a0c329714ba738ac8fe32960a5c4e` |
| `runs/conj/bin/conjunction-probe-v117` (slot traces only) | `824358bc602b2b81c98b86967a95c2a7a75cf67ca2465b84376e024a57afbef7` |
| `data/seed1-trunk-key.json` | `05df76adf8827f0861af6fb47df6f59dce12c77aac4b0166888f776c755af6c4` |
| `data/m2fmt/m2-grammar.json` (base grammar) | `90429301dccbf2e1b9c1594fb9869c7b285e61f137beffe6008392e5a4ba32c4` |
| `data/m2fmt-s2/tokens.u16` (base stream, seed 2) | `c5ecf61ce3f4a1c5b63768648bb361295d6d29b02bba28c3eb036d21bf47b9b6` |
| `data/m2fmt-s2/response_mask.u8` | `225bd338e019981fcfa52d2194790f94eb2f95a062ef55e00e9b5387e4a291dd` |
| `runs/c447/var1/var-grammar.json` (the variety grammar) | `a7825f4e3490d7727d7bc2e0e1472ce624d6e9bc90155571ef29ddc8f996f424` |
| `runs/c447/v315/v315-grammar.json` (the 315 grammar) | `fba07bc0c35b6a79ebc73066e67761365ab15a6e12a4a0af39bee3420e1d7d37` |
| `runs/c447/v315/v315.uorrdr` (`v315`, seed 1) | `57931a9fb20b60ffcd78cf9b567b3c48b2011179cf2b27bd4d8cf7e3854c151f` |
| `runs/c447/seed2/n2rf1.uorrdr` (the seed-2 base reader) | `87d0f929e5ecf4b6d5ae2624256a92790747a414da9b72e91ebc5b1890f344c3` |
| its read of `m2-reply512` | `1ce193efe263808f91c0067529e3f72fa35a63f1ea24df0ab624e2bd43f3c13a` |
| its read of third same | `7ac22d1f6b066c4726015b4a16645d7629218364a663130a4598dfb571f29edd` |
| its read of third stated | `fe9c19fc47c27ffaffec4de64d699489c2d0575698e2ec439b46b8b1fd257195` |
| `runs/c447/v315/won.jq` | `0b35a4915b9ee43ffd71a1e91cd8ba7bda7a4f0b4c9a7ff062d230d07a1bab45` |
| `pins.sha256` (68 rows) | `0832187c85243b6870fe7dc65736ba599544fb2d0b1977761d6d25a8fadae2fb` |
| run script `v315s2-run.sh` | `365e32a4ac63a59aa1433a9d5e6f862b81c990fce3d25a13eb05725de101535d` |

`pins.sha256` lists every row above. It also lists:
- the base, variety and 315 streams at seed 1;
- `v315`'s fifteen reads and its three `won` lines;
- `var1`'s three `var` and three `ctl` reads of the bar panels;
- the fifteen panels and the eight fixture files.

Its 39 paths shared with row 180's pins have the same sha256.

**Reader choices** (both readers, as `var` and `v315`):
- vocabulary 4096, window 192, reply limit 48, BOS 0, EOS 1, 8 slots;
- no suffix orders, `1`, no token codes, pair stand, open forms;
- host `precise,across,named,replyfirst1`, GPU `inorder,named,replyfirst1`;
- keyed `frame+frame/hwarq` by the trunk key.

**Code.** No build and no source change. The reader's native state, shared operator path and replay oracle are those of the unit's NATIVE-SPACE.md. The oracle here: the GPU-trained bytes equal the host's, and each GPU read equals the host replay.

## Data split

- **TRAIN `var-s2`.** 20,000 cases, seed 2, drawn by `conjunction-probe m2-format` from the variety grammar with an empty case list, into `data/m2fmt-var-s2`.
- **TRAIN `v315-s2`.** The same, from the 315 grammar, into `data/m2fmt-v315-s2`.
- **The draw is known before the run.** Both streams were drawn once by v106 in a wick temp folder outside the run folder, then removed:
  - the two masks are the same, byte for byte (`707b18684a6e…`), with 1,685,687 tokens each;
  - 387,852 token places differ, all value ids, and 3,288 of them are now 315;
  - 315 holds 22,155 places in `var-s2`'s stream and 25,443 in `v315-s2`'s;
  - tokens sha256 `ee405f004371…` (`var-s2`) and `a265175c8762…` (`v315-s2`).
  The run draws both again. Their sha256 must equal these, or the run stops (step 4).
- **Why the two seed-2 streams share a skeleton.** Each `below` call in `m2_format` takes the next word of one splitmix64 sequence, whatever its bound. The number of calls a case makes does not depend on the pool. So at one seed, each case's value lengths, openings, order of told turns, asked role and question come out the same from both grammars. Only the value ids differ: the same word taken mod 2,464 instead of mod 2,443.
- **Seed 2 against seed 1.** Different seeds draw different skeletons. `var-s2`'s stream is not `var`'s (1,685,687 tokens against 1,685,334). So a seed-2 reader against a seed-1 reader is reported only.
- **The lost rows.** On each bar panel, `won.jq` counts a home row as lost when it starts with the home reply opening, `var-s2` is not exact on it, and the seed-2 base reader (`runs/c447/seed2/n2rf1`, notebook row 134) is exact. That reader answers all 512 of each bar panel.
  - Checked through pipes before this sheet: with it as the control, `var1`'s `var` gives the same 18, 18 and 18 lost home rows as with `var1`'s `ctl`.
- **Panels.** The fifteen of `var1`:
  - `m2-reply512`;
  - blind and third, each same, s, swapped, untold, q and qs;
  - `runs/c447/stated1/{blind,third}.swapped.stated.json`.
- **Bar panels.** `m2-reply512`, third same and third stated.
- Nothing of the D87 corpus is read. No sealed panel is read.

## Steps

One script on wick, `runs/c447/v315s2/v315s2-run.sh`. The laptop copy, not committed, is `local/c443/r122/v315s2-run.sh`. It runs in the new folder `runs/c447/v315s2`. It refuses an existing `inputs.sha256`, `data/m2fmt-var-s2` or `data/m2fmt-v315-s2`. It prints the UTC time at the start of each phase.

1. **Pins.** Hash every file `pins.sha256` lists. `sha256sum -c pins.sha256` must print `PINS OK inputs`, or the run stops. A GPU reading that is not a number stops the run, and every stop also prints on stderr.
2. **Recipe.** `m2-format` with no cases, 20,000 cases. Each of these must make the stored stream's tokens and mask again, byte for byte, or the run stops:
   - the base grammar at seed 1 makes `data/m2fmt` (`RECIPE OK base1`);
   - the base grammar at seed 2 makes `data/m2fmt-s2` (`RECIPE OK base2`);
   - the variety grammar at seed 1 makes `data/m2fmt-var` (`RECIPE OK var1`);
   - the 315 grammar at seed 1 makes `data/m2fmt-v315` (`RECIPE OK v3151`).
3. **The counting program.** Row 180's `won.jq`, unchanged. Each of these holds, or the run stops; `FIXTURES OK` follows:
   - it gives the hand-built rows' outputs byte for byte, including the set that must give `ok` false;
   - on `var1`'s reads of each bar panel it gives the known answers. With `var` as the arm: 18 lost home rows, 0 won back, 0 new losses, 0 other wins. With `ctl` as the arm: every lost row won back, 0 new losses;
   - on `v315`'s reads it gives row 180's three `won` lines again, byte for byte. Checked through pipes before this sheet.
4. **Streams.** `m2-format` of the variety grammar and of the 315 grammar, no cases, 20,000 cases, seed 2, into `data/m2fmt-var-s2` and `data/m2fmt-v315-s2`. Hash them.
   - Both tokens files and both masks must have the temp draw's sha256 (`STREAMS OK`), or the run stops.
   - Printed only: 315's count in each stream, and the token places where they differ, with how many of those are now 315. The 64-byte UORT header is skipped.
5. **Control first.** `reader-gpu` of `v315`'s file on the fifteen panels. Each read's reply ids are compared with row 180's read of the same panel (`same_replies_as_v315`).
   - A read that exits non-zero or gives `equal` false is logged and does not stop the run. The Bar's valid run then fails on the printed line.
   - Replies that differ from row 180's do not fail the valid run. They are the control-first finding, reported first (Bar).
6. **The two seed-2 readers**, `var-s2` first, then `v315-s2`, each as `var1-run.sh` trains `var`:
   - `reader-save` on the host;
   - `reader-gpu-train` against that file. It exits with an error unless every form, held row, slot and pair row equals the host's.
   - `reader-gpu` of the GPU-written file on the fifteen panels. Each read exits with an error unless `equal`. A failed read is logged, as in step 5.
   - If either train does not exit 0, the run stops and nothing more is trained or read. Without `var-s2` there is no comparison.
   - The run waits while another job holds more than 6 GB of the GPU.
7. **Rows won back.** `won.jq` on each bar panel:
   - **`won2` (the bar).** `v315-s2`'s read, against `var-s2`'s read and the seed-2 base reader's;
   - **`won1` (reported only).** `v315-s2`'s read, against `var1`'s `var` and `ctl` reads: seed 1's 54 lost rows;
   - **`varon1` (reported only).** `var-s2`'s read, against `var1`'s `var` and `ctl` reads: which of seed 1's lost rows `var-s2` gets right.
   - Each line holds the exact counts, recomputed from the reply ids and checked against the printed counts. It gives the lost home rows, won back, new losses and other wins, and the row numbers of the lost and won-back rows.
8. **Slot traces.** `conjunction-probe-v117 slot-trace` of both seed-2 files on the three bar panels (limit 48, control place 3), saved only.
9. Hash every output. Record the counts in NATIVE-CHECK.md and the notebook.

## Bar (pre-registered)

**A valid run** shows all of these:
- `PINS OK inputs`, the four `RECIPE OK` lines, `FIXTURES OK` and `STREAMS OK`;
- both host saves exiting 0;
- both GPU trains exiting 0, with `equal`, `host_trained_bytes_are_the_file`, `gpu_reader_bytes_are_the_file` and `gpu_reader_bytes_are_the_same_on_a_second_run` all true;
- all 45 reads exiting 0 with `equal` true;
- `ok` true on all nine `won` lines.

The script stops on its own only where the binary exits with an error. A train that exits 0 with a parity flag false, or a read that exits non-zero, is caught by reading the printed lines. They are read in full before any count is used.

**Not a count.** These are Not PASS:
- A parity failure: GPU-trained bytes, or a GPU read, that is not the host's. It is a finding for the finite kernel tests, not a count, and it is not run again under this sheet.
- An instrument stop gives no count: a crash, a refused folder, a pin, a recipe, a fixture, a stream sha256, or the 12-hour wait.

The counts are `gpu_count.exact` of 512. On each bar panel, L is `won2`'s `home_lost` (the lost home rows of `var-s2`), and "won back" is `won2`'s `won`. A bar panel **counts** when L is at least 6.

- **Control first.** `v315` read again should give row 180's reply ids on all fifteen panels, and so row 180's counts:
  - `m2-reply512` 512;
  - blind same 512, s 199, q 48, qs 7, stated 512;
  - third same 511, s 390, q 8, qs 1, stated 511;
  - 0 on the four swapped and untold panels.
  - A difference is reported first, as a finding of the binary or the script.
- **No test.** No bar panel counts. Then the seed-2 variety draw does not lose these rows, and this run cannot test the 315 change. That is a finding about `var`'s cost (one draw), reported before any other count. It is not a result for 315.
- **Cost.** It outranks any gain. It is Not PASS, and it is reported before any gain. Either of:
  - `v315-s2` more than 16 under `var-s2` on any of `m2-reply512`, blind same, blind s, blind stated, third same, third s and third stated;
  - `v315-s2` above 0 on any swapped or untold panel.
- **PASS** needs all of:
  - no cost;
  - at least one bar panel counts;
  - on each bar panel that counts, won back at least ⌈2L/3⌉, and `v315-s2`'s count at least `var-s2`'s plus ⌈2L/3⌉.
- **Partial.** Neither No test, Cost nor PASS. Won back, summed over the bar panels that count, is at least ⌈ΣL/3⌉.
- **None.** Otherwise.
- **Order.** No test, Cost, PASS, Partial and None are read in that order, and the first that holds is the outcome. Cost and PASS can both hold only when no bar panel counts, and then No test is the outcome.
- **The cause of a None** (L-007). The saved traces are read on the host afterwards.
  - If the narrow reply-anchored pointer (back 128, ahead 1, not wide) still holds no wrong read in the row answering place 3 on more than half of the lost rows, the change did not reach those rows at this draw. That is a finding of the draw, not of the mechanism.
  - Otherwise the TRAIN change reached them and did not win them back, at this draw.
- **No bar of their own.** These are reported only:
  - `var-s2` against the seed-2 base reader and against `var`;
  - `won1` and `varon1`;
  - `v315-s2` against `v315`;
  - the q and qs counts, new losses and other wins;
  - the 315 counts and the slot traces.

What a PASS here says, joined to row 180: on two draws of the 315 stream, at seeds 1 and 2, `v315` wins back the variety reader's lost home rows at no cost, on development panels, at the rate tuned to them.

## Minimum test power

- **Items.** Each panel holds 512 prompts in 32 bases of 16, so it is closer to 32 independent items than to 512.
- **The rows the bar reads.** At seed 1 the lost home rows were 18 a bar panel, 54 in all.
  - Rows 177 and 178 tie them to the panels: they are exactly the home rows where 315 stands again after the asked opening.
  - The variety grammar is unchanged at seed 2, so about 18 a panel is expected again. That is not known before the run.
  - With L = 18, PASS asks 12 won back on each panel that counts.
  - With L under 6 on every bar panel, there is no test (No test, above).
- **Spread seen.** `n2rf1` on the base grammar gave the same counts on TRAIN seeds 1 and 2 on `m2-reply512`, third same and the stated panels (512 each). Elsewhere, blind q moved from 76 to 60 and blind qs from 11 to 9; third s (382) and third q (16) held. `won.jq` names the rows, so a gain that is churn shows as other wins and new losses beside it.
- **No power** on a third draw, on another rate, on the sealed panels, or on the order-free and carry readers.

## Cost

- **Host.** Six `m2-format` draws (seconds each). Two host saves; row 180's took 11 minutes, together with the reads before it. The counting programs, and six slot traces of under a second each.
- **GPU.**
  - Two `reader-gpu-train` commands. Each trains `n2rf1` on the GPU three times: the file, a second run and a control. Row 180's took 555 s of kernel time and 28 minutes of wall time.
  - Forty-five reads of seconds each.
- **Total.** About 90 minutes of the shared 4090 (row 180's one-train run took 45 minutes), plus any wait for another job. $0, no rental. The run waits while another job holds more than 6 GB of the 24 GB card.

## Stop rule

One pass of steps 1 to 9. A tooling stop gives no count. It may be repaired, and the whole script run again in new folders (`runs/c447/v315s2b`, `data/m2fmt-var-s2b`, `data/m2fmt-v315-s2b`). Every run and its outcome is recorded, and no run writes into an earlier run's folder. A change to the grammar, the seed, the reader, the panels or the bar needs a new sheet.

What each outcome unlocks:
- **PASS.** The 315 result is held over two draws, scoped as above. Next:
  - a sheet for the other step of row 179, home openings that do not all end in 315, as its own arm against `var`;
  - a host trace read of the new losses on both draws.
- **No test.** A host read of `var-s2`'s replies on the bar panels against row 177's rule (315 standing again after the asked opening). No train.
- **Partial.** A host read of both seed-2 readers' saved traces: which lost rows' answering row ranks `Copy` or the wide pointer first, and with what counts. No train.
- **None.** The cause read above, from the saved traces. No train.
- **Cost.** A trace of `v315-s2`'s new losses against their answering row's first slot, before any other plan.

Fitness read. Read 1 was by a fresh-context reader that is not the author (same lab). It read:
- the sheet, the script, its pins and `won.jq`;
- the source of `m2_format`;
- the earlier run scripts, for argument orders.

On wick, read-only and through pipes only, it read the staged folder, the pins and the earlier outputs.

Verdict: FIT WITH NOTES, no blocker.

What it confirmed:
- All 68 pins match on wick. The laptop and wick copies of the script and pins match each other and the table above.
- The staged folder holds only the staged files, and neither output stream exists.
- Through pipes, `won.jq` gives row 180's three `won` lines again, byte for byte.
- Argument orders match `var1-run.sh` and `v315-run.sh`. `panel()` is theirs. `won_line` is called in the right order for `won2`, `won1` and `varon1`.
- Every stop condition is in place, and `free_gpu` runs in the current shell, so a stop inside it ends the script.
- The skeleton claim holds in the source: each case calls `below` the same number of times whatever the pool. The pre-run draw also found one mask.
- The bar can be decided from printed lines, and its thresholds are consistent: with L = 18, PASS needs 12.

Its four notes are written in above:
1. Replies that differ from row 180's are the control-first finding. They do not fail the valid run (step 5).
2. A parity flag or a read failure that does not stop the binary is caught by reading the printed lines first (Bar).
3. `won.jq` takes the variety grammar's home reply opening for all nine lines. The author checked through pipes that the 315 grammar equals the variety grammar but for the pool.
4. No test outranks Cost and PASS (Bar, Order).

The reader left two points unchecked. The author checked both after the read:
- `Draw::below` takes exactly one `next()` word per call, whatever the bound (`conjunction-probe.rs` 168–177).
- `pin-paths.txt` on wick equals the laptop copy.

Not checked by the reader or the author:
- that v106 and v117 match the current source beyond the earlier scripts' use of them;
- the run itself.

Pre-run review (the author, claude). Passed:
- **Chain.** Row 180 passed at seed 1 and named a second draw before any wider claim. The owner chose it. This sheet compares at one seed and keeps row 180's grammar, reader, panels and counting program.
- **Tools and inputs.** Every pin is checked on wick. v106 and v117 are the binaries rows 176 to 180 ran. The output paths are free, and nothing is built.
- **Unlocks.** What each outcome unlocks is written in the Stop rule.
- **Fitness.** Read 1, with its notes written in.
- **Compute.** wick is Casey's own 4090: no rental, no lease and no pod cap. When this was written, another lab's training job held 5.7 GB of the card, 6.4 GB in all. The run waits until use falls to 6 GB, for at most 12 hours. A run that waits that long is an instrument stop, and gives no count.
- No milestone number moves.

No other lab has read this sheet.

TEST FITNESS: FIT - read 1, a fresh-context reader that is not the author (same lab, claude), with notes and no blocker; the notes are written in. No other lab has read this sheet.
