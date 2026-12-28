# Register the import policy check for counted review

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `658acce25a8ae8ff61ac286dab1b1c80242804cb`.
Setup row: 5 (PR policy workflow maintenance).

## Goal

[codex] Repair the [order](../codex-4669/ORDER.md) on #4665 for #2904 and #2028. The review checker could not match the order to a build-plan row. Preserve the workflow unchanged and get a fresh review.

## Scope

Only this order, its report and the corresponding setup row in the original order. Retain the earlier workflow scope and approval.

## Owner approval

[codex] For `.github/**` Casey answered "extend it to everything" in the R4 coordination thread, confirmed by 2026-12-28T15:52:41Z, when asked to expand the existing read-only import check beyond the first library. This covers all incoming areas with no new privileges, deployment, GPU access or private inputs.

## Cancel probe

Stop if current main already checks every R4 transfer area. Inspect the current path filter, host build, Foundry checks and source inventory.

## Done when

Check the merged tree for both PRs and merge groups. Distinguish host crates from static transfers. Preserve a closed file list, inspect provenance, reject unexpected files and invalid content, and check the existing Studio contracts. Include accepting and rejecting controls. State what remains outside CI.

## Stop and ask if

Stop for a change to branch protections, publication authority, allowed credentials, data rights, spending or compute.
