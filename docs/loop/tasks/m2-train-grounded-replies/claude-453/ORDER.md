# ORDER: m2-train-grounded-replies, claude-453 (the owner drops the reader line: the record)

Lab: claude. Item: [m2-train-grounded-replies](../../../../roadmap/items/m2-train-grounded-replies.md) (#26).
Base: `170cb1956d5e02137a957f7700acf759fe38d5bf`.

## Goal

Record one owner decision where every lab reads it, and nothing else.

- **The decision.** On 30 November 2026 (UTC), in the chat of the session that ran `claude-451`, the lab asked the owner: "Do you want to drop the reader line, or will you tell me what the trunk must add to a reply?" The owner answered: "Drop the reader line".
- **Why a record.** Without one the plan still lets any lab open a unit on the M2 question reader, and `claude-451`'s report still lists gate G1 as open.
- **Milestone.** M2. This unit moves no number of it. It removes a line of work that could not move the headline: reader A holds `512` of `512` with the trunk taking no part ([`claude-451`](../claude-451/REPORT.md)).

## Cancel probe (run first)

Is the decision already recorded? At the base, a search for "reader line" in `PLAN.md`, `docs/integration/DECISIONS.md` and `docs/rules/changes.md` finds nothing. The task stands. Class: `instrument` (a check of the record; no mechanism is tested).

## Files in scope

- `docs/loop/tasks/m2-train-grounded-replies/claude-453/**`
- `PLAN.md`: one row in "Owner directions" and one line in "Not doing".
- `docs/integration/DECISIONS.md`: one appended row, D92.
- `docs/rules/changes.md`: one dated entry.
- `docs/research/notebook/m2-grounded-reply.md`: one appended row.

## Done when

- The four records carry the owner's words verbatim, with the lab's reading kept apart from them.
- `docs/harness/milestones.json` is identical to the base, and no crate file and no Studio file is touched.
- The local PR check passes at the head and CI is green there.

## Stop and ask if

- Recording the decision would need a change to M2's headline, its base artifact, the public Studio's model list or the Hugging Face model. The owner did not say those words; such a change goes to the owner in chat.

## Owner approval

Casey (owner) answered in this session's chat at `2026-11-30T03:03:39Z`, to the lab's question of `2026-11-30T02:46:09Z` quoted in the Goal: "Drop the reader line".

- `docs/integration/DECISIONS.md` (row D92) and `docs/rules/changes.md` (one dated entry) record that answer verbatim. They add only the lab's reading of its scope, marked as the lab's.
- The owner was not asked a separate question about the two files. Recording an owner decision is what they are for, and nothing else in them changes.

## Not claimed

No run, no build, no number. Nothing is deleted or moved: every reader, artifact, panel and negative stays where it is (§4.7).
