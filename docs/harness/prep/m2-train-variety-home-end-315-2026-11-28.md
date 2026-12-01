# Prep sheet: home openings that end in 315, two TRAIN arms against the variety reader, named reader `n2rf1`, trained and read on wick's 4090 (m2-train-grounded-replies, claude-447, 28 Nov 2026)

Lab: claude. Machine: wick, Casey's own RTX 4090, bare metal. No rental. Milestone: M2 (#2030). Casey's words in chat: "Plan other step", in answer to "Plan the other-step sheet next, as the rule says?" (the other choice was "Plan few-reads read"). The plan, the control-place-2 trace, guesses and rules are in [NATIVE-CHECK.md](../../loop/tasks/m2-train-grounded-replies/claude-447/NATIVE-CHECK.md), section "Home openings that end in 315".

## The question

Rows 177 to 179 traced the variety reader `var`'s cost.
- `var` loses 18 home rows on each of `m2-reply512`, third same and third stated: the rows where the asked opening's last token, 315, stands again later in the prompt.
- On those rows, `var` names place 2 (315) with a token slot. `Next` then names nothing at place 3, and the narrow pointer reads the wrong 315.
- `ctl`, trained on the base grammar, reads place 2 from the asked opening, and `Next` names the value's first id.

Rows 177 to 179 named one step: a variety TRAIN whose home openings all end in 315.
- **Erratum.** Rows 180 to 182 and the seed-2 sheet called it "home openings that do not all end in 315". That names `var`'s problem, not the change.

A host trace at control place 2 (plan, NATIVE-CHECK.md) shows how `ctl` reads place 2. A pointer one ahead, anchored on the home reply opening's middle id 2097, reads the 315 after that id's one earlier stand.
- Both base home openings end in (2097, 315).
- Only 3 of the 18 variety home openings do, with or without an appended 315.

So this sheet trains two arms. Each is one change to `var`'s grammar, drawn at seed 1:
- **`vend`:** every home opening ends in 315, the step as named;
- **`vpair`:** every home opening ends in (2097, 315), as both base openings do.

The question: does either arm read place 2 from the asked opening and win back `var`'s lost home rows, at no cost?

What this sheet does not claim, whatever the result:

- **No milestone number moves.**
  - Every panel read here is a development panel, read many times by this unit's readers.
  - `m2-fresh256`, `m2-fresh256b` and `m2-fresh256c` are spent and are not read.
- **One draw.** Seed 1 only. A PASS asks for a seed-2 draw before any wider claim.
- **The change is aimed at the bar panels' cause.** It was chosen from traces of these panels.
- **No no-memory control.** The reader is memory. The comparison is reader against reader with the same binary and choices; at one seed, the home openings are the only change. On the panels with values exchanged (`swapped`) and with the asked statement left out (`untold`), any exact reply is wrong, so they are the controls.
- **Only `n2rf1`, in order.** The order-free and carry readers are not covered.

## Base artifact

No model file is loaded as a starting point. Two readers (`vend`, `vpair`) are counted from TRAIN streams in this run, and `var1`'s `var` file is read again. The pins:

