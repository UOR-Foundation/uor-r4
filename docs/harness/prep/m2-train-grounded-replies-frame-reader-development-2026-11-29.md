# Prep sheet: the frame-keyed reader C, its D11 artifact and its three controls on wick's 4090, development panels (m2-train-grounded-replies, claude-451, 29 Nov 2026)

Lab: claude. Machine: wick, Casey's own RTX 4090, bare metal. No rental. Milestone: M2 (#2030). No milestone number moves on this sheet. Plan, guesses and host results: [PROBE.md](../../loop/tasks/m2-train-grounded-replies/claude-451/PROBE.md); order: [ORDER.md](../../loop/tasks/m2-train-grounded-replies/claude-451/ORDER.md), step 3.

## The question

C is a reader with no key by token id and none by trunk address: every key is read from the three trunk tables of the M1 seed-1 artifact. On the host it answers `400` of `512` on `m2-reply512`, and packed into a D11 artifact it serves the host's words. Before a fresh panel is drawn for it:

- Do the CUDA TRAIN kernels write C's bytes, and the bytes of its no-memory control N?
- Does the CUDA read kernel, given the reader and the trunk tables cut from the artifact file, give the words the artifact serves, on eight development panels?
- What do the three controls give: every trunk table turned, the step table alone turned, and N?

What this sheet does not claim, whatever the result:

- No milestone number. Every panel here is a development panel, read many times; `dev-e` is the reader author's own draw.
- Nothing about a blind draw, reworded questions or open conversation.
- No timing: the card is shared with the owner's own server.

## Base artifact

- **Source.** This branch at `c29d3038063e75deab86d9931a2ec1543da27cc3`: the code of `main` at `b78ef180f` plus twelve report lines in `reader-gpu`. Built on wick with real nvcc (`compute_89`).
- **Binaries.** `conjunction-probe-c451b` `7efb8d6f04d3c54052a498b74c8e62b04c93952e3fb4c298fbe84291c2e6e080`; `question-reader-d11-c451a` `dd4fdf488e8b96880287d95c7f023537f34386f4af5d4a485dba68f2aa9fc8c5`; the panel instrument `080d442bb84a4a6e1196c52bea190201e5e584fe486f5304c09316ac202d7918`.
- **Trunk.** M1 seed 1, D11 `04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d`. Its tables `roots`, `steps`, `compose` as `seed1-trunk-key.json` `05df76adf8827f0861af6fb47df6f59dce12c77aac4b0166888f776c755af6c4`.
- **C.** `reader-save T M OUT 4096 192 48 0 1 8 - 1 - pair open precise,across frame+frame/htwsp:K`. File `afcc43d150b6d28b891797a6daf0f4dc6fe87913e095e44c074eee362bd5a67f`, `7,687,066` bytes, key marks `87`. Question form and reply so far: the frame transported over their tokens. Tail, a pointer's word, a pointer's stand, the pair rows: the frame of one token. A slot's token stays a token id (the output).
- **C's tables on the device** (`TrunkTables::of`, `conjunction/flat.rs`, lines 177 to 224). Two for the transport: `steps`, a token's four step frames, and `compose`. Four code tables, one code a token, filled on the host before any read: `tail_codes`, `word_codes`, `stand_codes`, `pair_codes`. The kernel looks these four up; it does not work them out from `steps`. `history_codes` is empty, because the reply so far is keyed by the transported frame.
- **The artifact.** `a8d765df33295f8a0bc684b13834a41d8674cb227ca92564b2ae2ee8f5a40799`, `94,223,453` bytes: an 8-byte mark, a header length, a `239`-byte header, C's file, then the parent's bytes unchanged.
- **N, the no-memory control.** The same command with WINDOW `16` in place of `192`. A read reaches at most 16 tokens back, so it reaches no told turn where the asked turn (the tokens after the last end mark) is 16 tokens or more. Counted: 16 to 23 tokens over the `20,000` answered questions of TRAIN ([PROBE.md](../../loop/tasks/m2-train-grounded-replies/claude-451/PROBE.md), probe 1 result), and 16 to 23 on each of the eight panels here (host, 29 Nov). The script counts the panels again and stops if one asked turn is under 16. File `47e0d8aab830e6670d7ed965b8293401a0a0f08cc850a6bfb30c3ea6926fc761`. It trains: `776,810` held rows.
- **Controls inside `reader-gpu`** (`conjunction-probe.rs`, lines 2270 to 2320). Both clone the tables and turn some by one id, so a token is given its neighbour's entry.
  - The *table control* turns every table of six that is not empty. For C that is five: `steps`, `tail_codes`, `word_codes`, `stand_codes`, `pair_codes`. Every key of C is then wrong.
  - The *frame control* turns `steps` alone. For C the question form's key and the reply-so-far key are built from `steps` and `compose` (`frame_form` and `history_words`, `flat.rs` lines 399 to 424), so both change. The tail, the pointer's word, the pointer's stand and the pair rows are read from the four code tables, which this control does not touch.
  - If C held no code table, the table control would turn one table and the two controls would be one read. The report says which tables are held (`trunk_keys`), and bar (b) fixes what it must say.
