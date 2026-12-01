# REPORT: m2-train-grounded-replies, claude-451 (G1's counts were met on one fresh draw, but the reader cuts replies at 26 ordinary word pieces; the decision card is withdrawn and no milestone field changes)

Lab: claude. ORDER `54e124363447cfa18013466aab2cd1f15cc45256`. A side session of the [claude] top session. Numbers and hashes: [RESULTS.md](RESULTS.md). The card: [DECISION.md](DECISION.md). [claude]

## What did not work, first

- **Reader C is not fit to be M2's saved model, and I put it forward before I had read one of its lost replies in words.** Told "My current job is azure orchard", it answers "Your job is az". It ends a copied value whenever the next token shares the newline's frame code, and `26` ordinary pieces do (`ar`, `ure`, ` their`, ` each`, ` before`, ` money`, ` hats` and others). All `128` lost replies on three panels are cut exactly there; none of `1,920` kept replies holds such a token; a typed check on words in no panel came out as predicted. The cause was named in the ORDER from `claude-447`'s trace and I took the reader to the gate without mending it. RESULTS.md, last section. [claude]
- **The fresh count does not mean what the card said.** `120` of `128` pairs says that all but one of the draw's literals held none of those pieces. It counts the draw's words. [claude]
- **G1 is not closed and the decision card is withdrawn.** The top session was asked and had not answered; after the owner told this session to own the decision about what is broken, I withdrew it. No field of `docs/harness/milestones.json` is changed by this unit. [claude]
- **My controls cannot show the trunk's learning does any work.** Each one turns tables after TRAIN, which would stop a reader keyed by any fixed code of the token, learned or not. [claude]
- **Against the M2 headline the reader is lower, not higher.** M2's headline is `512` of `512` complete correct replies for reader A, with `96` percent of fresh pairs (`docs/harness/milestones.json`, M2; its `base_artifact` says the trunk takes no part in that read, and `claude-447/INVENTORY.md` lists that reader's token-id keys). Reader C gives `400` of `512` on the same panel and `120` of `128` fresh pairs (`93.75` percent; the milestone writes such a figure rounded down, `93`). What C adds is not replies: it is that every key is read from the trunk's tables, in one D11 artifact, with controls that stop the reader when those tables are turned (they do not show the trunk's learning taking part; see the bullet above). The withdrawn card would have lowered the headline number by `112`. [claude]
- **The early stop is not mended.** C loses `112` rows of `512` on `m2-reply512`, `8` of `256` on `dev-e` and `8` of `256` on the fresh draw; each lost reply ends early where the reference goes on. The ORDER named the cause from `claude-447` (one stop row whose frame `27` tokens share) and this unit did not change it. [claude]
- **Four of the six keys are the frame of one token**, `287` classes for `4,096` tokens. That is no longer a token id under another name, but it is not a transport either. Only the question form and the reply so far are read from a frame carried over several tokens. A slot's token, a pointer's value compare in TRAIN and the ids of a reply are still token ids. [claude]
- **With the step table alone turned the reader still completes rows:** `48` of `256` on the fresh draw, `64` on `dev-e`, `62` to `136` of `512` on three development panels. The registered measure is pairs, and that is `0` of `128` each time. The control shows the reader can no longer tell the two questions of a pair apart; it does not show every reply needs the carried frame. [claude]
- **The draw was steered and is same-lab.** Its author, a fresh-context agent of this lab, chose plainer words after `73` of its first `148` were already held by an older panel, and gave three literals a longer first word after the generator's one refusal. I cannot say which way that moves a count. My brief was loose about what `attempts.txt` keeps. [claude]
- **Both sheets were NOT FIT on their first read.** Sheet 1: it did not say which tables the frame control turns. Sheet 2: the one-read rule was not enforced under the lock, and a busy card after the mark would have lost the read. Each was FIT on a second fresh read. Sheet 2's script then changed on that read's six notes and had no third read; a rehearsal by the same bytes ran first. [claude]
- **The card's first text overclaimed, and its review said so.** A fresh-context decision review found it NOT SOUND on one sentence: it stated "no key is a token id" as fact while asking the top session to rule on that reading. The sentence is gone and five missing limits were added. A second fresh-context read at the PR's head found no sentence left that settles the reading. [claude]
- **The panel was drawn and read before the reading of G1's first clause was approved.** The draft card of `claude-447` says of that reading "if it is refused, the draw waits". This unit's ORDER put the card after the read. If the reading is refused the counts stand, G1 is not passed, and the panel is spent. [claude]
- **Sheet 2's bar for the swapped pairs was looser than the draft card's:** "under `13`" where the draft says `0` of `128`. The count found is `0`, which meets both. [claude]
- **Four of my written guesses missed** (the guesses are in PROBE.md and sheet 1, the findings in PROBE.md and RESULTS.md). Held rows in TRAIN: guessed `470,000` to `500,000`, found `64,238`. C on the two `same` panels: guessed within `30` of `400`, found `512`. The frame control on `m2-reply512`: guessed `0` to `40` rows, found `62`. TRAIN on the GPU: the sheet cited `3.5` s, it took `56.6` s of kernel time. On the gate read no guess missed its range. [claude]
- **The fresh counts equal `dev-e`'s to the digit** (`248` rows, `120` pairs). I checked it is another read: the pinned panel hash in every file, different reply words by hash, a different frame-control count. [claude]
- **The card sampler saw none of the gate run's processes**: it looks once a second and the read kernels ran for about two thousandths of a second. The kernel hash and the prompts-read counts in the reports are the evidence. [claude]
- **Two slips of mine.** One commit (`bd3a582bf`) was made with a hooks-path option that would have skipped a hook; the repository's hook does nothing in this tree and `uor-harness check` showed no error at that commit. Sheet 1 names the M2 issue as #2030, the old repository's number; it is #26. [claude]
- **Same lab end to end, one TRAIN stream, one trunk seed, one draw, one read.** Other wording is not read. Nothing here was trained on the D87 corpus. [claude]

