# Prep sheet: TRAIN wording variety for the named reader `n2rf1`, trained and read on wick's 4090 (m2-train-grounded-replies, claude-447, 27 Nov 2026)

Lab: claude. Machine: wick, Casey's own RTX 4090, bare metal. No rental. Milestone: M2 (#2030). Casey's words in chat: "Plan TRAIN variety", in answer to "Plan TRAIN wording variety, which is a build?". The plan, guesses and rules are in [NATIVE-CHECK.md](../../loop/tasks/m2-train-grounded-replies/claude-447/NATIVE-CHECK.md), section "TRAIN wording variety for the named reader".

## The question

The named reader `n2rf1` (read choices `precise,across,named,replyfirst1`) answers 199 of 512 prompts exactly on blind s, where both statements are in wording another hand wrote and the question is in TRAIN's wording. It answers 382 of 512 on third s. Its TRAIN tells each role in two openings and asks it in six questions. Notebook rows 172 to 175 found that the D87 corpus does not hold the link from the question to the asked statement's new wording, within 16 or 64 places. Their rule sends that link to TRAIN in the panel's format.

So: a TRAIN can tell each role in every opening of this lab's development wording levels: 19 job openings, 18 home openings and 20 questions a role, with no opening or question of a read panel. Does that TRAIN give the reader the link, so that it answers more of blind s and third s without losing what it answers now?

What this sheet does not claim, whatever the result:

- **No milestone number moves.**
  - Every panel read here is a development panel, read many times by this unit's readers.
  - Blind and third are development measures, not sealed panels.
  - `m2-fresh256`, `m2-fresh256b` and `m2-fresh256c` are spent and are not read.
- **The added wording is not all this lab's.** The fresh level's sixteen statements were written by a fresh-context agent of the same lab. All the added levels were read as development panels and tuned against, and for this reader they now become TRAIN wording. Their panels are not read here.
- **One TRAIN draw (seed 1) of the variety stream.** No spread across draws is measured for it.
- **No no-memory control.** The reader is memory. The comparison is reader against reader with the same recipe and binary, TRAIN's wording the only change. The panels with values exchanged (`swapped`) and with the asked statement left out (`untold`) are the controls: on them any exact reply is wrong.
- **The q panels test only questions TRAIN still lacks.** Blind and third q and qs ask questions that also stand in the development levels; those four questions are left out of TRAIN. So the q and qs panels stay outside TRAIN's wording, and they test nothing about questions TRAIN tells.
- **Only `n2rf1`.** `base` and `n2` are not trained, and the order-free and carry readers are not covered.

## Base artifact

No model file is loaded as a starting point. Two readers are counted from TRAIN streams in this run. The pins:

