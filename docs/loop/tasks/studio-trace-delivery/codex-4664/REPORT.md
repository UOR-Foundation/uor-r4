# Foundry reply trace delivery

## What did not work, first

[codex] In an offline Chrome fixture on 304b465b6, the exported trace first identified the replacement reply. After a late end and stale final from the prior reply, the downloaded file identified the old reply again. The old view only matched the chat. In a separate worker fixture, absent reuse telemetry became zero. An intermediate repair cleared the local reference on an unrelated end. A first renderer build omitted the sibling frame entry from its isolated archive.

## What changed

[codex] Match a project trace by chat and operation. A new start clears the view. A matching local end retires the remount reference. Keep the trace local and retain the original end payload on the relay. Key the viewer by trace so a new reply starts with content export off. Keep round outcomes separate during repair attempts. Preserve unavailable reuse counts through the V13 worker and runtime. Sum only reported values and label them accordingly.

## Measurements

[codex] Using synthetic IPC and the actual component in Chrome 159, sent an old start and trace, then a replacement start and trace in the same chat. Downloaded the replacement metadata, delivered the old end and final, and downloaded again. On the repaired view both files identified the replacement. Checked consent, a content download, default redaction on the next reply, remount, stale events and listener removal. The worker fixture returned unknown for omitted, invalid and null telemetry while preserving zero and 41. The WASM response was constructed.

## Checks run at the head

[codex] From the Foundry studio directory, run `node --test tools/token_trace_cache.test.mjs tools/token_trace_lifecycle.test.mjs tools/reader_model_entry.test.mjs`. Compare late local and remote ends with a matching end. Build from `vendor/prism` using the locked dependencies and `vite build --config vite.shell.config.mts --base ./` with the sibling frame source present. The isolated build passed with large chunk warnings. The PR records review and hosted checks for the exact revision.

## Skills used

[codex] Traced local events and window relays, compared the original and repaired paths in a browser, and checked the downloaded JSON with synthetic content.

## Still open

[codex] No production engine, real multiwindow session, durable storage, model quality, deployment or full hosting transition was tested. The existing timeline document and new task status need separate maintenance under #2904.

## Plain summary

[codex] A reply keeps its own timeline and export choice. Readers can distinguish missing cache data from a reported zero and see how each round ended.
