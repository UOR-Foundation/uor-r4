# Keep trace state with the chat even without an external key

Lab: codex. Item: [studio-trace-delivery](../../../../roadmap/items/studio-trace-delivery.md). Base: `304b465b6c188aad4869945d4d676137d12f3efa`.

## Goal

[codex] References #4660 and #4661. The order at 8be6f6206 led to e4c4ffc62, which fixed replacement and missing worker telemetry. The current PlainChat caller supplies a key. Make the exported component safe when a caller changes chat IDs without supplying one. Guard cancelled and settled rounds against late callbacks.

## Scope

Only the original ten Foundry paths, this order and report. Preserve the completed checks and privacy boundary in the [first order](../codex-4664/ORDER.md).

## Cancel probe

Stop on a competing change, a need for private input, or a requirement to send token content across windows.

## Done when

Check a chat switch without an external key with export consent enabled. Check an aborted request whose provider resolves and a callback after settlement. Confirm reported reuse wording and previous browser and renderer behavior. Attach fresh exact-head review and hosted checks.

## Stop and ask if

Stop before changing the protocol, route, model, application host or publication authority.
