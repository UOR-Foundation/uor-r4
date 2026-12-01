# REPORT: m2-train-grounded-replies, claude-447 (closed before G1: no reader without a token-id key was gate-read)

Lab: claude. ORDER `b663df2bf06fa1304bbe4bf50094d27d81358eea`. Closed on the owner's
"Land PR 4136 first" (28 Nov 2026). The PR also holds claude-443's reader and decision card and
claude-446's closed inventory; this REPORT is claude-447's. [claude]

## What did not work, first

- **G1 was not reached.** No reader without a token-id key was built into a D11 artifact or read
  from one, and no new fresh panel was drawn. Step 5 of the ORDER was not done. After step 4 the
  unit followed the owner's word into development reads, traces and four sheeted TRAIN-variety
  reads, none of which is G1. [claude]
- **The trunk-keyed candidate still keys on token ids.** `hwarq` reads its form and its reply so far
  from the trunk's transported frame, but its tails, pointer stands and pair rows are keyed by the
  trunk address, and 4,008 addresses stand for 4,096 tokens: close to a renaming (INVENTORY, KEYS).
  Three kinds of token id remain (DECISION, "What this card does not claim"). [claude]
- **The turned-tables control is weak.** With five trunk tables turned by one id the kernel's words
  differ on 512 of 512 prompts of `m2-reply512`, but every reply is the end mark alone: 0 exact rows
  on every panel. A frame control of its own is still owed (DECISION, decision 4). [claude]
- **The decision card is a draft.** `DECISION.md` is not approved; its fixes have had no second read.
- **Two sheeted reads were negative.** TRAIN wording variety with the named reader at this size
  missed its bar (row 176: blind q 48 against 76, three panels short of 512). One outranking slot
  shape behind the nine new losses of rows 180 and 181 was not found (row 182). Each closes that
  configuration only. [claude]
- **The order-free GPU train does not equal the in-order reader.** On `m2-reply512` it gives 510 of
  512 against 512; the two lost replies are not traced, and its row count (417,665 against 484,456)
  is not explained. [claude]
- **Reworded questions are still not read.** Blind s stays at 199 of 512 for every reader traced.
  Wording transfer is not part of G1 and is not shown. [claude]
- **Same lab end to end.** FIT readers, pre-run reviews, reads and grades are this lab's. Development
  panels read many times; no count here is a milestone number. [claude]
- **Two failures at this head that are older than the PR.** The library test
  `apply_calls_are_confined_to_bounded_fixture_and_admitted_transition` fails on `main` too: it counts
  three `.apply(` calls `main` added (`native_vector_device.rs` and two `kn_ceiling` gate calls) that
  its list does not name, and this PR changes no `.apply(` line. And a host `cargo check
  --all-targets` of the discrete crate fails on two examples (`native_vector_qualify`,
  `first_pick_read_parity`) that import a cuda-only module, unchanged since #3993. Neither is fixed
  here. [claude]

## What changed

- `INVENTORY.md`, `KEYS.md` and `NATIVE-SPACE.md` of this folder: every token-id key of the reader
  with its source place and the trunk code that could carry it, and the five native-space items.
- The reader source claude-443 added, extended in `crates/uor-r4-discrete/src/conjunction/` and in
  the CUDA TRAIN and read kernels (`reader_train.cu`, `reader_read.cu`, `reader_common.cuh` and their
  `*_device.rs` hosts): trunk-address keys, the named read choice, pointers anchored on the reply so
  far, the order-free GPU train of the named reader, read choices `carry`, `nextfirst`, `nextvalue`
  and `nexttoken`, TRAIN-variety arms, and the `walk-trace` and `slot-trace` instruments, run from
  `bin/conjunction-probe.rs` and `bin/kin-probe.rs`.
- `NATIVE-CHECK.md`: each run's source, plan and expectations committed before it, then its result.
  Notebook rows of this unit in `docs/research/notebook/m2-grounded-reply.md`, 24 to 28 Nov, the
  last row 183. Four prep sheets `docs/harness/prep/m2-train-variety-*`.
- `DECISION.md`, a draft card for one fresh draw of the trunk-keyed reader. It writes nothing.
- At the head, for the landing: format slips in seven files and seventeen lint sites this PR added,
  fixed without changing what any read returns. `keys_allowed` lost a clause that was always true
  (`KEYS_ANY` holds every bit of a `u8`; a constant assertion now says so). The driver-source pin
  moved with the format change to `training.rs` (`d80ab325…4e7dab`). [claude]
- After the first review wave: the saved reader's TRAIN refuses a single target past the end of
  TRAIN, where it read past the end before, and its file reader refuses a pointer anchor wider than
  16 bits, where it cut it. Both fixes are pinned by `a_target_past_train_and_a_wide_anchor_are_refused`,
  which fails with either fix set aside. No panel run met either case. M2's `base_artifact` text in
  `milestones.json` now says the fresh count of 0 is the registered `m2-fresh256`'s and points to the
  96 of the later draw `m2-fresh256b`. Text only. [claude]
- Five tuple reads (`.0` and `.1` after a call or an index) that earlier commits of this PR added to
  `conjunction-probe.rs`, a `conjunction.rs` test and two `saved.rs` tests are now destructuring
  bindings, so the D32 presence check passes. They were not caught until `loop pr-check --local` ran
  on the landing head. The first rewrite dropped the probe's NO_FORM short-circuit (the same
  counts, more host work); the final-head review found it and `92bdcef3539d` restores it, so no
  behaviour changes. [claude]
