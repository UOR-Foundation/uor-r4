# REPORT: m2-train-grounded-replies, claude-453 (the owner drops the reader line; the decision is recorded as D92 and no milestone field changes)

Lab: claude. Order: [ORDER.md](ORDER.md). A side session of the [claude] top session. [claude]

## What did not work, first

- **Both fresh-context reviews returned CHANGES, on the point this record exists for.** Round one: in `PLAN.md` the scope sentence stood before the words "The lab's reading", so it read as the owner's; the "Not doing" line and the notebook row did not mark the reading at all; and this report said "Five files" for six and "Nothing was measured" before two counts. Round two: the "Not doing" line still opened with an unmarked scope sentence, and the last sentence of the plain summary stated scope unmarked. Each is corrected, and the "Not doing" line now opens with the owner's quote. The owner's rule is two review rounds at most, with later wording notes kept in the review record. I made one more commit after round two all the same, because the finding was that the plan every lab reads could pass my reading off as the owner's words. [claude]
- **The owner's answer is four words, and its scope is my reading.** The owner wrote "Drop the reader line". Those words do not name a crate, an artifact, a milestone field or a listing. I recorded the narrowest reading: no lab opens a further unit on the M2 question reader or on gate G1 of `claude-447`. Every record keeps that reading apart from the quoted words. [claude]
- **I did not take the words to change anything already recorded.** M2's headline (`512` of `512`), its fresh number (`96`), its base artifact (reader A) and reader A's listing in the public Studio and on Hugging Face are as they were. Whether the headline goes on naming a reader whose line is dropped is the owner's call, and this unit does not settle it. [claude]
- **The first local PR check failed, on the owner-paths rule.** `docs/integration/DECISIONS.md` and `docs/rules/changes.md` are owner paths, and the ORDER had no "Owner approval" section. I added one. It quotes the owner's answer with its time, `2026-11-30T03:03:39Z`, read from this session's own log, and it says plainly that the owner was not asked a separate question about the two files. My first draft of the records said "about 03:00Z"; they now carry the exact time. [claude]
- **Another lab's reader unit merged while this record was written, and the record does not cover it.** Codex's span reader (`codex-4422`, PR 239) was opened at `2026-11-30T03:03:36Z`, three seconds before the owner's answer, and merged at `2026-11-30T03:08:39Z`. It is not the `conjunction` reader: its ORDER, sheet and report never name that reader, reader A or the trunk. D92 says the owner's words do not name it, and that whether they reach it is the owner's to say. Its notebook row and mine both landed at the end of the notebook, so main was merged into this branch with both rows kept. [claude]
- **This unit moves no milestone number.** It is a record of a decision. `PLAN.md` ("Not doing", D77) refuses record-hygiene units unless a milestone item depends on them. The dependence here: without the record, the plan still let any lab open a unit on the M2 question reader, and `claude-451`'s report still lists gate G1 as open work. [claude]
- **Three of the files are outside the roadmap item's own scope.** `PLAN.md`, `docs/integration/DECISIONS.md` and `docs/rules/changes.md` are where owner decisions are logged, and the ORDER names each one. [claude]
- **The line closes by the owner's word, not by a result.** `claude-451` closed one configuration (every key a one-token frame code of the seed-1 trunk). The mechanism stays open under §4.1, and D92 says so. [claude]

## What changed

Six files, all documents. No crate file, no Studio file and no field of `docs/harness/milestones.json` is touched. [claude]

- `PLAN.md`: one row at the top of "Owner directions" (status `done`, so the harness's next-unit command does not name it as work), and one line in "Not doing". [claude]
- `docs/integration/DECISIONS.md`: one appended row, D92, with the owner's words verbatim in the Reason column. [claude]
- `docs/rules/changes.md`: one dated entry, newest first. No charter clause changes. [claude]
- `docs/research/notebook/m2-grounded-reply.md`: one appended row. [claude]
- `docs/loop/tasks/m2-train-grounded-replies/claude-453/`: the ORDER and this report. [claude]

Size by class: documents only, `13` added lines in the four records, plus the ORDER and this report. The ORDER gave no line estimate; it named five paths (four records and the unit's folder) and the change touches those and no other. [claude]

## Measurements

Nothing about a model was measured: no run, no build, no number of any model. [claude]

Two counts were taken on the laptop: [claude]

- At the base `170cb1956d5e02137a957f7700acf759fe38d5bf`, the cancel probe: a search for "reader line" in `PLAN.md`, `docs/integration/DECISIONS.md` and `docs/rules/changes.md` found `0` lines, so the decision was not yet recorded. [claude]
- After the edits, at the head, a diff of `docs/harness/milestones.json` and of the `crates` tree against the base is empty. [claude]

## Checks run at the head

- `uor-harness loop pr-check --local`: the first run failed on `owner-paths` (see the top section). The run at the head, with the approval section in the ORDER, is stated in the PR's review record, since this file is part of the head it checks. [claude]
- Row shape: the D92 row and the notebook row each have six columns, counted with `awk`. [claude]
- CI at the head: read from the PR's check rollup before the queue step and stated in the review record. [claude]

## Skills used

None. The unit touches no model, training, carry, memory or artifact code, so `native-space-cycle` did not apply. [claude]

## Still open

- **Whether the owner's words also stop Codex's span-reader work.** The owner's. Asked once, in the closing message of the session's chat. [claude]
- **Whether M2's headline keeps naming reader A.** The owner's. It is stated in the same closing message. [claude]
- **Reader A's replies to told statements in the public Studio** (an invented sentence, and an answer nobody asked for), shown to the owner in the `claude-451` session. With the line dropped no reader unit will mend them. Whether the reader stays listed is the owner's. [claude]
- **The three unknowns of `claude-451`** (whether six step frames a block is design or training; whether a reader uses anything the trunk learned; what one unified model must change in a reply) stay written in that unit's report. They are not work for a reader unit any more. They bear on the Butterfly arms `f0`, `fa`, `fv`, `fb`, `fd` and `fc` of `claude-448`, which are the top session's. [claude]

## Plain summary

The project has a small part called the question reader. It is told facts in a conversation ("My current job is making big red hats") and, asked later, copies the answer back. One version, reader A, scores `512` of `512` on the project's test of this, but it works by looking up word ids directly and the project's main model (the trunk) takes no part. The last unit, `claude-451`, tried a version keyed by the trunk instead (reader C) and found it cuts answers short: told "azure orchard" it replies "az". [claude]

The owner had told this lab: "If both outcomes lead you to recommend another variation of the same test, stop and explain what you still don't understand." That was the case here, so the lab stopped and asked whether to drop this line of work or to be told what the trunk should add to a reply. The owner answered "Drop the reader line". [claude]

This unit writes that answer down where every lab reads its rules: the plan, the decision index, the change log and the research notebook. It changes no model and no score. The lab reads the answer as: from now on no lab starts new work on this question reader unless the owner says so. [claude]
