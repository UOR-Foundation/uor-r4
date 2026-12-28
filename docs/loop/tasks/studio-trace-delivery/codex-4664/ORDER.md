# Keep local token traces with the reply that produced them

Lab: codex. Item: [studio-trace-delivery](../../../../roadmap/items/studio-trace-delivery.md). Base: `304b465b6c188aad4869945d4d676137d12f3efa`.

## Goal

[codex] References #4660 and #2035. Follow #4651 and #4659. Repair the M7 view of local reply events so that interruption, a natural ending and an unavailable measurement remain distinguishable. This is a delivery repair, with no change to model selection or output quality.

## Scope

Only the ten Foundry files in the [item](../../../../roadmap/items/studio-trace-delivery.md) and this task's order and report. Keep roadmap files under #2904.

## Cancel probe

Compare the base with the two reported defects. Cancel on duplicate work, a conflicting owner, a need for private inputs or remote relay of trace content.

## Done when

Require a late stream end to fail the ownership check on the base and missing cache telemetry to fail the worker check separately. Require the repaired files to pass both. Check cancellation, remount, replacement, listener cleanup, per-round completion and unknown, zero and positive cache counts. Build the renderer in isolation. Use a browser with synthetic events to inspect the actual timeline and downloaded JSON before and after consent. Report untested paths. Require fresh review and hosted checks on the exact head.

## Stop and ask if

Stop for a new telemetry source, model change, deployment, protected path or change to authority.