- Grammar `90429301dccbf2e1b9c1594fb9869c7b285e61f137beffe6008392e5a4ba32c4`; tokenizer `d36d3e8700a123e620012df77de195f244fbdb4d05d9e1aa7e77fa9407590f89`.

## Data split

- **TRAIN.** M2's stream, seed 1: 20,000 cases, tokens `bfbf581256a1ef33…`, mask `89e0732b5858363e…`. Unchanged since reader A.
- **Panels, all development**, each pinned by SHA-256 in the script: `m2-reply512`; `reword-blind` and `reword-third`, panels `same`, `untold`, `swapped` (512 rows each, `claude-447`); `dev-e` (256 rows, the registered construction over 34 literals I wrote, panel `eaba054c4bdeb8ea…`).
- **Not read.** `m2-fresh256`, `m2-fresh256b`, `m2-fresh256c` (spent). `m2-fresh256d` does not exist yet. `dev-test.*` is not opened.
- Every panel here has already been read by C and N on the host; those counts are the Expected column below.

## Steps

One script on wick, `~/work/claude/c451/dev1-run.sh`, SHA-256 `b22278c5140847c97dcd5a4c7bddf92f408e375a8b0c1e9d9ec9e830406ad270` (laptop copy `local/c451/dev1-run.sh`). It writes a new folder `runs/dev1` and refuses an existing one. Any exit, an interrupt included, stops its sampler and gives the lock back; the sampler does not hold the lock.

1. **Pins.** 18 files by SHA-256; one difference stops the run.
2. **Host, from the artifact file.** `question-reader-d11 trunk-key` writes its trunk tables. The reader is cut from the file by the header's own lengths and must be C's bytes; the three tables must equal the saved key's. The asked turns of each panel are counted; one under 16 stops the run.
3. **CUDA TRAIN.** `reader-gpu-train` for C (window `192`) and N (window `16`), against the host files. The command itself fixes the choices `- 1 - pair open precise,across` of `reader-save` (its doc comment, `conjunction-probe.rs` line 2940); `inorder` is its in-order TRAIN, the default; the last argument gives the key set. So the arguments here are those of the save. Each command trains on the GPU three times: the file, a second run, and a control that writes replies last first.
4. **CUDA reads**, for each of the eight panels: the artifact's host-served words (`question-reader-d11 words`); `reader-gpu` for C on the reader and tables of step 2; `reader-gpu` for N on its file.
5. **Grades of `dev-e`**, host, by the registered instrument: C, C with pairs swapped, the two controls' replies taken from C's `dev-e` report, and N. A report that does not hold `256` replies is not graded, so a control with no replies cannot pass as `0` pairs.

Steps 3 and 4 hold the labs' GPU lock. Before each kernel command the script requires no compute process but the owner's server and `8,000` MiB free; otherwise that command is not run and the line names it. A failed command is logged and the run goes on.

## Bar (pre-registered)

PASS, all of:

