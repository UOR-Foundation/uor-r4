# Specify when to cancel the follow-up and what the controls must detect

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `5ff7189012902f2d7939b59e74e6d757dbc4cf3e`.
Setup row: 2 (item-file maintenance).

## Goal

[codex] Repair the [registration order](../codex-4660/ORDER.md) for #4659 under #2904. Keep its completed scope, prerequisite and path checks. Add the missing cancellation condition to the new M7 item and require distinct failures for a late end and absent telemetry.

## Scope

Only `docs/roadmap/items/studio-trace-delivery.md`, this order and its report.

## Cancel probe

Stop if the proposed checks require a production model or remote content, or if another order already supplies this coverage.

## Done when

Check that both failures are required, the item has its own cancellation condition and the original scope is unchanged. Attach fresh review and checks to the new head.

## Stop and ask if

Stop for a change to a protected path, milestone boundary or qualification rule.
