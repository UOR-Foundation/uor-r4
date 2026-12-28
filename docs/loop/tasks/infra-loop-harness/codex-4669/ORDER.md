# Extend review to the full R4 transfer

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `658acce25a8ae8ff61ac286dab1b1c80242804cb`.
Setup row: 5 (PR policy workflow maintenance).

## Goal

[codex] References #2904 and #2028. D98 stages 2 and 3 need coverage beyond the first isolated library. Keep the existing required name, events, permissions, compiler rejection control, claim checks and merge queue. Preserve the distinction between inspected source, a host build, client behavior and a qualified model.

## Scope

Only `.github/workflows/r4-import.yml`, this order and report. No delivery or publishing changes.

## Owner approval

[codex] For `.github/**` Casey answered "extend it to everything" in the R4 coordination thread, confirmed by 2026-12-28T15:52:41Z, when asked to expand the existing read-only import check beyond the first library. This covers all incoming areas with no new privileges, deployment, GPU access or private inputs.

## Cancel probe

Stop if current main already checks every R4 transfer area. Inspect the current path filter, host build, Foundry checks and source inventory.

## Done when

Check the merged tree for both PRs and merge groups. Distinguish host crates from static transfers. Preserve a closed file list, inspect provenance, reject unexpected files and invalid content, and check the existing Studio contracts. Include accepting and rejecting controls. State what remains outside CI.

## Stop and ask if

Stop for a change to branch protections, publication authority, allowed credentials, data rights, spending or compute.
