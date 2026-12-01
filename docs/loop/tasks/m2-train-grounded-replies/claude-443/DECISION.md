# DECISION: the saved question reader as M2's saved model (`CHARTER.md` §5.1)

- **Lab:** `claude`, 21 Nov 2026 (UTC). Casey asked for this card in chat: "Write the card".
- **Milestone:** M2, issue #2030. **Native-space items:** [NATIVE-SPACE.md](NATIVE-SPACE.md).
- **Decision review:** recorded at the end of this card.
- **Authority:** §5.1: a status or scope change goes ahead on the lab's own whole-project decision review and is logged for Casey, who can reverse it. One part of this card is not the lab's to decide, because it reads §3.5 and §3.6; it is marked "for the owner" below. This card writes M2's `base_artifact` in `docs/harness/milestones.json`; only `headline.current` and `secondary[0].current` wait for his answer. [claude]

## What this card does not claim

- **M2 is not closed.** M2's own text asks for "one unified model". The reader and the trunk share an artifact and a vocabulary; the trunk's transported state takes no part in the read. [claude]
- **Wording transfer is not shown.** TRAIN is 20,000 synthetic cases a seed, drawn by `conjunction-probe m2-format` from the panel family's published wording (four statement openings, twelve questions, two reply openings). The fresh panel uses the same wording with other values and histories. So the result shows transfer to new values, which is where the last candidate fell from 437 of 512 to 0 of 128. It does not show a reply to a question phrased another way. [claude]
- **The development count is in-distribution.** `m2-reply512` is in the same wording family TRAIN was drawn from, so 512 of 512 there is expected and says little by itself; the last candidate had 437 of 512 there and 0 of 128 fresh. The fresh read is the informative one. [claude]
- **The TRAIN generator is this lab's, and its separation from the fresh panel is by construction, not by a check.** `m2-format` and `reader-grammar.json` were written by this lab (commit 658708b9a) from the panel family's published openings and the development inputs. TRAIN values are drawn from 2,534 whole-word tokens that no development case uses. The panel's fresh literals were not read, so a single pool token may also be a word of a fresh literal, and a whole fresh literal of two or more tokens appearing as a TRAIN value was estimated at about 5 in 10,000 a literal a seed, not measured (the sheet, lines 32–33). [claude]
- **TRAIN ran outside any D84-named CPU program.** §3.5 allows CPU training as development research in an owner-authorized, named, separately scanned module. `conjunction-probe` is not one. [claude]
- **Not trained on the corpus.** The reader was not trained on D87. Nothing here is evidence about the 1B-equivalent model. [claude]
- **CPU only.** TRAIN is a host count pass and every read was scored on a CPU (the laptop, aarch64 macOS; the replay also on wick's host, x86_64 Linux). No GPU ran. [claude]
- **Overwrites are not shown.** The fresh panel's inputs carry a history's two current records only. [claude]
- **The grade has a mapping this lab added.** The panel's labels accept the bare value; the reader replies in the asked role's opening, which the development labels accept. `--grade` removes that opening before the registered grader runs unchanged. [claude]
- **Same-lab review only.** The sheet's four fitness reads and this card's review are fresh-context readers of this lab. No other lab has read either. [claude]
- **One implementation.** Host, `wasm32-wasip1` and the D11 path compile one Rust source. No CI job builds the integer crate's `reader-serving` feature. [claude]
- **No reader ablation.** The reader is memory and nothing else, so with its rows removed it replies nothing. The controls are the panel instrument's four heuristic replies, scored check-only and not runs of the reader: `copy_first_stated`, `copy_last_stated`, `role_swap_distractor` and `best_constant_reply`, each 0 of 128 pairs. [claude]

## The decision (the lab's)

The lab selects, as M2's saved model, **reader A carried in a D11 artifact**: [claude]

| Part | Identity |
|---|---|
| Artifact | `uor-r4.lut-discrete-question-reader/1`, sha256 `604fcd03da9aa400a28756037e11fc5dce7bc95400ccac5c68a733c8d1a7e4dd`, 122,111,038 bytes |
| Reader inside it | `UORRDR04`, sha256 `44574adb84fd0c4cd30e8c182cf0f835b5d0348618b6b248b23c2c5742972c3c`, 35,574,650 bytes; TRAIN seed 1, tokens sha256 `bfbf5812…0bfc24`, read choices `pair open precise,across` |
| Parent inside it, unchanged | the seed-1 M1 artifact `seed1.d11`, sha256 `04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d`, 86,536,132 bytes |
| Replicate | reader B, TRAIN seed 2, sha256 `078dcfdc…810c2b`, in artifact `cf9bf6ee…adce1d` |

This card writes it into M2's `base_artifact`, with the note that the trunk takes no part in the read. The artifact is built by `question-reader-d11 pack` from files whose hashes are above; it is not committed (§3.13) and is on the laptop at `local/claude/d11-reader/`. [claude]

## The counts this model has

| Measure | Bar | Reader A | Reader B | Source |
|---|---|---|---|---|
| `m2-reply512`, replies token-for-token the reference (development) | 256 of 512 | 512 of 512 | 512 of 512 | sheet `docs/harness/prep/m2-fresh256-reader-read-2026-11-21.md`; report `local/claude/m2-fresh-sheet/dev-s1.json` (`count.exact` 512, `count.ended` 512) |
| `m2-fresh256`, pairs both complete and distinct | 52 of 128 | 128 of 128 | 128 of 128 | notebook row of 21 Nov, `docs/research/notebook/m2-grounded-reply.md`; one pre-registered read, the panel is spent for this line |
| `m2-fresh256`, rows complete | 104 of 256 | 256 of 256 | 256 of 256 | same row |
| Panel instrument controls on `m2-fresh256` (four heuristic replies, not reader runs) | below the bar | 0 of 128 pairs each | | `docs/labs/m2-fresh-heldout-panel/README.md` |
| Trained reader against the reader read from its file, raw step words | equal | 0 prompts differ | 0 prompts differ | [NATIVE-SPACE.md](NATIVE-SPACE.md) §3 |
| The same words and reply ids from the D11 artifact | equal | equal (`440d7cd0…`, `4554ffd9…`) | equal (`4c0a0ed4…`, `4554ffd9…`) | [NATIVE-SPACE.md](NATIVE-SPACE.md) §3 |
| `m2-reply512` answered from the D11 artifact, replies token-for-token the reference | 256 of 512 | 512 of 512 | 512 of 512 | `question-reader-d11 words … 48`: `replies_equal_to_reference` 512, 6,664 reply ids; `local/claude/d11-reader/words48-s{1,2}.json` |

All of it was measured on CPU. The development count is measured twice: from the reader file (reply limit 48) and from the D11 artifact itself (limit 48, last row; the hash rows used limit 64, and every reply ends before either limit, 6,664 ids in each run). The fresh count was read from the reader file before the artifact existed, and the panel is not read again. It carries to the artifact only because the artifact holds that file byte for byte under a SHA-256 binding and answers through the same source; that is an argument, not a second measurement. [claude]

## For the owner: does a CPU count stand as M2's headline

§3.5: a CPU program "may not substitute CPU output for a GPU qualification bar unless a later owner decision says so". §3.6: "panel scoring and milestone evaluation remain GPU research compute". The reader's TRAIN is a count pass of seconds on a CPU, and its replies are integer row reads on a CPU; there is no GPU kernel for either. Casey's 16 Nov goal names a model "that can be trained and served on this laptop". The lab does not read that as the later owner decision §3.5 asks for. [claude]

The same sections bear on TRAIN: it ran on a CPU outside any D84-named program. So the question to the owner is one: do this reader's CPU-trained, CPU-scored counts stand as M2's headline. The headline change is a proposal, and it is the one part of this card that waits: [claude]

| Field in `docs/harness/milestones.json`, M2 | Now | Proposed |
|---|---|---|
| `headline.current` | 0 | 512 |
| `secondary[0].current` (fresh, percent) | 0 | 100, with the note kept and extended: "new values, same wording as TRAIN; read from the reader file the artifact carries byte for byte; fresh acceptance in other wording remains unqualified" |
| `status` | in-progress | in-progress (unchanged) |

If the answer is no, the counts stay in the notebook as development research and the unit that moves the headline is a GPU reader held to the replay's word streams. Neither answer stops the work below. [claude]

**Answered, 21 Nov 2026 (UTC), Casey in chat, to the question "Do the reader's CPU-trained, CPU-scored counts stand as M2's headline (512 of 512 dev)?": "No, GPU first".** The proposed counts are withdrawn. `headline.current` and `secondary[0].current` stay 0. The counts above stay in the notebook as development research. The next unit is a GPU reader: the read, then TRAIN, as CUDA kernels on wick's 4090, each held bit for bit to the host word streams of [NATIVE-SPACE.md](NATIVE-SPACE.md) §3, and the M2 counts scored from it under a sheet with a non-author FIT (§4.5). [claude]

## The GPU count, 21 Nov 2026 (UTC)

What this does not show, first [claude]. `m2-reply512` is a development panel in the wording TRAIN is drawn from, and this reader line was developed on it; the host reader already answered it 512 of 512 and the GPU path was already equal to the host in finite kernel tests, so the count was expected and is not a blind result. It says nothing about fresh transfer: the fresh number stays 0 and `m2-fresh256` was not read. The trunk takes no part in the read. The GPU TRAIN is about 27 times slower than the host, and the host orders its launches. The two fitness readers are the same lab; no other lab has read the sheet.

Sheet: [`m2-reply512-gpu-reader-2026-11-21.md`](../../../harness/prep/m2-reply512-gpu-reader-2026-11-21.md), FIT on its second non-author read, pushed (commit f526662d1) before the run. Run: wick, RTX 4090, `runs/conj/gpuscore1/`, binary `conjunction-probe-v39` (`d863d3e8…a6e1b8`), every input sha256 as pinned.

| | Reader A (seed 1) | Reader B (seed 2) |
|---|---|---|
| GPU TRAIN: bytes are the host file; same on a second run | yes (`44574adb…972c3c`); yes | yes (`078dcfdc…810c2b`); yes |
| GPU TRAIN kernel time; host TRAIN | 55.0 s; 2.0 s | 54.8 s; 2.0 s |
| Prompts read on the GPU; GPU read equal to the host | 512 of 512; yes | 512 of 512; yes |
| Replies equal to the reference, id for id (`gpu_count.exact`) | **512 of 512** | 512 of 512 |
| Replies ending on EOS | 512 | 512 |
| Control: each reply against the next prompt's reference | 0 of 512 | 0 of 512 |

Result against the sheet's bar: PASS for reader A (bar 256 of 512); reader B agrees. Decision [claude]: the owner's condition ("No, GPU first") is met for the development count, so M2's `headline.current` is set to 512, reader A's count. `secondary[0].current` stays 0 and `status` stays in-progress. This is reversible by the owner; it is logged on #2030. A fresh-context decision review of this change (same lab) returned SURVIVES with no required fix. §4.3 asks for a fresh transfer number beside a development gain: the only fresh read of this reader line was scored on CPU and its panel is spent, so a GPU-scored read of a newly drawn panel is owed and is item 2 below.

### The order-free TRAIN as the GPU trainer, 21 Nov 2026 (UTC)

What this does not show, first [claude]. No milestone number moved: the headline was 512 and is 512. The panel is the same development panel, and this reader had read it twice under no sheet before the sheet was written, so the count was known. Nothing here is a fresh read. The host still finds the reply runs and pair positions.

Under the sheet [`m2-reply512-gpu-free-reader-2026-11-21.md`](../../../../harness/prep/m2-reply512-gpu-free-reader-2026-11-21.md) (FIT with notes on one non-author read, same lab), run `runs/conj/gpuscore2/` on wick, binary v42 [claude]: reader A's order-free file written on the GPU is the host's order-free file byte for byte (`9db7e834…e1227b`), the same on a second run and with the replies reversed; `512 / 512` replies equal the reference, `512 / 512` prompts read on the GPU, GPU read equal to the host, control `0 / 512`. Reader B (`ce961568…b89578`): the same counts. GPU TRAIN kernel time 1.15 s and 1.16 s in 48 launches each (the in-order rule: 55 s, 8,042 launches). Every input and both host files carried the sheet's pins.

Result against the sheet's bar: PASS. Decision [claude]: the order-free TRAIN (two passes) is the GPU trainer of the M2 reader from here on, and reader A's order-free file is the saved reader that later sheets train and read. The in-order reader of the section above remains the reader the 512 was first counted on; both give 512 of 512. Reason: the in-order rule's launch count grows with the stream and it gave no result on the corpus-worded stream, where the order-free rule wrote the host's file in 9.5 s. Cost to undo: none; the in-order kernels and their sheet are unchanged. This choice changes no bar, status or scope.

### The fresh number from a second draw, 21 Nov 2026 (UTC)

What this does not show, first [claude]. The panel read here, `m2-fresh256b`, is not the panel `milestones.json` names (`m2-fresh256`); that one was read once by this reader line on a CPU and is spent. `m2-fresh256b` is a second draw from the same instrument and construction: new literals, drawn by a fresh-context agent of this lab, not by another lab. The values are new; the wording is the wording TRAIN is drawn from, so transfer to other wording is unmeasured. The reader control (reader N, a TRAIN of one case) was not run: its GPU TRAIN stopped on "no form was seen eight times". The trunk takes no part in the read, so this is not one unified model. The host still finds the reply runs and pair positions for TRAIN, and reads every prompt as the parity reference. The 4 and 2 incomplete rows were not read by cause, because the panel stays sealed from the reader's author; the grader's counters say only that every reply ends on EOS and carries its opening. The sheet's fitness read was same-lab.

Under the sheet [`m2-fresh256b-gpu-reader-read-2026-11-21.md`](../../../../harness/prep/m2-fresh256b-gpu-reader-read-2026-11-21.md), committed before the run (commit `6348d3858420c242999dda9ef60eebfcd99eb192`), run `runs/conj/gpufresh1/` on wick, binary v43 [claude]:

| Measure | Bar | Reader A (`9db7e834…e1227b`) | Reader B (`ce961568…b89578`) |
|---|---|---|---|
| `m2-fresh256b`, pairs both complete and distinct, GPU-written replies | 52 of 128 | 124 of 128 | 126 of 128 |
| `m2-fresh256b`, rows complete | 104 of 256 | 252 of 256 | 254 of 256 |
| GPU TRAIN bytes are the pinned file, and the same on a second run | true | true | true |
| `reader-gpu` exit 0, `equal` true, prompts read on the GPU | 256 of 256 | 256 of 256 | 256 of 256 |
| Grade output's reader, inputs, labels, panel and literals sha256 against the pins | equal | equal | equal |
| Swapped-pair check of the grading path | 0 of 128 | 0 of 128 | 0 of 128 |
| Reader control N | under 13 of 128 | not run | not run |

Result against the sheet's bar: PASS, reader control not run. The reported numbers are the lower of the two readers: 124 of 128 pairs, 252 of 256 rows.

Why this is not a CPU-scored count under the owner's "No, GPU first" [claude]. The tables were written by the GPU TRAIN kernels and are byte for byte the pinned reader file. Every reply id was written by the GPU read kernel, and all 256 prompts were read to their end on the GPU. The laptop's CPU ran the panel instrument only: it decodes each reply, strips the asked role's fixed opening, re-encodes the rest and compares it with the sealed labels. It computes no part of a reply, and nothing in that path can raise a count above what the kernel wrote. The host read that `reader-gpu` also runs is the parity reference; the graded replies are the kernel's. §3.6 says "panel scoring and milestone evaluation remain GPU research compute"; read to the letter, a comparison on a CPU is panel scoring. Treating a deterministic comparison of GPU-written ids as inside §3.6 is this lab's reading of the section, not a change to it, and the owner can reverse it on #2030.

The decision [claude]. The sheet says a PASS unlocks this question and does not answer it. The change to `docs/harness/milestones.json`, M2:

| Field | Now | Set to |
|---|---|---|
| `secondary[0].current` (fresh, percent) | 0 | 96 (124 of 128 pairs, the lower reader, rounded down) |
| `secondary[0].note` | "Fresh acceptance remains unqualified; M1 does not establish complete replies." | "96 = 124 of 128 pairs on m2-fresh256b, not the registered fresh_panel m2-fresh256; a second draw of the registered construction with new values, read once under a sheet by GPU-trained readers whose replies a GPU kernel wrote (claude-443 decision card, 21 Nov 2026), graded on the laptop CPU by a deterministic comparison of the kernel's ids with the sealed labels (the lab's reading of §3.6; the owner can reverse it on #2030). Same wording as TRAIN; the drawer was a fresh-context agent of the same lab; the one-case reader control was not run; the trunk takes no part. Fresh acceptance in other wording remains unqualified; M1 does not establish complete replies." |
| `fresh_panel` | m2-fresh256 | m2-fresh256 (unchanged; the registered panel stays the registered panel) |
| `headline.current` | 512 | 512 (unchanged) |
| `status` | in-progress | in-progress (unchanged) |

- **Reason.** The fresh number has stood at 0 since the previous candidate fell from 437 of 512 to 0 of 128 on a fresh draw. This reader was fixed first, the panel was drawn after, by an agent that never saw the reader, and it was read once. The bar is the one the owner registered for `m2-fresh256` (#2030, comment 6350135678). The count comes from the GPU path the owner asked for. The number is recorded with its limits in the field's own note, so the field does not claim more than the run shows.
- **Turned down.** Leaving the field at 0 until another lab draws a panel: the field would omit what was measured, and another lab's draw remains open as an audit (§5.5) with a new draw, which this card invites. Setting 100 or the row percentage (98): the registered bar is the pair count, and the lower reader's pair count is 124. Changing `fresh_panel` to the second draw: the registered name is the owner's record of which panel the bar was set on. Closing M2: items 1, 3, 4 and 5 of the list below are open, and wording transfer is unmeasured.
- **Cost to undo.** Low: one number and one note. No run depends on either. Casey can reverse it on #2030.

What changes in the list below: item 2 is met in part (a panel drawn fresh, read on the GPU, with the panel's four heuristic controls, and the pair metric standing in for a shuffled-role control); the wording half of item 2 and a reader-level no-memory control remain open. Reader N could never have run: a TRAIN of one case cannot see a form eight times, which the sheet did not foresee. The next sheet needs the smallest control that does train (L-010).

Decision review of this section [claude]. A fresh-context reader of this lab, read-only, given this section at commit `8fb441674611b12f7aeb4c01397ee0749456a171`, the sheet, the M2 entry, the notebook row, the four grade files (counts and hashes only) and the grader's code, and none of the reasoning behind it. Verdict: **SURVIVES-WITH-FIXES**, wording only; it found the number 96, its arithmetic and the lab's standing to set it (§5.2: a measured value, not a bar, status or scope) to hold, and the table to match the grade files and the sheet's pins. Its fixes, each made in the text above: the note now says the grade ran on the laptop CPU and that counting it as GPU scoring is the lab's reading of §3.6; the note now opens by saying the panel is not the registered `m2-fresh256`; "misstate" is now "omit"; the pair metric "stands in for" a shuffled-role control; reader N's control is named as one that could not run. Not checked by the reviewer: wick's outputs (GPU TRAIN byte equality, `equal`, the pins, the v43 binary), the panel sha256 against step 2's record, commit ancestry, and the body of the registered grader. It ran no build or test. With the fixes made, the change to `milestones.json` is applied in the same commit as this paragraph.

## The unit's development reader, 22 Nov 2026 (UTC)

Casey asked for this section in chat: "Write adoption card". It changes a status of this unit, which reader its later rows and sheets train and read, so it is a decision card (§5.1). It writes no field of `docs/harness/milestones.json`. [claude]

What this does not claim, first [claude].

- **No milestone number, and no change to M2's saved model.** `base_artifact` stays reader A in its D11 artifact (`604fcd03…a7e4dd`), `headline.current` stays 512 and `secondary[0].current` stays 96. Those counts belong to readers A and B (`44574adb…`, `9db7e834…`, `ce961568…`). They do not carry to the reader adopted here, and this section does not say they would.
- **No fresh read.** `m2-fresh256` and `m2-fresh256b` are spent and neither reader below was read on them. Every count below is on a development panel this lab made, in this lab's wording, read many times while the read was being built. None is blind.
- **Not a sheeted read.** The counts are notebook rows (finite kernel tests and host checks), not reads under a prep sheet with a non-author FIT.
- **The routed read is not all in the kernel.** Every reply id is written by the GPU read kernel, but the frame, the placement of the kept questions and the route are chosen on the host from the kernel's replies.
- **The read needs a second file, counted from the D87 corpus.** The reworded job questions are placed by a table of word kinship (`2c1c0f5c…`, 8,311,544 bytes), counted on wick's host CPU from a slice of 268,433,031 of the corpus's 1.0096B tokens. It holds corpus n-grams, stays on wick and is in no artifact. Its thresholds (window 16, least 8, longest 6, four times chance) were not varied.
- **No D11 artifact holds this reader,** no whole-state save, and the trunk takes no part.
- **The gain is three job questions in other words, on one TRAIN draw.** Home questions in other words (`address`, `hometown`, `place of residence`, `house`, `current residence`) are placed by nothing tried in rows 50 to 57 and stay unread. Two relation panels stay 256 of 512.
- **No panel was held out.** The 1,024 rows gained are all on the four panels the wording TRAIN of row 43 and the reads of rows 44 to 52 were built on.
- **The frames are brittle to wording.** A home wording that shares a head word with the job statements lost 1,702 exact replies (12,544 to 10,842 in row 55, traced in row 56), and a head piece that also begins a value cut the value (row 57). The reader adopted is the one those rows left standing, not one shown to be safe from the next wording.
- **Same-lab review only.**

### The decision (the lab's)

Reader `68cacae1…`, with its one-step joined kin table, takes the place of reader `5aa32190…` as the reader this unit trains from and reads in later rows and sheets. [claude]

| Part | Identity |
|---|---|
| Reader adopted | `UORRDR`, sha256 `68cacae174640dd0d04a7616afbe1c14361455cb4c1ed09768b29841196b5ccd`, 34,529,502 bytes; wick `runs/conj/trunkkey12/m2ws-free.uorrdr`; TRAIN 20,000 examples, seed 1, read choices `precise,across,free2,stay` (row 44) |
| Its kin table | sha256 `2c1c0f5cce0ec8cfe3bd43690d5b1cb7412f7a14548b726b473e3e95a686a0ea`, wick `runs/kin/t9/stay-all1.uorkin` (rows 48 to 52) |
| Reader it replaces | sha256 `5aa321909e417419bb291905425be196856d08c86e756d44576afb774e60f46b`, 34,426,424 bytes; wick `runs/conj/trunkkey6/m2-free.uorrdr` (row 33); kin table `2d21b8f8…49bb71` |
| M2's saved model | unchanged: reader A in D11 artifact `604fcd03…a7e4dd` |

### The counts

Both readers read by one binary (`conjunction-probe-v64`, `dc8624bf…`), the routed read with the rule of row 59, reply limit 48, on the same 35 development panels (17,664 rows); runs `runs/conj/trunkkey29` (adopted) and `runs/conj/trunkkey30` (replaced) on wick. [claude]

| Measure | `5aa32190…` (replaced) | `68cacae1…` (adopted) |
|---|---|---|
| Replies token for token the reference, 35 panels | 11,520 of 17,664 | 12,544 of 17,664 |
| Replies left unread | 4,608 | 3,584 |
| `m2-reply512` (`data/m2fmt/panel.json`, `40e12f87…`), development | 512 of 512 | 512 of 512 |
| `qrel-v1`, `srel-v1`, `same-work` (512 rows each) | 256 exact, 256 unread each | 512 of 512 each |
| `work-asked` (256 rows) | 0 exact, 256 unread | 256 of 256 |
| The other 31 panels | equal, reply for reply | equal, reply for reply |
| Rows where the replaced reader is exact and the adopted one is not | | 0 |
| Six `untold` controls (the asked statement is not told) | 512 of 512 unread each | 512 of 512 unread each |
| `swapped`, `swapped-qrel`, `lead-960` | 0 exact, 0 unread each | 0 exact, 0 unread each |
| Routed read with every reply from the GPU kernel, equal to the host | 35 of 35 runs | 35 of 35 runs |
| GPU TRAIN writes the host file's bytes, the same on a second run | not checked again for this card | row 44, not run again for this card |

The 1,024 rows that differ are the whole difference: on each of them the replaced reader leaves the reply unread and the adopted one gives the reference. `swapped` and `swapped-qrel` are controls whose references a reader that reads the asked statement must miss, so 0 is the expected count. `lead-960` is 0 for both readers; why is not derived again here (row 34 made the panel). [claude]

### Reason, alternatives, cost to undo

- **Reason.** Since row 44 the unit's rows have read `68cacae1…`, and since row 55 they say it and its one-step joined table "stay the ones read", while the record still names `5aa32190…` the unit's reader. On the panels the unit has, the adopted reader gives every reply the replaced one gives and 1,024 more, with no reply lost and none given wrong that was left unread. The record should name the reader the work uses. [claude]
- **Turned down.** Writing `68cacae1…` into M2's `base_artifact`: it has no D11 artifact, no sheeted read and no fresh read, the fresh number 96 was measured on readers A and B and cannot be measured again on spent panels, and its read needs a corpus table no artifact holds. Leaving `5aa32190…` named: it is no longer what the rows read. Adopting the later readers `e7044535…` or `590544e8…`: the first loses 1,702 replies and the second reads nothing more (rows 55, 57). [claude]
- **Cost to undo.** None now: both reader files, both tables and both runs are kept on wick, and no number in `milestones.json` rests on the choice. Rows written after this one would need reading again with `5aa32190…`. Casey can reverse it on #2030. [claude]

### What this reader still needs before it could be M2's saved model

1. A sheeted GPU read of `m2-reply512` with a non-author FIT (§4.5). **Met, 22 Nov 2026 (UTC):** under the sheet [`m2-reply512-gpu-stay-reader-2026-11-22.md`](../../../../harness/prep/m2-reply512-gpu-stay-reader-2026-11-22.md) (FIT with notes, one non-author read, same lab), run `runs/conj/gpuscore3` on wick, PASS: GPU TRAIN writes the pinned reader's bytes, the same on a second run; the routed read with every reply from the read kernel gives 512 of 512, equal to the host, control 0 of 512 (notebook row 61). The count was known before the run and no prompt of this panel is read again routed, so this is a check of the path and not evidence for the reader's gain. Recording it is the sheet's registered consequence; it changes no bar, status or scope and no field of `milestones.json`, and had no review of its own. [claude]
2. A freshly drawn panel, in wording that is not this lab's, read once, with a no-memory control that does train (L-010). **Not met, 22 Nov 2026:** a first read toward it, under the sheet [`m2-fresh256c-reworded-gpu-read-2026-11-22.md`](../../../../harness/prep/m2-fresh256c-reworded-gpu-read-2026-11-22.md) (FIT on a second same-lab read after a first found a blocker), run `runs/conj/freshc1` on wick, is Not PASS: with statements and question in the author's words the reader gives 112 of 256 rows and 0 of 128 pairs (bar 52), no job question in new words is answered, and 86 replies are the other role's. In the grammar's wording on the same new values it gives 256 of 256 and 128 of 128. The panel's author was a fresh-context agent of this lab, so the clause "not this lab's" is open whatever the count, and the panel is spent (notebook row 63). The item stands as written.
3. A D11 artifact that holds the reader and whatever the read needs of the kin table, or a read that needs no table.
4. The frame, placement and route chosen in the kernel.
5. Another lab's read of this section.

### Decision review of this section

A fresh-context reader of this lab, read-only, given this section at commit `f371992dea2e418738e2ef8bf0b1e158b839e856`, the two run logs and their scripts, the notebook rows and the M2 entry, and none of the reasoning behind it. Verdict: **SURVIVES-WITH-FIXES**, wording only. It summed both logs itself and found the totals (11,520 and 12,544 exact, 4,608 and 3,584 unread), the four panels that differ and their 1,024 rows, the 31 equal panels, the 0 rows lost, the nine controls and 35 of 35 kernel runs for each reader to hold; it found the decision inside the lab's authority and no `milestones.json` field touched or implied. Its fixes, each made in the text above: the cost to undo is none now and not later; the limit that no panel was held out is added; the adopted reader's GPU TRAIN cell says it was not run again. It stopped at its context limit. Not checked by the reviewer: every sha256 and file size, the `m2-reply512` row under that name (the logs call the panel `dev`), the M2 entry, the kin table's figures, and rows 55 to 57. Of these the author checked, and no second reader has: the five sha256s and three sizes against `sha256sum` and `ls` on wick in this session, `dev` as `data/m2fmt/panel.json` `40e12f87…`, and the sentence about rows 44 and 55, which the author corrected from "row 53". [claude]

A second fresh-context reader of this lab, read-only, given the section at commit `e998c8859eff0f13822f2c523feaf3ad679c8f71` and asked only for what the first did not reach. Verdict: **CONFIRMED-WITH-FIXES**, one quotation. Against `sha256sum`, `stat` and the runs' own JSON on wick it found both reader hashes and sizes, both kin table hashes and the adopted table's size, the binary and the panel `40e12f87…` to match the table, each run to name the reader and table the card says it read, and `m2-reply512` 512 exact for both. It found the M2 entry at 512 and 96 with `base_artifact` `604fcd03…a7e4dd`, and `milestones.json` in no diff of this section. Of the notebook it confirmed row 44 (the adopted reader's TRAIN and read choices), row 52 (the slice and the four thresholds), row 56 (1,702), row 57 (`590544e8…` equal on 35 panels; home questions "placed by nothing tried"). Its fix, made above: the rows say the reader and its table "stay the ones read", from row 55; the card had quoted words no row holds. It also noted that row 55 gives the fall as 12,544 to 10,842 and row 56 the figure 1,702; the citation above now says so. Not checked by either reviewer: that row 33 introduces `5aa32190…`, and rows 48 to 51 as sources of the kin table. [claude]

## The unit's kin table, 23 Nov 2026 (UTC)

Casey asked for this section in chat: "Adopt table first". It changes a status of this unit, which kin table and which binary its later rows and sheets read the development reader with, so it is a decision card (§5.1). It writes no field of `docs/harness/milestones.json`. [claude]

What this does not claim, first [claude].

- **No milestone number, and no change to M2's saved model.** `base_artifact` stays reader A in its D11 artifact (`604fcd03…a7e4dd`), `headline.current` stays 512 and `secondary[0].current` stays 96.
- **The reader does not change.** Reader `68cacae1…` stays the unit's development reader, byte for byte. Only the second file its routed read asks, and the binary that reads it, change.
- **The gain on development panels is one question on one panel.** 256 rows of `qrel2-v2` (`What is my hometown?`) go from unread to exact. The other 34 panels are token for token as before. `What is my address?` stays unread.
- **No blind read.** The table was counted, and its rule chosen, on the development panels: the rule kept is the second tried, picked after the first was read on them (row 62). The only read on wording this lab did not write is on `m2-fresh256c`, whose sheet named the card's table as the counted one and this table as "beside, no bar"; that panel is spent, and its author was a fresh-context agent of this lab. A beside count registers no bar and passes nothing.
- **On that panel the unit's bar is still missed.** With this table the arm with statements and question both reworded gives 155 of 256 rows and 34 of 128 pairs (bar 104 rows and 52 pairs); the card's table gave 112 and 0. Whether the replies that are not complete are the other role's was not counted for this table (the `--swap-pairs` grade was run for the card's table only, 86).
- **One cause of row 64 is met, two are not.** This table reads `What did I say my trade was?` right; `What kind of work am I in?` and `Which place did I say I call home?` are not traced to the table and are unchanged with it (rows 64, 65; row 65 leaves untraced which count places the home question at the job).
- **The table is larger and its second family is noisier.** 9,621,712 bytes against 8,311,544; 385,897 grams. It counts kin for seven words of the kept questions beside the statement words, and one of them, `of`, takes 8,842 grams a word at a time. No panel tests a question whose kin is a question word that asks of the other statement.
- **Still a second file counted from the D87 corpus,** on wick's host CPU from the same slice of 268,433,031 tokens, with the same four thresholds, not varied. It stays on wick and is in no artifact. Item 3 below ("a D11 artifact that holds the reader and whatever the read needs of the kin table") is no nearer.
- **Item 1 above was met with the table replaced here.** The sheeted read of `m2-reply512` (row 61) used `2c1c0f5c…` and binary v64. With this table and binary v66 the same panel gives 512 of 512, kernel equal to host, as a notebook row (row 62), not under a sheet.
- **Same-lab review only.**

### The decision (the lab's)

Kin table `d423ba0b…`, read by binary `conjunction-probe-v66`, takes the place of table `2c1c0f5c…` and binary v64 as what this unit's later rows and sheets read reader `68cacae1…` with. [claude]

| Part | Identity |
|---|---|
| Reader | unchanged: sha256 `68cacae174640dd0d04a7616afbe1c14361455cb4c1ed09768b29841196b5ccd` |
| Kin table adopted | sha256 `d423ba0b927f71d65f84fb62300b03ed8a85dcc53f32e9d6616d192460141ebf`, 9,621,712 bytes, wick `runs/kin/t15/asked-all.uorkin` (row 62) |
| Binary that reads it | `conjunction-probe-v66`, sha256 `95aee646a92eb467e843cfb9ec772da099d52f052c655d1116cfcd3063a82139`, built on wick for row 62 from the source of commit `309bf7f5d`; not built again for this card |
| Kin table it replaces | sha256 `2c1c0f5cce0ec8cfe3bd43690d5b1cb7412f7a14548b726b473e3e95a686a0ea`, 8,311,544 bytes, wick `runs/kin/t9/stay-all1.uorkin`; binary v64 `dc8624bf…` |
| M2's saved model | unchanged: reader A in D11 artifact `604fcd03…a7e4dd` |

### The counts

Reader `68cacae1…`, routed read, reply limit 48. Development: the 35 panels of the section above (17,664 rows), run `runs/conj/trunkkey33` (adopted) beside the kept replies of `runs/conj/trunkkey29` (replaced), on wick. Spent panel: run `runs/conj/freshc1`, every reply from the GPU read kernel, graded by the panel's instrument. [claude]

| Measure | `2c1c0f5c…`, v64 (replaced) | `d423ba0b…`, v66 (adopted) |
|---|---|---|
| Replies token for token the reference, 35 panels | 12,544 of 17,664 | 12,800 of 17,664 |
| Replies left unread | 3,584 | 3,328 |
| `qrel2-v2` (512 rows) | 256 exact, 256 unread | 512 of 512 |
| The other 34 panels | | equal, reply for reply |
| `m2-reply512` (`dev`), development | 512 of 512 | 512 of 512 |
| `untold2-v2` control (the asked statement is not told) | 512 unread | 512 unread |
| Routed read with every reply from the GPU kernel, equal to the host | 35 of 35 runs | 35 of 35 runs |
| `m2-fresh256c` (spent), statements and question reworded: rows complete, pairs | 112 of 256, 0 of 128 | 155 of 256, 34 of 128 |
| `m2-fresh256c`, question alone reworded | 78, 0 | 121, 0 |
| `m2-fresh256c`, statements alone reworded | 171, 43 | 171, 43 |
| `m2-fresh256c`, the grammar's wording | 256, 128 | 256, 128 |
| `m2-fresh256c` controls `untold`, `swapped`: rows complete | 0, 0 | 0, 0 |

### Reason, alternatives, cost to undo

- **Reason.** On the 35 development panels the adopted table gives each reply the replaced one gives, and 256 more. On the spent panel `m2-fresh256c`, whose author was a fresh-context agent of this lab, it gives 43 more rows and 34 more pairs: the two tables' replies differ on 43 rows of each arm with the question reworded and on none of the other two arms, and the rows complete rise by 43 on each, so no complete reply is lost there either. No control moves. Row 64 traced one of three job-question losses to the replaced table. Later rows that change what `asks` counts should start from the table that does not make that error. [claude]
- **Turned down.** Leaving `2c1c0f5c…`: it routes the pieces of `trade` to the home. Waiting for a fresh panel to choose between the tables: a panel in wording that is not this lab's needs an author this lab does not have (item 2), and the choice costs nothing to undo. Writing either table into M2's `base_artifact`: as in the section above. [claude]
- **Cost to undo.** None now: both tables, both binaries and both runs are kept on wick, and no number in `milestones.json` rests on the choice. Rows written after this one would need reading again with `2c1c0f5c…` and v64. Casey can reverse it on #2030. [claude]

### Decision review of this section

A fresh-context reader of this lab, read-only, given this section at commit `d91593f4570d7062ce899e66c9ab667e6933b821`, the run log and script of row 62, the grade log and script of row 63, notebook rows 62 to 65, the M2 entry and read-only `sha256sum` and `stat` on wick, and none of the reasoning behind it. Verdict: **SURVIVES-WITH-FIXES**, wording in three places. It summed the 35 host lines itself and found 12,800 exact against 12,544, `qrel2-v2` the one panel that differs (256 to 512), the other 34 equal, `dev` 512 both ways and 35 of 35 kernel runs equal; it found every `m2-fresh256c` figure in the grade log with the right table under the right prefix, and the `--swap-pairs` grade for the replaced table only; both table hashes and sizes, both binaries and the reader on wick; `milestones.json` in no diff and M2 at 512 and 96; row 62's "second tried", the sheet's "beside, with no bar", and rows 61 and 64 as cited. It found the decision inside the lab's authority. Its fixes, each made above: the reason said "on every panel" and "no reply is lost" where only totals had been compared on the spent panel; it called that panel "the one panel not in this lab's wording" though its author was an agent of this lab; and the limits said two questions are "routed by words of the reader, not by the table" where row 65 leaves one untraced. After the review the author compared the two tables' replies on the spent panel row by row (43 rows differ on each arm with the question reworded, none on the other two) and wrote that in; no reviewer has checked it. Not checked by the reviewer: the unread totals and `untold2-v2` unread (its script read the wrong field), 8,842, 385,897 and the seven question words, the slice and thresholds, and that v66 was built from `309bf7f5d`. Of these the author checked against the log of row 62: the unread totals 3,328 and 3,584, `untold2-v2` at 512 unread both ways, 385,897 grams, 8,842 and the seven words. The build of v66 from that commit rests on the run script and is not checked again. [claude]

## What M2 still needs before it can close

1. The reader keyed by the trunk's transported state, so the artifact holds one state and not two tables (D85; M2's "one unified model").
2. A panel in wording the reader was not trained on, drawn fresh (§4.3), with the no-memory and shuffled-role controls of [claude-409's bar](../../written-state-count-model/claude-409/DECISION.md) R.
3. A whole-state save, so TRAIN continues from the file.
4. Another lab's read of the sheet and of this card.
5. CI on PR #4136, the full discrete suite, and a CI job for `reader-serving`. [claude]

## Reason, alternatives, cost to undo

- **Reason.** M2's headline has stood at 0 because no saved model was selected. This is a saved model with a lossless file, a replay check, a D11 carrier, the development bar met and the fresh bar met on a sealed panel read once under a sheet written first. The previous candidate failed exactly the fresh read this one passes. [claude]
- **Turned down.** Closing M2 on these counts: the model is not unified and wording transfer is unmeasured. Moving the headline without the owner: §3.5 and §3.6 as written. Leaving the model unselected until a GPU reader exists: the selection and the remaining list are useful now, and cost nothing to reverse. Selecting the bare reader file: M2's text asks for D11. [claude]
- **Cost to undo.** Low. The selection is one field; the proposed counts are two numbers. No run depends on either. [claude]

## Decision review

A fresh-context reader of this lab, read-only, given this card at commit 931323ff5ff7877ca6048f4c373f83b0c933f626 and the files it cites, and none of the reasoning behind it. Verdict: **SURVIVES-WITH-FIXES**. It found the §3.5 and §3.6 deferral correctly placed, and the selection sound as a selection ("unified" is a closing condition). Its eight findings, each fixed in this text: [claude]

1. The card said both that nothing in `milestones.json` changes and that `base_artifact` is replaced. Fixed: the card writes `base_artifact` with the trunk note; only the two counts wait.
2. "The same 512" for the artifact was inferred across runs at different reply limits. Fixed by measuring it: the artifact answers `m2-reply512` 512 of 512 at limit 48.
3. Proposing 100 for a field labelled "genuinely fresh" overstated it. Fixed: the proposed value keeps and extends the field's note.
4. The card did not say whether TRAIN ran under a D84-named program. It did not; that is now a stated limit and part of the question to the owner.
5. The TRAIN generator's authorship and its separation from the fresh panel were not stated. Now stated, with what was estimated and not measured.
6. The development count is in-distribution. Now said.
7. Two of the panel's four controls were listed, without saying they are not reader runs. Fixed.
8. The notebook row of 21 Nov says there is no D11 export. A dated follow-up row is added; the old row is not edited.

Not checked by the reviewer: the `m2-format` generator against the panel generator (the panel's literals are sealed from this line), reader B's local reports, and the sheet's full text. [claude]