- **No milestone number is changed by claude-447.** The PR's change to `docs/harness/milestones.json`
  (M2 headline 512, fresh 96, `base_artifact` the D11 artifact `604fcd03…a7e4dd`) is claude-443's,
  under its decision card and reviews. [claude]

Size of the whole PR against `main` at `67b224ffe5ab`: 41 code files (+26,589, -68), 25 Markdown
files (+16,072), 11 JSON files (+321, -4), 4 TOML files (+39), 2 other (+48); 396 commits. The ORDER
gave no size estimate, so there is no ratio to report. [claude]

## Measurements

The sheeted TRAIN-variety reads, wick's 4090, GPU train and read, development panels, bars set by
each sheet before its run (notebook rows; NATIVE-CHECK):

| row | arm | verdict | note |
|---|---|---|---|
| 176 | TRAIN wording variety, named reader | negative | blind q 48 against 76; 488, 492, 492 on the panels the control answers in full |
| 180 | 315 between the asked opening and the reply | positive | won back 18 on each of three panels |
| 181 | the same at seed 2 (`var-s2`) | positive | 494 on each of three panels; 3 new losses on `m2-reply512` |
| 182 | the nine new losses of rows 180 and 181 | negative | no one outranking slot shape (2, 4 and 3 rows by shape; 5 needed) |
| 183 | home openings ending in the pair (2097, 315), seed 1 | positive | all ten guesses held |

In the order-free runs of 26 Nov every GPU file equals its host file and every panel read is equal
on GPU and host; the train took 3,531 ms of kernel time at four passes (single timings). [claude]

## Checks run at the head

Code head `92bdcef3539d`; the commit after it changes only this REPORT. [claude]

- Laptop, host, at `37a19598cad7`: `cargo test -p uor-r4-discrete --lib` gives 575 passed, 1 failed,
  1 ignored (214 s), the same as at `3bdb973a128e`; the failure is the older guard test named above.
  `92bdcef3539d` changes only the probe binary, which that suite does not build.
- Laptop, at `92bdcef3539d`: `cargo check -p uor-r4-discrete --bins` exits 0, and with stub nvcc
  `cargo check -p uor-r4-discrete --features cuda --lib --bins --tests` exits 0. At `3bdb973a128e`:
  `cargo check -p uor-r4-integer --features reader-serving --all-targets` exits 0; the commits after
  it change no line that crate builds. The only warnings are four old dead-code warnings in
  `uor-r4-core`, which this PR does not touch.
- rustfmt is clean on every Rust file this PR changes. clippy, host and stub CUDA: four
  `too_many_arguments` on PR lines, reported and not suppressed (`main` has 13 in this crate).
- wick's RTX 4090 at `2065c8406f38` (real nvcc, compute_89): `cargo test -p uor-r4-discrete --lib
  --features cuda` gives 609 passed, 1 failed (the same guard test), 24 ignored (GPU tests that need
  other labs' fixtures or settings). The code commits after it change host code in `saved.rs`, a
  JSON text, and tuple reads in tests and the probe. The reader's GPU train and read have no
  library tests: their equality with the host rests on the 26 Nov order-free runs and the sheeted
  reads, which ran before the landing commits and were not run again after them. Those commits
  change no kernel; they reformat two device host files and rewrite host lines clippy flagged,
  which the host suite covers.
- Review: sixteen fresh-context reviewers of this lab read the code M2's count rests on (the saved
  reader, the D11 carrier, the GPU train and read) in slices at `2065c8406f38` and `3bdb973a128e`.
  They found no rule breach. Two bounds they found are fixed above; the rest were checked and need
  no change. The review record on the PR lists each finding, the review of the final head, and the
  lines no reviewer read.
- The harness gates (`loop pr-check --local`, `check`, the ported-rules test) run after this
  REPORT's commit, so their results are in the review record, not here.

## Skills used

`native-space-cycle` was read before the ORDER and shaped steps 1 and 2: the unit stayed an
inventory unit until `NATIVE-SPACE.md` named the state, the shared operator path and the replay
oracle. [claude]

## Still open

- G1 as written: a reader with no token-id key, in a D11 artifact behind its own trunk, read on a
  new fresh draw, with the frame control and the no-memory control the draft card asks for, and the
  card's approval by the top session.
- Next, by priority: `vpair-s2` against `var-s2`, then few-reads.
- The two `m2-reply512` replies the order-free train loses, and its smaller row count.
- The two older failures above, for whoever owns the guard test and the examples.
- Another lab's read of the kernels, the saved reader and the D11 carrier: this PR's review is
  same-lab, and most of its lines are gated but not read (named in the review record). The first
  places to read: the order-free train's host rules in `conjunction/free.rs` against
  `reader_train.cu` 1176–1306, and a GPU train run at the merged head with its file compared to
  the host's.

## Plain summary

I set out to make M2's reader take its keys from the trunk instead of from token ids, so the saved
artifact is one model. A candidate now reads its question form and its reply so far from the
trunk's frame, but its other keys are token ids under another name, and it never had the fresh
test the unit asked for. On the way, the reader learned new read choices and was trained on more
varied wording, with three positive and two negative development reads. The unit closes so the work
can land. No milestone number changed in this unit.
