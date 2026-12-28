# Keep trace state inside one chat

## What did not work, first

[codex] The existing PlainChat keys the timeline by chat ID. In an offline browser fixture using the same exported component without a caller key, the previous chat's timeline remained visible after switching chats at e4c4ffc62. The original fixture had inherited the caller key and missed this case.

## What changed

[codex] A keyed child owns the subscription, events and export state. Home trace chunks now go directly to local listeners. The agent loop ignores callbacks after settlement and rejects an aborted round even if its provider resolves. The type comment describes reported reuse counts only.

## Measurements

[codex] In Chrome 159 with synthetic events, switched chats while content export was enabled. The old timeline disappeared, the next reply opened with content off, and the default downloaded file excluded content. The old callback sequence still exported the replacement. Checked cancellation followed by resolution and callbacks after completion with constructed providers.

## Checks run at the head

[codex] Reused the [initial comparison](../codex-4664/REPORT.md) for the original faults. Checked the final files against the isolated renderer archive. Ran the cache, lifecycle and reader suites, the offline browser fixtures and the Vite renderer build. All passed. The large chunk warning remains. The PR records exact revision checks and independent review.

## Skills used

[codex] Traced state ownership at the component boundary and checked the event order against actual browser downloads.

## Still open

[codex] Production engine, actual multiwindow sessions, deployment, model qualification and roadmap maintenance remain separate.

## Plain summary

[codex] Changing chats now discards the previous timeline even if the caller reuses the same component. A cancelled provider cannot report a successful end by returning late.
