# Register paths for the R4 import check and first native component

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `3308f456ab91f51940103623a8ec7b9f7fd1c3fe`.

## Goal

[codex] References #2904 and #2028. Prepare D98 stages 1 and 2. The delivery check reads scope at the merge base, so later PRs need these paths registered before proposing a workflow or native code.

## Scope

- The scope list in `docs/roadmap/items/infra-loop-harness.md`.
- This order and report only.

## Cancel probe

Read the current scope at the base. Cancel if it already covers the import workflow and native workspace.

## Done when

Verify that the only changes outside this order folder are five additions to the scope list. Preserve the owner review requirement for every workflow change. Run the repository PR policy and claim wording checks.

## Stop and ask if

Stop if a path overlaps a current assignment or changes an owner's authority.
