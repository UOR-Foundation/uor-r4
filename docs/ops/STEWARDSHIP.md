# Repository stewardship

Casey, 5 Dec 2026: "put a team on maintaining its professional research look and maintaining the uor standards", and "you may merge your own github prs and fix anything you'd like in the entire github".

Stewardship is the standing function that keeps this repository a professional, open research repository that other people can contribute to. It is separate from the labs' research lines: a lab owns its experiments, the steward owns the repository around them.

## What the steward owns

- **Front door.** README, CONTRIBUTING, CONTRIBUTORS, docs/BRIEF.md and the line cards stay current and short.
- **Outside contributors.** Every outside PR and issue is answered; fork PRs are adopted (the `adopt fork PR` workflow, then docs/contributing/OUTSIDE.md); every PR and issue author is listed in CONTRIBUTORS.md.
- **Green checks.** Red checks on main and on code PRs are root-caused and fixed, or handed to the owning lab with a bench message. A test is never skipped or weakened to get green.
- **Labels and triage.** Every open issue and PR carries one `triage:*` label; stale items are re-checked, superseded work is archived.
- **Standards.** `uor/template-contract/2` and the universal rules R1 to R6 in AGENTS.md; a gate counts as evidence only after a planted defect made it fail.
- **Freshness.** Docs drift against BRIEF, the cards and the decision registry is corrected; STATE.md and HANDOFF.md are re-rendered only from `kimi/render`.

## Limits

1. The direction lock and the CHARTER core technical rules are Casey's: no softmax, no matmul, bounded integer dot products only (D94), native integer train and serve state (D85), geometry as the only source of mechanisms; since D97, training-only code may use float math, float matmul and standard losses while the served model keeps every one of these rules (CHARTER §3.14). The steward does not waive or reinterpret them; it files the question for Casey.
2. Nothing is deleted. Negatives and other labs' work move byte-identical to `archive/` with a catalog entry.
3. Owner-only paths (`docs/harness/owner-paths.json`) may be changed by the steward under Casey's 5 Dec 2026 authorization, and the PR says so.
4. A lab's code is fixed by that lab unless the fix is small, obvious and explained in the PR.
5. No API keys are read or printed. The DEV-test panel stays sealed.

## How the pass runs

A scheduled hygiene pass runs twice a week (Tuesday and Friday, afternoon US Eastern). Each pass walks the checklist above, opens PRs for fixes, takes a fresh-context review of each, merges them through the merge queue, and posts to Casey only when something needs an owner decision. The pass writes what the next one must know to the project memory notes.

## Roles

| Role | Does |
|---|---|
| Steward | Runs the pass, answers outside contributors, keeps the front door and checks green |
| Reviewer | A fresh-context read-only reviewer takes the spec and the diff of each steward PR |
| Owning lab | Fixes its own red checks and restores its own missing code when the steward files a bench message |
| Casey | Owner decisions, CHARTER and direction-lock questions |
