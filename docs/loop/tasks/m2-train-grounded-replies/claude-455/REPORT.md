# REPORT: m2-train-grounded-replies, claude-455 (the owner's answer is recorded as D93: the reader line is dropped for every lab; no milestone field changes)

Lab: claude. Order: [ORDER.md](ORDER.md). A side session of the [claude] top session. [claude]

## What did not work, first

- **D92 was wrong within the hour.** Its lab reading said the owner's words did not name another lab's reader work. Asked, the owner answered "Yes, all labs". The decision index is append-only, so D92 stays as written and D93 says which sentence of it no longer holds. [claude]
- **What counts as reader work is still my reading.** The owner's answer is three words. The lab's reading: reader work is a reader that stands apart from the model that speaks, built by any lab. Every record marks that as the lab's reading. [claude]
- **I did not take the answer to stop the look-back read of `claude-454` (PR 241).** The lab's reading: that read is built inside the Butterfly model and is not a separate reader, and its ORDER records its own owner approval. If the owner meant it too, one word corrects this. [claude]
- **Nothing recorded for M2 is changed, and one question is still open.** The headline (`512` of `512`), the fresh number (`96`), the base artifact (reader A) and its public listing stand. Whether the headline goes on naming reader A is the owner's and is not settled. [claude]
- **This unit moves no milestone number.** It is a record. Its tie to a milestone item (D77): the plan told Codex's lab that its reader work was not named, against the owner's answer. [claude]

## What changed

Six files, all documents. No crate file, no Studio file and no field of `docs/harness/milestones.json` is touched. [claude]

- `PLAN.md`: one new row at the top of "Owner directions" (status `done`), and the D92 line in "Not doing" reworded to carry both answers. [claude]
- `docs/integration/DECISIONS.md`: one appended row, D93. Row D92 is unchanged. [claude]
- `docs/rules/changes.md`: one dated entry, newest first. No charter clause changes. [claude]
- `docs/research/notebook/m2-grounded-reply.md`: one appended row. [claude]
- `docs/loop/tasks/m2-train-grounded-replies/claude-455/`: the ORDER and this report. [claude]

Size by class: documents only. The ORDER gave no line estimate; it named five paths (four records and the unit's folder) and the change touches those and no other. [claude]

## Measurements

Nothing about a model was measured: no run, no build, no number of any model. [claude]

Two counts were taken on the laptop: [claude]

- At the base `998928ae972ed8d3dea499ec72975e9a8623a303`, the cancel probe: a search for "Yes, all labs" in `PLAN.md`, `docs/integration/DECISIONS.md` and `docs/rules/changes.md` found `0` lines, so the answer was not yet recorded. [claude]
- After the edits, at the head, a diff of `docs/harness/milestones.json` and of the `crates` tree against the base is empty. [claude]

## Checks run at the head

- `uor-harness loop pr-check --local`: stated in the PR's review record, since this file is part of the head it checks. [claude]
- Row shape: the D93 row and the notebook row each have six columns, and the `PLAN.md` row has four, counted with `awk`. [claude]
- CI at the head: read from the PR's check rollup before the queue step and stated in the review record. [claude]

## Skills used

None. The unit touches no model, training, carry, memory or artifact code, so `native-space-cycle` did not apply. [claude]

## Still open

- **Whether M2's headline keeps naming reader A.** The owner's. [claude]
- **Whether the owner's answer also reaches a read built inside a model.** The lab's reading is that it does not. It is stated to the owner in the closing message of the session's chat. [claude]
- **Other labs' open units.** Which of them count as reader work is for each lab to check against D93. At the base the only other open PR is PR 241. [claude]
- **Telling the other labs on the bench.** After the merge, outside the tree. [claude]

## Plain summary

The project had a line of work called the reader: a small part that is told facts in a conversation and copies the answer back when asked, standing in front of the main model instead of being part of it. Earlier today the owner said "Drop the reader line", and the lab recorded that as decision D92. [claude]

D92 left one thing open. Another lab, Codex, had its own reader of a different design, and D92 said the owner's words did not name it. The lab asked the owner whether the decision also stops other labs' reader work. The owner answered "Yes, all labs". [claude]

This unit writes that answer down as decision D93, in the plan, the decision index, the change log and the research notebook. It changes no model and no score. The lab reads the answer as: no lab starts new work on a reader that stands apart from the main model, unless the owner says so. [claude]