| | sha256 |
|---|---|
| `runs/conj/bin/conjunction-probe-v106` | `5676c369c6e2d9317e850c694701539b430a0c329714ba738ac8fe32960a5c4e` |
| `data/seed1-trunk-key.json` | `05df76adf8827f0861af6fb47df6f59dce12c77aac4b0166888f776c755af6c4` |
| `data/m2fmt/m2-grammar.json` (base grammar) | `90429301dccbf2e1b9c1594fb9869c7b285e61f137beffe6008392e5a4ba32c4` |
| `data/reword-dev-20261121/wording-ids.json` (frame, near, relation) | `ee309180ac3aad379060c113d86abef4c677120ff48ba7e5135aa69aba440b84` |
| `data/reword-dev-20261122b/wording2-ids.json` (relation questions) | `f5a389218e430f87ab767266b4dd7c63257f2d524476cafe27b5060fef7714a4` |
| `data/reword-dev-20261123/wording3-ids.json` (nohead) | `f31e5b436919a6cb13f31524cfe996b63232f330d5d3d2366b223da39a3d6ff4` |
| `data/reword-fresh-20261124/wording-fresh1-ids.json` (fresh) | `2cff6bd82c114fa00089ada657c9068025dc797e70f72ce0e2d3734f089c75db` |
| `data/reword-blind-20261124/wording-blind1-ids.json` (read, left out) | `58b596093eebf6a45d9ecb18ab3b6ca8fbb00410036e005c6e82e6db457f0212` |
| `data/reword-third-20261124/wording-third1-ids.json` (read, left out) | `a259fcef4498ed88d152e561e5d5d291adfd82322eb107400df94723e19126f4` |
| `data/m2fmt/tokens.u16` (control TRAIN) | `bfbf581256a1ef332c005134cfaeefc3bcd0d9653281fa248cab84c0bc0bfc24` |
| `data/m2fmt/response_mask.u8` | `89e0732b5858363e31a9729627e55e775107ababd4fda19ecc55e2aa9cb47e0f` |
| `data/m2fmt/panel.json` (`m2-reply512`) | `40e12f873873313bf3fe3bfb2bd25dade49a9040ed8ae11e481b61e7ec297f2e` |
| `data/reword-blind-20261124/panels/s-blind.json` (main panel) | `88e85adb379252dfa40e5332871ae75bbec45919d0df6aec12c4fb2728360d47` |
| `data/reword-third-20261124/panels/s-third.json` | `96f85cd3d0390d5805e9a096b4789746adaabba0272af8ef00f35d05d3f51979` |
| `var-grammar.jq` | `733e17da58adb731c4de8ec82f8c6c29080fed333980af58dab6f8d6fc492e24` |
| `var-facts.jq` | `0652e988c7c48f0fcf959b4b7118c5220af8a3ec36cd451f411ed20ddf6b1f99` |
| `var-check.jq` | `fdd5014b09571877699ac06a53271965093c3d69bd17aeebf5181cb6059b194a` |
| `var-overlap.jq` | `50f83a1a0c1de55d3b754e6ea8e234ce831ffa5deafb213649feeba9f615486a` |
| the variety grammar the run writes | `a7825f4e3490d7727d7bc2e0e1472ce624d6e9bc90155571ef29ddc8f996f424` |
| `pins.sha256` (31 rows: the rows above but the grammar and itself, the other twelve panels read, and the run script) | `a3dc48c4399a12d32d18b3edff2f7657d5f5d31ee9222bd7099be18778d84933` |
| run script `var1-run.sh` | `4f228da9ef948c57e315f985d1f48afa1fbe3c442136d14e7b6e66e66f6cdc18` |

**Reader choices** (both readers):
- vocabulary 4096, window 192, reply limit 48, BOS 0, EOS 1, 8 slots;
- no suffix orders, `1`, no token codes, pair stand, open forms;
- host `precise,across,named,replyfirst1`, GPU `inorder,named,replyfirst1`;
- keyed `frame+frame/hwarq` by the trunk key.

These are the choices of the seed-2 run (`runs/c447/seed2-run.sh`), whose seed-2 `n2rf1` file is `87d0f929e5ec…`.

**Code.** No build and no source change. The reader's native state, shared operator path and replay oracle are those of the unit's NATIVE-SPACE.md. The oracle here is that the GPU-trained bytes equal the host's on each reader, and that the GPU read equals the host replay on each reading.

## Data split

- **TRAIN `var`.** 20,000 cases, seed 1, drawn by `conjunction-probe m2-format` from the variety grammar with an empty case list. The draw reads no case; the case list only fills `panel.json`.
  - The grammar is the base grammar plus the openings and questions of the four development wording files above, with every opening or question equal to one of the two read wording files left out. Its tokens are taken out of the value pool.
  - Facts checked before this sheet (ids and counts only):
    - 19 job and 18 home openings, and 20 questions a role (base: 2, 2, 6, 6);
    - pool 2,443 (base 2,534);
    - no opening or question stands in both roles;
    - one last token ends an opening of each role;
    - no opening token is in the pool;
    - before the left-out step, 1 opening and 4 questions equalled a read panel's (all 4 of the read panels' questions); after it, none.
    - Row 56's second cause, a value piece in an opening, is present. The added openings bring 149 ids the base openings lack. Some are also value ids of the panels' references (each reference less its three-id reply opening, its period and EOS): 12 of `m2-reply512`'s 78 distinct value ids, 27 of blind same's and blind s's 133, and 11 of third same's and third s's 80. The development values lie outside the pool by design, so "no opening token in the pool" cannot show this. The fitness reader counted 13 of 77, 32 of 133 and 14 of 79 by a definition it did not state.
  - The stream's sha256 is printed by the run; it is fixed by the pinned grammar and seed.