- **(a) TRAIN.** For C and for N: `equal` true; the GPU's bytes are the host file; the same on a second run; the control's bytes differ.
- **(b) C's reads, each of eight panels.** `equal` true; `0` prompts read on the GPU that differ; the report's reader is C; the host words and the kernel's words both hash to the artifact's served words; kernel exact, host exact and artifact exact are one number, the Expected one. The report's `trunk_keys` says: forms keyed by one trunk frame and not by a trunk code a kept id; the reply so far keyed by a trunk frame and not coded an id; tail, pointer word, pointer stand and pair coded; `5` tables turned in the table control.
- **(c)** C on `m2-reply512` at `256` or more.
- **(d)** C on `dev-e`, graded: `52` pairs and `104` rows or more.
- **(e) Controls on `dev-e`, graded,** each under `13` of `128` pairs: tables turned, step table alone turned, N, and C with pairs swapped.
- **(f) N's reads.** `equal` true on each of eight panels.

| Panel | C exact, expected (host) | N exact, expected |
|---|---|---|
| `m2-reply512` | `400` | `0` |
| blind `same`, third `same` | `512`, `512` | `0`, `0` |
| blind and third `untold` | `0`, `0` | `0`, `0` |
| blind and third `swapped` | `0`, `0` (it answers the told value, not the reference) | `0`, `0` |
| `dev-e` | `248`; graded `120` pairs, `248` rows | `0`; graded `0` pairs |

Written before the run, for the controls:

- **Table control:** `0` exact on every panel; `claude-447` saw the end mark alone.
- **Frame control:** I do not know. `claude-447`'s `hwarq` kept `34` of `512` on `m2-reply512` with the step table alone turned. C's ladder is keyed by a token's frame, which this control leaves alone, so some prompts may be answered from the ladder. My guess: `0` to `40` rows on `m2-reply512`, under `13` pairs on `dev-e`.

Outcomes other than PASS:

- **(a) or (b) or (f) fails:** the kernels do not write or read this key set or this window as the host does. Source work in this unit's scope, a new build and a new sheet. No draw.
- **(b), `trunk_keys` not as written:** the controls are not the ones this sheet describes (with one table turned they are one read). A tooling stop: no control count is read as a result.
- **(e), frame control at `13` pairs or more:** C still answers with its form key and its reply-so-far key both wrong. Those two keys, the only ones read from the transported frame, are then not what carries its replies; the four per-token codes are. A notebook row. No draw until I have written that up as a decision with its own review: draw with the claim cut down to "the trunk's tables are read" (the draft card allows no word about the transported frame unless this control holds), or change the key set first.
- **(e), N at `13` or more:** the window cut does not take memory away. Another control is designed. No draw.
- **(e), table control or swapped pairs at `13` or more:** the control or the grader is not what I think it is. Resolved before any sheet.
- **(c) or (d) fails with (b) holding:** cannot happen unless a host count above is wrong; treated as a tooling stop.

## Minimum test power

- (a), (b), (f) are exact comparisons of bytes and of raw `u32` words; one difference fails. No noise.
- `dev-e`: 128 pairs in 16 blocks. The instrument's cluster-adjusted standard error at the bar is `4.32` pairs; C's host count is `120` and the control threshold is `13`.
- **No power** on a blind draw (these panels were read before), on a second TRAIN seed or a second trunk seed, or on timing.

## Cost

- **Host.** Seconds: one table extract, eight served-word reads, five grades.
- **GPU.** Two `reader-gpu-train` commands and sixteen reads. `claude-447`'s train of a like reader took `3.5` s of kernel time. Under 15 minutes of the shared 4090, `$0`, no rental, no lease.
- **Memory.** Not measured for these commands. The discrete suite's kernel tests peaked at `5,722` MiB; `15,246` MiB were free when this was written; the start bar is `8,000` MiB free. The script samples the card each second and prints the peak.

## Stop rule

One pass. A *tooling stop* is an outcome that is not a reading of a reader: a pin that differs, an asked turn under 16, a kernel command not run because the card was busy or short of free memory, a command that exits non-zero for a reason outside the reader, a report or field that is missing, a grade not run because its report does not hold 256 replies, or `trunk_keys` not as bar (b) writes it. A tooling stop gives no count for the rows it touches. It may be repaired without changing source, readers or panels, and the whole script run once more in a new folder `runs/dev1b`. That is the only rerun: a second tooling stop ends this sheet. Every run and its outcome is recorded. A change to source, a reader, the panel set or the bar needs a new sheet.

What each outcome unlocks:

