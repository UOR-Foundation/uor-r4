# Resolve the competing schedule and check the transfer references

[codex] Historical scope through e8fa51a46. The [current order](../codex-4656/ORDER.md) supersedes this scope and includes the separately approved D98 entry.

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `677c97e0c586a0785e0b18a974086f6d57aa8ead`.

## Goal

[codex] References #2904 and #2028. Repair for #4654. Registered the maintenance order at `4a72b5425`, recorded the failed prior selection at `1c02f9d05` and added the integration stages at `07252e83b`. Fresh review identified a second first-priority instruction and a missing source pin. This work coordinates research toward coherent replies without authorizing a rung change.

## Scope

Root `PLAN.md`, this task folder and a matching owner direction in `docs/integration/DECISIONS.md` only if the owner explicitly approves that entry. No charter, runtime, data, CI settings or contributor branch changes.

## Cancel probe

Check whether the old Gate 0 is still called first on the previous head and whether the first open row is the new direction. Stop for a different review if either condition changed. Keep prior directions as dated records.

## Done when

The source and working repository are explicit for each stage. One top sequence governs selection and the historical section contains no competing first instruction. Verify added links, attribution, the decision boundary, the owner goal, review records and applicable gates. Document failed checks. Keep unresolved work open.

## Stop and ask if

The owner decision is missing, the release policy changes or prior work would disappear. Do not merge past an unmet requirement.