- **TRAIN `ctl`.** `data/m2fmt`, unchanged: the stream every earlier `n2rf1` was trained on.
- **Panels.** For each reader, the thirteen development panels and the two stated swapped panels of the seed-2 run:
  - `m2-reply512`;
  - blind and third, each same, s, swapped, untold, q and qs;
  - `runs/c447/stated1/{blind,third}.swapped.stated.json`.
- **Main count.** `var`'s exact count on blind s.
- Nothing of the D87 corpus is read. No sealed panel is read.

## Steps

One script on wick, `runs/c447/var1/var1-run.sh`. The laptop copy, not committed, is `local/c443/r117/var1-run.sh`. It runs in the new folder `runs/c447/var1`, and it refuses an existing `inputs.sha256` or an existing `data/m2fmt-var`.

1. **Pins.** Hash every file `pins.sha256` lists: the inputs, all fifteen panels and the script itself. `sha256sum -c pins.sha256` prints `PINS OK inputs`, or stops. A GPU reading that is not a number stops the run, and every stop also prints on stderr, so it reaches the run log from inside the GPU wait.
2. **Recipe.** `m2-format` of the base grammar with no cases, 20,000 cases at seed 1, into `base-again`. It must equal `data/m2fmt`'s tokens and mask byte for byte, `RECIPE OK`, or the run stops.
3. **Grammar.** Write the variety grammar with `var-grammar.jq`. Its sha256 must be the pin (`PINS OK grammar`), or the run stops. Then:
   - print its facts (`var-facts.jq`);
   - stop unless `var-check.jq` gives `equal` 0 against both read wording files;
   - print, for blind and third apart, where the read openings' distinct ids stand among the grammar's openings (`var-overlap.jq`): own role only, other role only, both, neither.
4. **Stream.** `m2-format` of the variety grammar, no cases, 20,000 cases, seed 1, into `data/m2fmt-var`; hash it.
5. **Readers.** For `var` (`data/m2fmt-var`), then `ctl` (`data/m2fmt`), each as the seed-2 script does:
   - `reader-save` on the host;
   - `reader-gpu-train` against that file, which exits with an error unless every form, held row, slot and pair row equals the host's;
   - `reader-gpu` of the GPU-written file on the fifteen panels, each read exiting with an error unless `equal`. A reader whose GPU train did not exit 0 is not read.
   - The run waits while another job holds more than 6 GB of the GPU.
6. Hash every output. Record the counts in NATIVE-CHECK.md and the notebook.

## Bar (pre-registered)

**A valid run** shows all of these:
- `PINS OK inputs`, `RECIPE OK` and `PINS OK grammar`;
- `equal` 0 from the check;
- both host saves exiting 0;
- both GPU trains exiting 0 with `equal`, `host_trained_bytes_are_the_file`, `gpu_reader_bytes_are_the_file` and `gpu_reader_bytes_are_the_same_on_a_second_run` true (the command exits 1 when `equal` is false; the second-run and host fields are only printed, so the bar asks for them by name);
- every read exiting 0 with `equal` true.