- **PASS.** The candidate's hashes are committed (ORDER step 4), then the brief for `m2-fresh256d`, then the draw, then sheet 2 for the one gate read.
- **Any other outcome:** as listed under the bar. None of them draws a panel.

## Fitness reads

**Read 1** (fresh-context reader, not the author, at `1628979a23cc`): NOT FIT. One blocker: the sheet did not say, for C, which tables the frame control turns. If a token's own frame were worked out from `steps`, turning `steps` would also break the tail, word, stand and pair keys; and if C held no code table the two controls would be one read. Six notes: why `inorder` alone matches the saved file; where the 16 to 23 was counted; what a tooling stop is and how many reruns; the skip line should name its command; an interrupt should free the lock; print the tables turned and each control's differing prompts.

What changed after read 1:

- The tables C holds on the device are stated from the source, with what each control turns and the one-read case; bar (b) now fixes the report's `trunk_keys`.
- The frame-control outcome says which keys the control breaks and what a miss would mean.
- Step 3 says where the save's choices come from. N's entry cites the counts; the script counts the asked turns of all eight panels and stops under 16.
- A tooling stop is defined and capped at one rerun.
- The script (new SHA-256 above) names the skipped command, frees the lock on an interrupt, and prints the key flags, the tables turned and each control's differing prompts.

**Read 2** (another fresh-context reader, not the author, at `3d1722e01c82`): FIT, no blocker. It checked the source ranges above and found the blocker of read 1 cleared: the four code tables are filled on the host and looked up, never worked out from `steps`; the frame control turns `steps` alone; the `trunk_keys` fields exist with the meaning given here; five tables is the right count. Four notes, three written in after the read:

- A control report with no replies would grade as `0` pairs and pass (e) on an empty read. The script now grades only a report of 256 replies; step 5 and the stop rule say so.
- The sampler inherited the lock's file descriptor. It is now started without it, and the script frees the lock on any exit.
- Bar (b) now also requires that forms are not keyed by a trunk code a kept id; the script prints that flag.
- On a terminate signal the trap runs after the kernel command in hand ends. That is the wanted order for the lock.

These three changes add stops and take none away, so the script read (`0b9dd5ee0834…`) and the script run (`b22278c51408…`) differ only in being stricter. The exit trap and the grade guard were tried on wick with a throwaway lock and with the host `dev-e` report.

What read 2 did not check, by its own list: the report fields outside the two source ranges it was given, the panel JSON shape, and how the kernel itself works out a frame (it read the host mirror). The first two I read in the source and tried on the host: probe 2 graded a host report through the same instrument, and the asked-turn count read all eight panels. The third is what bar (b)'s `equal` tests: the kernel's words against the host's, prompt for prompt.

## Pre-run review (the author, claude, 29 Nov 2026)

Passed:

- **Chain.** M2's headline is complete correct replies on one accepted saved model; today that is reader A, keyed by token id. `claude-447` closed before its gate G1: a reader with no token-id key, in a D11 artifact behind its own trunk, read on a fresh draw with a frame control and a no-memory control. This sheet is ORDER step 3 of `claude-451`: the kernels and the three controls on development panels, before a panel is drawn. The host probes before it are in PROBE.md. L-007, L-009 and L-010 are the lessons it answers to: the reads are compared word for word before any count is believed, the reader is read from the artifact's own bytes, and the no-memory control trains.
- **Tools and inputs.** Binaries, readers, the artifact, the key, TRAIN and eight panels are on wick and pinned in the script; each pin was checked when it was written and the script checks all 18 again. The discrete suite passed at this source with real nvcc (`613` passed, `0` failed). Nothing is built in the run.
- **Unlocks.** Written under the bar and the stop rule.
- **Fitness.** Read 2, with its notes written in.
- **Compute.** wick is Casey's own 4090: no rental, no lease, no pod. The run holds the labs' lock for its kernel commands, and runs none of them beside a compute process other than the owner's own server or with under `8,000` MiB free. `14,766` MiB were free when this was written.
- No milestone number moves.

No other lab has read this sheet.

TEST FITNESS: FIT - read 2, a fresh-context reader that is not the author (same lab, claude), with notes and no blocker; read 1 was NOT_FIT and its blocker is fixed above. No other lab has read this sheet.
