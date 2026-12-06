# claude-510 order — session-row census, second and last: why 298 items miss, and question-only anchors [claude]

Parent: claude-509 (REPORT: decision sets not run; A3 TRAIN anchor recall 94.04% at best, rule 98%). Spec criteria C5, C6, C7; plan unit P1. Design by the chief architect under Casey's 6 Dec 02:51Z direction ("create an implementation plan and execute it"); not Casey's words. Headline served: M2 blind 21/128, bar 52/128. This unit cannot move it; it decides whether P2 is put forward.

## Plain statement
claude-509 let any repeat in the message hold one of four anchors. At a low threshold the four were full (4.0 per item, a third of them from repeats inside the passage, where facts share wording). This unit (a) counts on A3 TRAIN why the 298 items miss, and (b) runs the census once more with one change: **only repeats that end inside the question sentence may hold an anchor** (variant Q). The question sentence starts one after the last sentence-end token before the question mark, the extractor's own `qstart`. Everything else is claude-509's definition: K = 4, W = 8, runs 1 to 8 inside [4, qm], the same surprisal table, the same θ grid and 98% fit rule on A3 TRAIN, the same rows R1 to R3.

**Disclosure.** Variant Q was chosen after seeing claude-509's TRAIN grid (the anchor counts by side), and before any TRAIN miss was inspected and before any validation or A3J item was read by the tool. It is one variant, named here; the diagnosis in (a) is reported and does not select another.

## Steps (one Wick CPU trip, in this order)
1. `diag` on A3 TRAIN: at θ = 0 with claude-509's all-source anchors, each miss is put in one class: an event on the name exists in the question but is crowded out; exists only in the passage; the name's tokens are in the question but the event points elsewhere; the name's tokens are not in the question. Also the recall of variant Q at θ = 0. Reported only.
2. `fit-theta-q` on A3 TRAIN, once. No θ reaches 98%: stop, decision sets not read, line closes.
3. `rows` on A3 validation and on A3J with that frozen file; `decide`.

## Decision rule (recorded now; claude-509's with its Amendment 2)
- **CLEARS:** Wilson 95% lower bounds R1 at least 95% and R2 at least 90% on A3 validation and on A3J, and R3 at least 95% on A3 validation (150 no-source items; A3J has none). `decide` will print PARTIAL because A3J's R3 is empty; the REPORT applies this rule beside that line and labels a pass "CLEARS (R3 on A3 validation only)". P2 is then put to the owner with a no-source check on fresh wording added to its gates.
- **FAILS:** R1 point under 90% or R2 point under 70% on either set.
- **Anything else, or step 2 stops: NOT CLEARED.** In every non-CLEARS case the session-row census line is closed: no third census, no other K, W, θ grid or anchor source. The plan's "P1 fails" branch applies and the M2 question goes to the owner as a choice.

## Rivals, stated now
- **Variant Q fits the generator.** A3 items put the passage and the question in one message with the question last. In a conversation the fact is told turns earlier and "the question sentence" is the last sentence of the last user message; that is the same rule, but only A3 and A3J test it. R4 remains not run.
- **Second look at one fit set.** TRAIN recall has now been seen under one definition. The decision sets have not been read under any.
- **R3 gets harder, not easier.** With anchors only from the question, a no-source question that repeats any passage word above θ fires. That is measured by R3, on 150 items; 148 are needed.

## Checks
Tool = claude-509's census at this commit with two additions (`fit-theta-q`, `diag`; `anchors_from`, a recorded `anchor_source` that `rows` follows). Defaults unchanged: the 32 claude-509 tests pass unchanged, 3 new tests. One fresh-context review of this ORDER and the diff before step 3. Hash checks as claude-509 (`evidence/hash-check.txt` there; re-verified by the operator).

## Scope and stop list
`claude-509/census/**` (additions only) and `claude-510/**`. No crate under `crates/`. Integer only. No sealed panel, no DEV-test. Stop: a check fails, a hash does not reproduce, or a fix would change a definition above.