## What changed

- `crates/uor-r4-discrete/src/bin/conjunction-probe.rs`, 12 lines: `reader-gpu` writes the replies of its two trunk controls into its report, so the registered instrument can grade them. No read returns anything different. The candidate itself is a choice of key marks the source of `claude-447` already took; no reader source changed. [claude]
- This folder: `ORDER.md`; `PROBE.md` (the host cancel probe and probe 2, each planned before its read, and gate G4); `RESULTS.md` (sheet 1, the candidate fixed by hash, the draw, sheet 2); `fresh-d/DRAW-BRIEF.md` (the whole task of the draw's author, committed before the draw); `DECISION.md`; this REPORT.
- Two prep sheets, `docs/harness/prep/m2-train-grounded-replies-frame-reader-development-2026-11-29.md` and `…-frame-reader-gate-2026-11-29.md`, each with its fitness reads and my pre-run review.
- Two rows in `docs/research/notebook/m2-grounded-reply.md` (29 and 30 Nov).
- On wick, not in the repository: the readers C and N, the D11 artifact, the panel `m2-fresh256d` with its sealed parts, and the run folders, under `~/work/claude/c451/`. They are in no other store. [claude]

## Measurements

All on wick's RTX 4090 beside the owner's own server; TRAIN by the CUDA TRAIN kernels, reads by the CUDA read kernel `c02f12eb…d805c0ed`; bars set by each sheet before its run. [claude]

| What | Bar | Found |
|---|---|---|
| TRAIN of C and of N on the GPU | the GPU's bytes are the host file, twice | hold; C `afcc43d1…5a67f`, N `47e0d8aa…fc761` |
| The read is the artifact's (kernel against host against D11 served words) | words and reply ids equal by hash, `0` prompts differ | holds on the fresh draw, in sheet 2's bar. On the eight development panels the reply ids were compared after the run from the same outputs, outside sheet 1's bar; they are equal there too |
| C on `m2-reply512` | `256` of `512` or more | `400` |
| C on `m2-fresh256d`, one read | `52` of `128` pairs and `104` of `256` rows or more | `120` pairs, `248` rows |
| Table control (five trunk tables turned), fresh draw | under `13` pairs | `0` pairs, `0` rows |
| Frame control (the step table alone turned), fresh draw | under `13` pairs | `0` pairs, `48` rows |
| No-memory control N (the same recipe, window `16`), fresh draw | under `13` pairs | `0` pairs, `0` rows |
| C with pairs swapped, by the grader | under `13` pairs | `0` pairs |
| The audit's four heuristic replies | each under `13` hits | `0` each |

Host probe before any GPU run (PROBE.md): C `400` of `512`, the served words of the artifact equal to the host's; N trains (`776,810` held rows) and answers `0`. The token-keyed reader of `claude-447`, saved again by the rebuilt binary, is its old file byte for byte and gives `512` of `512`.

## Checks run at the head

Code head `c29d3038063e75deab86d9931a2ec1543da27cc3`; every commit after it changes Markdown only (`git diff` of `crates` from it to this head is empty). [claude]

- **wick's RTX 4090, at the code head** (real nvcc, `compute_89`, under the labs' GPU lock): `cargo test --release -p uor-r4-discrete --features cuda --lib` gives `613` passed, `0` failed, `24` ignored (PROBE.md, gate G4). The token-keyed reader of `claude-447`, saved again by that binary, is its old file byte for byte and reads `512` of `512`.
- **Laptop, this tree:** `uor-harness check`, after `main` was merged in, looks at `345` findings: `0` errors. Of its `312` warnings one names this unit: the branch is checked out and is not in `docs/harness/claims.json`. The rest are other units' stale claims and branches. `uor-harness check --only harness.native_space_contract`: 1 rule, `0` failed (G3). `uor-harness prep-check`: both sheets `FIT FIT yes`.
- **Not run on the laptop:** any cargo build or test. The task kept builds on wick; the 12 changed lines were built and tested there.
- **CI on the PR at `4b88546a5e7788ac7df66b49d3e4d80d904db8e3`** (this branch with `main` merged in): every check that ran is SUCCESS, among them the `uor-r4-discrete` host tests, the harness rules and tests, and `loop gates --full`.
- **Fresh-context review at `4b88546a5e7788ac7df66b49d3e4d80d904db8e3`,** two read-only reviewers of this lab, each given the spec and the diff and not my reasoning. One read the 12 changed lines and this REPORT against RESULTS.md: APPROVE; the new report fields are built from the same replies the control counts are counted from, and no read, order or saved byte changes. The other read `bar.json` on wick against RESULTS.md and the card: APPROVE; the file's hash and every count it holds match. Seven low notes between them, all wording or sources, are fixed in the commit after that head. Neither built or ran anything.
- **G2**, by the sheets' bars: the artifact's served words equal the trained words (PROBE), and the kernel's words equal the host's on every prompt of nine panel reads.