**Not a count.** A parity failure (GPU-trained bytes or a GPU read that is not the host's) is Not PASS. It is a finding for the finite kernel tests, not a count, and it is not run again under this sheet. A crash, a refused folder, a pin or the 12-hour wait is an instrument stop and gives no count.

The counts are `gpu_count.exact` of 512.

- **Control first.** `ctl` should give seed 1's earlier counts:
  - blind s 199, third s 382;
  - 512 on `m2-reply512`, blind same, third same and both stated panels;
  - 0 on the four swapped and untold panels.
  - A `ctl` count that differs is reported first, as a finding of the binary or the script. The comparison then uses `ctl`'s counts as printed.
- **Cost.** `var` under 504 on any of `m2-reply512`, blind same, third same and the two stated panels, or `var` above 0 on any swapped or untold panel: Not PASS. The cost is reported before any gain.
- **PASS** needs all of:
  - no cost;
  - `var` blind s at least 256 (M2's registered development target, half the panel);
  - `var` third s at least `ctl` third s less 32.
- **Partial.** Neither cost nor PASS, and `var` blind s at least `ctl` blind s plus 32, or `var` third s at least `ctl` third s plus 32.
- **None.** Otherwise.
- **No bar of their own.** The q and qs counts and the overlap counts are reported only.

## Minimum test power

- **Items.** Each panel holds 512 prompts in 32 bases of 16 prompts, so it is closer to 32 independent items than to 512.
- **Margins.** PASS asks 57 prompts over 199 on blind s, between three and four bases. A gain is read only from 32 prompts, two bases.
- **Spread seen.** `n2rf1`'s blind s and third s did not move between TRAIN seeds 1 and 2 (199 and 199; 382 and 382). The reader without the named choices moved by up to 38 on third s. A rise of 57 on blind s is above any spread seen across TRAIN draws.
- **No power** on wording no hand has written yet, on a second draw of the variety stream, or on the sealed panels.

## Cost

- **Host.** Two `m2-format` draws (seconds each) and two host trains of about 9 s each.
- **GPU.**
  - Two `reader-gpu-train` commands, each training `n2rf1` on the GPU three times (the file, a second run and a control). The seed-2 run took kernel times of 109 to 198 s a train, so about 10 to 20 minutes in all.
  - Thirty reads of seconds each.
- **Total.** Under 40 minutes of the shared 4090, $0, no rental, plus any wait for another job. The variety stream has the same number of cases and more tokens, since its openings are longer. GPU memory was under 6 GB for the earlier reads of this size on the 24 GB card.

## Stop rule

One pass of steps 1 to 6. A tooling stop gives no count. It may be repaired and the whole script run again in new folders (`runs/c447/var2`, `data/m2fmt-var2`). Every run and its outcome is recorded, and no run writes into an earlier run's folder. A change to the grammar, the reader, the panels or the bar needs a new sheet.

What each outcome unlocks:
- **PASS.** A sheet for a panel whose statements a new hand writes, never in any TRAIN, read once by `var` and `ctl`. The q and qs panels follow, with questions told in TRAIN.
- **Partial.** A trace of which bases gained, from this run's reports and host reads of `var`. No train.
- **None.** TRAIN wording variety at this size closes for `n2rf1`. Next is a host trace of where `var`'s replies copy from on blind s's misses. No train.
- **Cost.** A trace of the lost prompts against row 56's two causes (a shared last token, a value piece in an opening), before any other plan.

Fitness read. Read 1 was by a fresh-context reader that is not the author (same lab). It read the sheet, the script, its pins and the four jq programs, and the source of `m2-format`, `reader-save`, `reader-gpu-train` and `reader-gpu`. On wick, read-only, it also read the seed-2 script and the wording and grammar files.

Verdict: FIT WITH NOTES, no blocker, and the pre-run review passed.

What it confirmed:
- The laptop files hash to the pins, and every pinned path on wick exists with a matching hash. Neither output folder exists yet.
- Through pipes only, the grammar program gives the pinned grammar and every stated fact. The check gives 0, and 5 without the left-out step.
- No read opening or question can reach TRAIN whole.
- The argument orders and the Bar's field names are as in the source, and step 5 is the seed-2 script's logic.
- The Bar can be decided from printed lines.

Its six notes are written in above:
1. The value-piece count (the author's own count, with its definition).
2. `host_trained_bytes_are_the_file` named in the valid run.
3. No reads of a reader whose train did not exit 0.
4. A GPU reading that is not a number now stops the run, and a stop reaches the run log.
5. All fifteen panels and the script are now pinned.
6. The stream is the same size in cases, not in tokens.

The script's and the pins file's sha256 above are those after these changes, which the reader did not see.

Not checked by the reader:
- that seed 1's `n2rf1` gave 199 and 382 with v106 (the control-first rule covers a mismatch);
- that the worktree source is what v106 was built from;
- the run itself.

No other lab has read this sheet.

TEST FITNESS: FIT - read 1, a fresh-context reader that is not the author (same lab, claude), with notes and no blocker; the notes are written in. No other lab has read this sheet.
