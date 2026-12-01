# ORDER: m2-train-grounded-replies, claude-455 (the owner's answer: the reader line is dropped for every lab)

Lab: claude. Item: [m2-train-grounded-replies](../../../../roadmap/items/m2-train-grounded-replies.md) (#26).
Base: `998928ae972ed8d3dea499ec72975e9a8623a303`.

## Goal

Record one owner answer where every lab reads it, and nothing else.

- **The answer.** D92 left open whether the owner's "Drop the reader line" reaches another lab's reader work. At `2026-11-30T03:26:17Z` the lab asked, verbatim: `Does "Drop the reader line" also stop other labs' reader work?` It offered two answers, "Yes, all labs" and "Only claude's", and said the first was the one it would record. The owner answered: "Yes, all labs".
- **Why a record.** D92 and the "Not doing" line of `PLAN.md` say another lab's reader work is not named. After this answer that is wrong, and Codex's lab reads those two places.
- **Milestone.** M2. This unit moves no number of it.

## Cancel probe (run first)

Is the answer already recorded? At the base, a search for "Yes, all labs" in `PLAN.md`, `docs/integration/DECISIONS.md` and `docs/rules/changes.md` finds nothing. The task stands. Class: `instrument` (a check of the record; no mechanism is tested).

## Files in scope

- `docs/loop/tasks/m2-train-grounded-replies/claude-455/**`
- `PLAN.md`: one new row in "Owner directions", and the D92 line in "Not doing" reworded to carry the answer.
- `docs/integration/DECISIONS.md`: one appended row, D93. Row D92 is not edited.
- `docs/rules/changes.md`: one dated entry.
- `docs/research/notebook/m2-grounded-reply.md`: one appended row.

## Done when

- The records carry the owner's answer verbatim, and every statement of scope beyond it is marked as the lab's reading in the same sentence or the one before.
- `docs/harness/milestones.json` is identical to the base, and no crate file and no Studio file is touched.
- The local PR check passes at the head and CI is green there.

## Stop and ask if

- Recording the answer would need a change to M2's headline, its base artifact, the public Studio's model list or the Hugging Face model, or would stop a unit the owner approved by name.

## Owner approval

Casey (owner) answered in this session's chat at `2026-11-30T03:41:08Z`, to the question quoted in the Goal: "Yes, all labs".

- `docs/integration/DECISIONS.md` (row D93) and `docs/rules/changes.md` (one dated entry) record that answer verbatim. They add only the lab's reading of what counts as reader work, marked as the lab's.
- The owner was not asked a separate question about the two files, and was not asked which units count as reader work.

## Not claimed

No run, no build, no number. Nothing is deleted, moved or reverted: every merged reader unit, artifact and client stays where it is (§4.7).