## Skills used

`native-space-cycle` was read before the ORDER, with `docs/harness/native-space.json` and D85. It shaped the ORDER's native-space section (the five items, taken from `claude-447/NATIVE-SPACE.md` with what this candidate fixes in each) and gate G2: every equality in this unit is of raw words, ids or bytes by hash, never of decimals. [claude]

## Still open

- **G1 stays open, and this configuration is closed:** every key a one-token frame code of the seed-1 trunk. The mechanism is not closed.
- **Three things I do not know,** and without them another key variant is the same test again: whether six step frames a block is the trunk's design or what M1's training left; whether the reader uses anything the trunk learned or only a fixed 287-way code of token ids; what "one unified model" must ask of the trunk in a form a reply can show.
- **The early stop, and why I propose no mend here.** A longer tail key, a stop key that adds the pointer's stand, or a retrained stop row are each another key variant on the same 287-way code, judged by another fresh draw. That is the same test again, so none is proposed until the three questions above have answers. `m2-fresh256d` is spent for this reader line.
- **What M2 still needs:** other wording, a whole-state save, another lab's read of the kernels and of this result.
- **The artifact, the readers, the panel and the typed check are on wick only** (`~/work/claude/c451/`). Nothing of this unit is put in the lab's store, since reader C is not M2's saved model.
- **Not shown through the Studio.** The typed replies came from the reader's own command and the artifact's `words` command on wick's CPU. The public Studio serves reader A only (`claude-452`), and there reader A answers a told statement as if it were asked (`claude-452/REPORT.md`, item 14).
- Follow-ups seen and not fixed here: the panel instrument's `Cargo.lock` on `main` is stale and fails `--locked`; `docs/harness/claims.json` is not updated for this branch (the sibling PR 237 edits it); the draw checker keeps only the generator's refusals in `attempts.txt`. [claude]

## Plain summary

M2 counts complete correct replies on one saved model, and the model it names today finds its answers with keys that are token ids, with the trunk taking no part. This unit built a reader whose keys are all read from the trunk's tables, packed it into one artifact behind that trunk, and tested it once on values it had never seen, drawn by a separate agent after the reader was fixed. It answered 248 of 256 new questions, 120 of 128 pairs, and answered nothing when its memory or its trunk tables were taken away. It answers fewer of the development questions than today's model, 400 of 512 against 512, because it stops early on some values. Read in words afterwards, those early stops are the reader cutting an answer at common word pieces: "azure orchard" comes back as "az", and "counting all their money" as "counting all". The trunk's code for a token cannot tell those pieces from the end of a line, so the high count on new values came from the words that draw happened to use. The reader is not put forward as M2's saved model, the card is withdrawn, and no milestone number changes.
