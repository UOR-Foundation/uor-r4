<!-- Copied by hand into docs/loop/tasks/<folder>/<lab>-<n>/ORDER.md; `loop pr-check` checks it. -->
# ORDER: <item id>, <lab>-<n> (<short title>)

Lab: <lab>. Item: `[<item id>](../../../../roadmap/items/<item id>.md)` (#<issue>). Drop the backticks when filling it in: from the task folder the link resolves.
Setup row: <row> (setup items only; delete this line otherwise).
Base: `<short sha of origin/main when the ORDER was written>`.

## Goal

What this task must achieve, in the item's own done-when terms.

## Ladder (all four lines, or the unit does not run)

- **Rung:** <1 to 5>. Lowest unpassed rung today: <n>, from `docs/program/OPERATING-MODEL.md` section 3. They are equal, or this is support work that the unit on that rung names as its blocker: <unit>.
- **Closes:** one sentence on the gap this closes between today's model and a working model (coherent replies, on a laptop, geometric).
- **Basis:** published work with its measured numbers; the function of attention reproduced; the derivation by statement number (kernel, error bound, capacity bound) in `BASIS.md` beside this file or in `docs/program/READ-MATH.md`; the Lean statement in `formal/` that checks it, or one line on why Lean is not feasible.
- **Gate:** the pre-registered test: numbers, seeds, controls, written before any run; and the planted defect that shows it fails.

## Cancel probe (run first)

A quick check that the work is still needed, its result at the base, and whether the task stands.

## Files in scope

- The globs this task may change; anything else is a stop-and-ask.

## Done when

- Each condition that must hold, named so a reviewer can check it.

## Stop and ask if

- Each situation in which the lab stops and asks the owner instead of deciding.
