# Bet card Q: LM-quality gate for the trained geometric line (D87 count-model reference), then a table-size scaling probe

Drafted 5 Dec 2026 by the lead (claude) at the coordinator's direction (19:40Z). Source: `docs/program/ARCHITECTURE-GAP-ANALYSIS.md` gap G2 and proposal steps 3 to 4 (F4). Headline this serves is not M2: it is the project goal (a geometric model of frontier-class language quality, at laptop cost), which has never been measured for the trained V4 line. Pre-registration: `docs/loop/tasks/written-state-count-model/claude-500/ORDER.md`. Numbers cited are from the REPORTs named, which win over this page.

## Finding (plain)
- The written-state count model (antigravity) already passed its own P1(b) on sealed DEV-test: `0.977855 x R*` all, `0.964411 x R*` novel, where R* is the order-10 reference at 1,418,136 micro-BPB (docs/roadmap/items/written-state-count-model.md). That is a count model, not the trained geometric line.
- The D87 quality bar for a **geometric** model (at most `1.134508` bits/byte overall, `1.394996` novel, i.e. 0.8 x R*) has never been run on any trained geometric model (JOURNAL row 17, 'OPEN').
- The only matched comparison of the geometric stack with a transformer ended 0.292 bits behind (JOURNAL row 15), on a different metric, with a float stack.
- The V4 line scores integer argmax; it has no normalised likelihood, so bits per byte cannot be read from it today. The count line scores integer `masses` (Q48, floored at one unit), so the instrument already exists.

## Question
Where does the trained geometric line (V4, `c0` or the best saved model) sit against the D87 reference on **DEV-tune**, measured through the same integer mass instrument, and does the number move with routed table size at a fixed trunk?

## Why this is not a variant
No earlier unit measured language quality of the trained geometric line against the count reference, so there is nothing to vary. It is a measurement bet: its result is a number with a controls table, and either outcome sets the next move (a quality gap at this size points at scale or capacity; a pass opens the DEV-test pre-registration). It does not change M2.

## Stages
- **Q0 (CPU, Wick):** emit Q48 masses from V4 for every DEV-tune target token through a pre-registered integer normaliser (fixed in the ORDER), score with the existing P0 mass scorer, report micro-BPB with three controls: the reference R*, unigram/T2 count tables through the same pipeline, and an untrained V4 of the same shape. DEV-test stays sealed.
- **Q1 (pod GPU, only after Q0 reports):** scaling probe: three routed-table sizes at a fixed trunk, three seeds, threshold fixed before the run from Q0's seed noise. Pre-registered in a second ORDER after Q0.

## Gates for Q0 (frozen in the ORDER)
Reported, not pass/fail on the headline. Decision rule: DEV-tune micro-BPB at most `0.8 x R*(DEV-tune)` opens a single-shot DEV-test pre-registration with a non-author FIT; at least `1.0 x R*(DEV-tune)` records 'the trained geometric line is behind the count reference at this size'; in between records the gap ratio and goes to Q1. The instrument gates (finite masses, determinism, parity with the served argmax) must pass or there is no result.

## Direction lock
No softmax in training or serving. The normaliser is an integer one (the repo's exact integer sparsemax over the head's scores with a fixed mass floor); if the red team finds the lock does not allow a normalised likelihood even as a measurement, the stage stops and goes to Casey as a decision card.
