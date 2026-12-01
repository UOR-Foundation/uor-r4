# ORDER: m2-train-grounded-replies, claude-446

Lab: claude. Item: [m2-train-grounded-replies](../../../../roadmap/items/m2-train-grounded-replies.md) (M2, #2030).
Base: `537a3496071e7872ecfc61776d73b527d45c5507` on PR #4136, not `origin/main`: the reader's
source is on that branch only. Owner, in chat, 24 Nov 2026: "ok proceed with your
recommendation", then "Start it here".

## Why

Rows 85 to 95 mended the read of a told statement by hand. Three panels by another hand give
448, 265 and 341 of 512 with one binary; the grammar's own statements give 508 to 512. Every
loss is in reading the statement, and each hand failed on statements the earlier rules did not
foresee. The item forbids "hand-coded phrase tables" (D28). This unit learns that read.

## What it does

1. **Inventory (host, read-only, no training).** Count, in the D87 slice on wick (268,433,031
   tokens), the replies that copy a span of an earlier user turn: how many, how the copied span
   stands in its turn, how many distinct wordings come before it. One notebook row.
2. **The five native-space items** for the learned read, in `NATIVE-SPACE.md` of this folder,
   before any model code (D85). Until they are written this is an inventory unit.
3. **Source.** Where a value begins in a told turn, and which question it answers, become rows
   with right and wrong counts, written by TRAIN from those corpus replies: the copy is the
   truth, no label is written by hand. Integer words, keyed as the reader's forms are, the
   same operators in TRAIN and serving, CUDA kernels held to the host word for word.
4. **Development read (GPU, no bar).** The three hands' panels and the 47 development panels,
   with the frames of the wording alone and the rules of rows 85 to 94 off.
5. **The gate read**, under a prep sheet with FIT and my pre-run review: a fresh sealed panel
   by another hand, read once.

## Gates

- **G1 (milestone).** GPU-trained, GPU-read on wick's 4090, the arm with statements and
  question reworded meets the bar registered for `m2-fresh256`: 52 of 128 pairs and 104 of 256
  rows, each control under 13. PASS is recorded by a decision card; Not PASS is a result.
- **G2.** `m2-reply512` stays 512 of 512, kernel equal to host.
- **G3.** `uor-harness check --only harness.native_space_contract` passes; the replay compares
  raw words.
- **G4.** The discrete suite passes on wick.

## Stop rules

- No routing rule is written by hand, and none is fitted beside a panel.
- The three hands' panels are read already: development only, never the gate.
- `m2-fresh256`, `m2-fresh256b` and `m2-fresh256c` are spent and are not read.
- No softmax or squashing, no matmul, no float in the discrete crate; counts are compared by
  cross-multiplying whole numbers.
- D87 stays on wick. No milestone number changes without a decision card and a fresh review.

## Cancel if

Step 1 finds fewer than 1,000 such replies, or under half of the copied runs standing after a
token that 8 runs or more stand after (a row is kept at 8 sightings): the corpus cannot teach
this read. That is reported as a negative for this
source, and the unit stops before step 3.

## Scope

`crates/uor-r4-discrete/**`, `docs/loop/tasks/m2-train-grounded-replies/claude-446/**`,
`docs/harness/prep/m2-train-grounded-replies*`, `docs/research/notebook/m2-grounded-reply.md`.

## Not claimed

The trunk still takes no part in the read. The panel's author will be an agent of this lab.
`loop next` names an owner direction for the web Studio; the owner's words above govern here.