| | sha256 |
|---|---|
| `runs/conj/bin/conjunction-probe-v106` | `5676c369c6e2d9317e850c694701539b430a0c329714ba738ac8fe32960a5c4e` |
| `runs/conj/bin/conjunction-probe-v117` (slot traces only) | `824358bc602b2b81c98b86967a95c2a7a75cf67ca2465b84376e024a57afbef7` |
| `data/seed1-trunk-key.json` | `05df76adf8827f0861af6fb47df6f59dce12c77aac4b0166888f776c755af6c4` |
| `data/m2fmt/m2-grammar.json` (base grammar) | `90429301dccbf2e1b9c1594fb9869c7b285e61f137beffe6008392e5a4ba32c4` |
| `runs/c447/var1/var-grammar.json` (the variety grammar) | `a7825f4e3490d7727d7bc2e0e1472ce624d6e9bc90155571ef29ddc8f996f424` |
| `data/m2fmt-var/tokens.u16` (`var`'s stream) | `9d75fe250be3a78521ae4b517ccafb8cb240086d16ff45a0046ea65e41e61b4c` |
| `data/m2fmt-var/response_mask.u8` | `381ff6a73bdbdae998347708afdf84e14bc976ba74d9f5ce4875907b06d2f003` |
| `runs/c447/var1/var.uorrdr` (`var`) | `f63e56e0836f408d03d3bf9441237802336972e88236894ff9653950add69ab0` |
| its read of `m2-reply512` | `cc87356f111a3ac13811e1cdfc83765fc2fa574e54d7f2ef0c773b835c47237f` |
| its read of third same | `92f8f8f6db8298b63029cfa916e45ce41cc96e7ba670286af0a718156abdbd2b` |
| its read of third stated | `623b5faa6261c4d2cf099859dc8a3addc2dbf6018b0e545c867bd270e77d3e65` |
| `ctl`'s read of `m2-reply512` | `2288e41de6617b1d3c923dc69b4fe49038ac9973a4626a0e2fc365f018d31b18` |
| `ctl`'s read of third same | `b1f25eb51c8eb2d9b4658fa9733f973297a8367e2c2608a006e1ddc82a970794` |
| `ctl`'s read of third stated | `c3cea999552492c6155a206ea2fa48c123ab39ad5a16a8819a3081ee3455d2a3` |
| `vend-grammar.jq` | `a0b842c3bc6c870b8a4089e31eeadaf0a1ece6c96a3a18225efb4f81991062f1` |
| `vend-check.jq` | `3ad018eaa96cd718d898ddd1699174b9d238405147d928f02dd40d4c57a800b3` |
| `vpair-grammar.jq` | `f33c1a313a4bebc290adea88b4c2297f2214b3da57c54bb09460e4ca9f109d3d` |
| `vpair-check.jq` | `16919483f6cd5816e3b8e3cae4285e09577ccf5bedec95e4fba6c5fe6c0378c0` |
| `align.awk` | `7afc3154946a0e4ebe56e747b25a68095234079bd86f27586e2bd7855747e348` |
| `panelhome.jq` | `fbaf3824beae717f33aef6d810a4e52822b6505023706501ffae25e264297a1b` |
| `won.jq` (row 180's, unchanged) | `0b35a4915b9ee43ffd71a1e91cd8ba7bda7a4f0b4c9a7ff062d230d07a1bab45` |
| run script `vhome-run.sh` | `2a2a4f6c056568467563115ae4e7f452fec80a72eab13ab62bc5764953a62a77` |
| `pins.sha256` (59 rows) | `70a0d248ffa5ee205bab9baadf858a701baba797082a5b7c98e16e47f2f094cc` |

`pins.sha256` lists every file above but itself. It also lists:
- the base stream at seed 1;
- `var1`'s fifteen `var` reads;
- the fifteen panels;
- the eight fixture files of `won.jq`.

Its 43 paths shared with row 180's pins have the same sha256. The kit files on wick (`runs/c447/vhome`) were copied one by one from the laptop's `local/c443/r124`, and each has the laptop's sha256.

**Reader choices** (both arms, as `var`):
- vocabulary 4096, window 192, reply limit 48, BOS 0, EOS 1, 8 slots;
- no suffix orders, `1`, no token codes, pair stand, open forms;
- host `precise,across,named,replyfirst1`, GPU `inorder,named,replyfirst1`;
- keyed `frame+frame/hwarq` by the trunk key.

**Code.** No build and no source change. The reader's native state, shared operator path and replay oracle are those of the unit's NATIVE-SPACE.md. The oracle here: the GPU-trained bytes equal the host's, and each GPU read equals the host replay.

## Data split

- **TRAIN `vend`.** 20,000 cases at seed 1, drawn by `conjunction-probe m2-format` with an empty case list into `data/m2fmt-vend`. The grammar is `var`'s with one 315 appended to each of the 8 home openings that end in another id. `vend-check.jq` asks:
  - equal to `var`'s grammar but for the home openings;
  - 18 openings, all ending in 315;
  - 10 kept, 8 appended, 18 distinct;
  - no 315 in the pool.
- **TRAIN `vpair`.** The same, into `data/m2fmt-vpair`. The grammar is `var`'s with every home opening ending in (2097, 315), the home reply opening's last two ids. Of the 18:
  - 3 already end so and are kept;
  - 7 end in 315 after another id, and get 2097 inserted before it;
  - 8 end in another id, and get both appended.

  `vpair-check.jq` asks for those counts, equality but for the home openings, 18 distinct, and neither id in the pool.
- **The draw is known before the run.** Both streams were drawn once by v106 into `runs/c447/vend-pre` and `runs/c447/vend-pre2` (kept, outside the run folder).
  - **`vend`:** 1,694,255 tokens; tokens `d24c64ea030f…`, mask `a5e455f6a972…`.
  - **`vpair`:** 1,710,995 tokens; tokens `808c4e587154…`, mask `8b80f88167cd…`.
  - `align.awk` walks each against `var`'s stream (1,685,334 tokens). `vend` is `var`'s with 8,921 ids inserted, all 315. `vpair` is `var`'s with 25,661 inserted: 16,740 of 2097 and 8,921 of 315.
  - In both, nothing else changes. With each id paired with its mask bit, every inserted place is outside the reply, and the mask holds 229,507 ones, as `var`'s does.

  The run draws both again. Their sha256 must equal these, or the run stops (step 5).
- **Why the streams share `var`'s cases.** `m2_format` draws an opening by its place among the 18. Each `below` call takes the next word of one splitmix64 sequence, whatever its bound (`conjunction-probe.rs` 168–177). So each case draws the same opening place, value, order of told turns, asked role and question as in `var`'s stream. Only the home openings' ids differ.
- **The lost rows.** On each bar panel, `won.jq` counts a home row as lost when it starts with the home reply opening, `var1`'s `var` is not exact on it, and `var1`'s `ctl` is. With `var` as the arm that is 18 on each bar panel (step 4 checks it).
- **Panels.** The fifteen of `var1`:
  - `m2-reply512`;
  - blind and third, each same, s, swapped, untold, q and qs;
  - `runs/c447/stated1/{blind,third}.swapped.stated.json`.
- **Bar panels.** `m2-reply512`, third same and third stated.
- Nothing of the D87 corpus is read. No sealed panel is read.

## Steps

One script on wick, `runs/c447/vhome/vhome-run.sh`. The laptop copy, not committed, is `local/c443/r124/vhome-run.sh`.
- It runs in the new folder `runs/c447/vhome`.
- It refuses an existing `inputs.sha256`, `data/m2fmt-vend` or `data/m2fmt-vpair`.
- It prints the UTC time at the start of each phase.

1. **Pins.** Hash every file `pins.sha256` lists. `sha256sum -c pins.sha256` must print `PINS OK inputs`, or the run stops. A GPU reading that is not a number stops the run, and every stop also prints on stderr.
2. **Recipe.** `m2-format` with no cases, 20,000 cases at seed 1. Each must make the stored stream again, byte for byte, or the run stops:
   - the base grammar makes `data/m2fmt` (`RECIPE OK base`);
   - the variety grammar makes `data/m2fmt-var` (`RECIPE OK var`).
3. **Grammars.** Each arm's jq on the variety grammar. The output's sha256 must be the pre-run one (`PINS OK grammar vend`, `PINS OK grammar vpair`) and its check `ok`, or the run stops.
4. **The counting program.** Row 180's `won.jq`, unchanged. Each of these holds, or the run stops; `FIXTURES OK` follows:
   - it gives the hand-built rows' outputs byte for byte, including the set that must give `ok` false;
   - on `var1`'s reads of each bar panel it gives the known answers. With `var` as the arm: 18 lost home rows, 0 won back, 0 new losses, 0 other wins. With `ctl` as the arm: every lost row won back, 0 new losses.
5. **Streams.** `m2-format` of each arm's grammar, no cases, 20,000 cases, seed 1, into `data/m2fmt-vend` and `data/m2fmt-vpair`.
   - Each tokens file and mask must have the pre-run draw's sha256 (`STREAMS OK vend`, `STREAMS OK vpair`), or the run stops.
   - The middle id read from the variety grammar must be 2097, or the run stops.
   - Printed only: 315's and 2097's counts and the mask's ones in each stream; `align.awk`'s walk against `var`'s stream, ids and (id, mask bit) pairs, with the set 315 for `vend` and 2097 and 315 for `vpair`; `panelhome.jq` on the fifteen panels.
   - The walk is greedy and never backtracks. It can misread only toward `ok` false, never toward a false pass. Here the token after an opening is a value id from the pool, which holds neither id. The sha256 pins fix both streams whatever the walk prints.
6. **Control first.** `reader-gpu` of `var1`'s `var` file on the fifteen panels. Each read's reply ids are compared with `var1`'s read of the same panel (`same_replies_as_var1`).
   - A read that exits non-zero or gives `equal` false is logged and does not stop the run. The Bar's valid run then fails on the printed line.
   - Replies that differ from `var1`'s do not fail the valid run. They are the control-first finding, reported first (Bar).
7. **The two arms**, `vend` first, then `vpair`, each as `var1-run.sh` trains `var`:
   - `reader-save` on the host;
   - `reader-gpu-train` against that file. It exits with an error unless every form, held row, slot and pair row equals the host's;
   - `reader-gpu` of the GPU-written file on the fifteen panels. Each read exits with an error unless `equal`. A failed read is logged, as in step 6.
   - If an arm's train does not exit 0, that arm is not read, and the other arm still runs. If neither trains, the run stops.
   - The run waits while another job holds more than 6 GB of the GPU.
8. **Rows won back.** `won.jq` on each bar panel, for each arm: the arm's read against `var1`'s `var` and `ctl` reads. Each line holds:
   - the exact counts, recomputed from the reply ids and checked against the printed counts;
   - the lost home rows, won back, new losses and other wins;
   - the row numbers of the lost and won-back rows.
9. **Slot traces.** `conjunction-probe-v117 slot-trace` of each arm's file on the three bar panels (limit 48, control place 3), saved only.
10. Hash every output. Record the counts in NATIVE-CHECK.md and the notebook.

## Bar (pre-registered)

**A valid run**, for each arm, shows all of these:
- `PINS OK inputs`, both `RECIPE OK` lines, both `PINS OK grammar` lines, both checks `ok`, `FIXTURES OK` and both `STREAMS OK` lines;
- the arm's host save exiting 0;
- its GPU train exiting 0, with `equal`, `host_trained_bytes_are_the_file`, `gpu_reader_bytes_are_the_file` and `gpu_reader_bytes_are_the_same_on_a_second_run` all true;
- its fifteen reads and `var`'s fifteen exiting 0 with `equal` true;
- `ok` true on its three `won` lines.

The script stops on its own only where the binary exits with an error. A train that exits 0 with a parity flag false, or a read that exits non-zero, is caught by reading the printed lines. They are read in full before any count is used.

**Not a count.** These are Not PASS:
- A parity failure: GPU-trained bytes, or a GPU read, that is not the host's. It is a finding for the finite kernel tests, not a count, and it is not run again under this sheet.
- An instrument stop gives no count: a crash, a refused folder, a pin, a recipe, a grammar, a fixture, a stream sha256, or the 12-hour wait.

The counts are `gpu_count.exact` of 512. On each bar panel, L is `won`'s `home_lost` (18 on each, checked in step 4), and "won back" is `won`'s `won`. Each arm is judged on its own.

- **Control first.** `var` read again should give `var1`'s reply ids on all fifteen panels, and so `var1`'s counts:
  - `m2-reply512` 488;
  - blind same 512, s 199, q 48, qs 7, stated 512;
  - third same 492, s 390, q 8, qs 1, stated 492;
  - 0 on the four swapped and untold panels.
  - A difference is reported first, as a finding of the binary or the script, and the counts read again are used.
- **Cost.** It outranks any gain. It is Not PASS, and it is reported before any gain. Either of:
  - the arm more than 16 under `var` on any of `m2-reply512`, blind same, blind s, blind stated, third same, third s and third stated;
  - the arm above 0 on any swapped or untold panel.
- **PASS** needs all of:
  - no cost;
  - on each bar panel, won back at least ⌈2L/3⌉ = 12, and the arm's count at least `var`'s plus 12.
- **Partial.** Neither Cost nor PASS. Won back, summed over the three bar panels, is at least ⌈54/3⌉ = 18.
- **None.** Otherwise.
- **Order.** Cost, PASS, Partial and None are read in that order, and the first that holds is the outcome.
- **The cause of a None** (L-007). The arm's saved place-3 traces are read on the host. On the 54 lost rows, take `copied[2]` from a row that departs at place 3 and `control_copied[2]` from a row exact there.
  - If place 2 is not read from a place on more than half, the change did not move place 2.
  - Otherwise place 2 moved, and a slot naming another id outranks `Next`.
  - Either way it closes this configuration, not the mechanism.
- **No bar of their own.** These are reported only:
  - `vpair` against `vend`, and either arm against `ctl`;
  - the q and qs counts, new losses and other wins;
  - the 315 and 2097 counts, the alignment walks, the panel counts and the slot traces.

What a PASS here says: at seed 1, on development panels, a variety TRAIN whose home openings end as the arm's do wins back `var`'s lost home rows at no cost.

## Minimum test power

- **Items.** Each panel holds 512 prompts in 32 bases of 16, so it is closer to 32 independent items than to 512.
- **The rows the bar reads.** The lost home rows are 18 a bar panel, 54 in all, known before the run (step 4).
  - Rows 177 and 178 tie them to the panels: they are exactly the home rows where 315 stands again after the asked opening.
  - With L = 18, PASS asks 12 won back on each bar panel.
- **What separates the arms.** The code reading predicts `vend` stays as `var` and `vpair` reads place 2 as `ctl` does (plan). The bar can tell the two apart: 0 to 3 won back against 12 or more.
- **Spread seen.** At seed 2, `var-s2` lost the same 18 home rows per bar panel as `var` (row 181). `won.jq` names the rows, so a gain that is churn shows as other wins and new losses beside it.
- **No power** on a second draw, on the sealed panels, or on the order-free and carry readers.

## Cost

- **Host.** Six `m2-format` draws (seconds each) and two alignment walks (seconds). Two host saves; row 180's took 11 minutes, together with the reads before it. The counting programs, and six slot traces of under a second each.
- **GPU.**
  - Two `reader-gpu-train` commands. Each trains `n2rf1` on the GPU three times: the file, a second run and a control. Row 180's took 555 s of kernel time and 28 minutes of wall time.
  - Forty-five reads of seconds each.
- **Total.** About 90 minutes of the shared 4090 (row 181's two-train run took 83, from `inputs.sha256` to `done`), plus any wait for another job. $0, no rental. The run waits while another job holds more than 6 GB of the 24 GB card.

## Stop rule

One pass of steps 1 to 10. A tooling stop gives no count. It may be repaired, and the whole script run again in new folders (`runs/c447/vhomeb`, `data/m2fmt-vendb`, `data/m2fmt-vpairb`). Every run and its outcome is recorded, and no run writes into an earlier run's folder. A change to a grammar, the seed, the reader, the panels or the bar needs a new sheet.

What each outcome unlocks:
- **`vpair` PASS.** A seed-2 draw (`vpair-s2` against `var-s2`) before any wider claim. After it, the few-reads plan.
- **`vpair` Partial.** A host read of its traces: on which of the 54 `Next` leads at place 3, and what outranks it where it does not. No train.
- **`vpair` None.** The cause read above. No train.
- **Either arm, Cost.** A trace of its losses on the panel that costs, before any other plan.
- **`vend`.** Reported with its cause either way. If it passes, the code reading in the plan is wrong, and a place-2 trace of `vend` comes first.

Fitness read. Three fresh-context readers that are not the author (same lab), all read-only; none wrote on wick.

- **Read 1** ran out of context after part of its brief and gave no verdict. What it checked holds:
  - all 59 pins match on wick;
  - the staged folder holds 18 entries, and `inputs.sha256`, `data/m2fmt-vend` and `data/m2fmt-vpair` do not exist;
  - the laptop and wick kit files and the pin table agree;
  - the script's expected grammar, tokens and mask sha256 values match the pre-run draws on wick;
  - the bar's arithmetic is consistent (L = 18, PASS 12 a panel, Partial 18 summed).
- **Read 2, the script** (`vhome-run.sh` against `v315-run.sh`, and `align.awk`). FIT WITH NOTES, no blocker.
  - It confirmed: argument orders, variables under `set -u`, the header skips, the grep counts, every stop chain, and that an untrained arm leaves no `won` line.
  - Its notes are written in. The middle id is asserted to be 2097, and `vend` is walked against 315 alone (step 5). The walk's one-way error and the pins are stated (step 5).
- **Read 3, the code and the draws.** FIT WITH NOTES. True:
  - `below` takes one word whatever its bound, and a case's number of draws does not depend on what an opening holds;
  - the pointer, `Next` and tie-rule readings;
  - both grammar checks `ok` with the counts above;
  - both alignment walks as stated;
  - both place-2 traces exist, with `var` on token for all 256 home rows and `ctl`'s three pointer shapes on 88, 88 and 80.

  Its note: the plan's `Copy` line left out the held-cursor read under `stay` and the floor bound. The plan is corrected.

The script changed after read 2. The author re-staged it, pinned again (`PINS OK`) and checked that the laptop and wick copies match. No reader has read the changed lines.

Pre-run review (the author, claude). Passed:
- **Chain.** Rows 177 to 179 named the step. The place-2 trace, read before this sheet, shows the step as named should not move place 2, so the sheet runs it beside the arm that matches `ctl`. The owner chose this step. Grammar, reader, panels and counting program are row 180's.
- **Tools and inputs.** Every pin is checked on wick. v106 and v117 are the binaries rows 176 to 182 ran. The output paths are free, and nothing is built.
- **Unlocks.** What each outcome unlocks is written in the Stop rule.
- **Fitness.** Reads 1 to 3, with their notes written in.
- **Compute.** wick is Casey's own 4090: no rental, no lease and no pod cap. When this was written, the card held 4 MiB, with no compute process. The run waits while use is above 6 GB, for at most 12 hours. A wait that long is an instrument stop and gives no count.
- No milestone number moves.

No other lab has read this sheet.

TEST FITNESS: FIT - reads 2 and 3, fresh-context readers that are not the author (same lab, claude), each with notes and no blocker; read 1 gave no verdict; the notes are written in. No other lab has read this sheet.
