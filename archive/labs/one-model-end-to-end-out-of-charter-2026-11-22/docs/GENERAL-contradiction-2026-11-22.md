# A conversation that changes its mind

22 November 2026. Status: measured, after one fix. This is the case that could have been silently
wrong: the same fact stated twice with different values, a hundred turns apart.

## The test

Six facts and one appointment are stated, then four are corrected, then a hundred unrelated turns
pass, and only then are they asked about. Two properties must hold:

- the **latest** value answers;
- the **old** value is gone — not merely outranked.

| run | correct | stale values kept | model alone |
|---|---|---|---|
| 1 | **8/8** | 0/4 | 1/8 |
| 2 | **8/8** | 0/4 | 1/8 |
| 3 | **8/8** | 0/4 | 1/8 |

The four stale checks ask for the passport, the bike lock code, the school and the dentist date, and
require that the earlier value does not appear in the answer at all.

## What failed first, and why

**The school correction did not overwrite.** "My daughter's school is Northfield." was stored at
`user | daughter_school`; the correction, "My daughter has moved to Eastfield school.", was extracted
as `user | daughter_attends`. Two addresses, two facts, and after a hundred turns the model could pick
either — and in one run it picked Northfield, the answer that was no longer true.

The fix is in the write, not the prompt: on a turn carrying a correction cue ("now", "actually",
"moved", "changed", "instead", "no longer", "update"), a new fact whose relation shares a word with
exactly one existing relation for that entity is written to **that existing address**. So
`daughter_attends` lands on `daughter_school` and the old value is replaced rather than shadowed.
When two existing relations match, the new one is kept as its own fact — ambiguous is not guessed.

**A rescheduled event left a duplicate.** "Actually the dentist is now on Thursday at 4pm" added a
second appointment instead of moving the first, so the calendar held both, and "how many dentist
appointments do I have?" had no honest answer. An event whose title matches an existing one now
replaces it, which is the calendar's version of latest-write-wins. The same turn also answered "the
cancellation was not successful", because the answering call had `cancel_event` in its schema and
tried to cancel with no id; the answer schema is now reads only.

## What this does not cover

- A correction that changes the subject as well as the value ("we moved house, the school is now in
  Leeds") is a new fact with a new relation, and is stored beside the old one.
- Two corrections of the same thing in one message, or a correction whose relation shares a word with
  two existing relations, keep the new address rather than guessing.
- Nothing here tests a fact *contradicted by a later message hours apart in wall-clock time*; the
  hundred turns stand in for that.

## Reproduce

```bash
python3 scripts/general_contradiction.py --filler 100 --out /tmp/opencode/contradiction.json
```

Regression after the change: mixed 10/10, compose 4/4, recurrence 4/4, memory 6/6 both ways, eval 9/9,
stress 8/8, paraphrase 7/7, a hundred turns 12/12. 217 library tests pass.
