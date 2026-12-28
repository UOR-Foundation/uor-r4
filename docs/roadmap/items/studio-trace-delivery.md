---
id: studio-trace-delivery
title: Keep each Foundry reply trace tied to its invocation and reported cache use
milestone: M7
area: tooling
status: done
open_to: lab
needs_gpu: false
depends_on: [studio-token-activity-trace]
scope: [web/studio/foundry/studio/shell/host.js, web/studio/foundry/studio/shell/r4-agent-loop.mjs, web/studio/foundry/studio/shell/uor-r4-runtime.mjs, web/studio/foundry/studio/shell/uor-v13-worker.mjs, web/studio/foundry/studio/tools/token_trace_cache.test.mjs, web/studio/foundry/studio/tools/token_trace_lifecycle.test.mjs, web/studio/foundry/studio/vendor/prism/hologram.screens/HomeChatSurface.tsx, web/studio/foundry/studio/vendor/prism/hologram.screens/TokenTimeline.tsx, web/studio/foundry/studio/vendor/prism/hologram.token-trace.d.mts, web/studio/foundry/studio/vendor/prism/hologram.token-trace.mjs, docs/loop/tasks/studio-trace-delivery/**]
---

## Why it matters

A reader who opts into exporting one reply should never export a later reply by accident. A missing cache measurement must also remain distinguishable from a reported zero.

## What is missing

**Completed 28 December 2026.** [PR #4661](https://github.com/UOR-Foundation/uor-r4/pull/4661) closed [#4660](https://github.com/UOR-Foundation/uor-r4/issues/4660). See the [delivery checks](../../loop/tasks/studio-trace-delivery/codex-4664/REPORT.md) and [chat switch repair](../../loop/tasks/studio-trace-delivery/codex-4665/REPORT.md). The browser checks used synthetic events. Live model delivery, multiple windows and deployment remain outside this item.

### Original scope

The existing [timeline](studio-token-activity-trace.md) needs checks across consecutive replies, cancelled operations, a project view that remounts during a reply and late events from another invocation. Trace the reuse count from the V13 worker through the runtime and agent loop to the view and export. Preserve stop reasons per round.

## Cancel if

Cancel if another merged fix already covers both faults, if reproducing the faults requires private data, or if the repair would expose reply content to a remote relay.

## Done when

- Require two separate controls to fail before repair and pass afterward. One detects a late end retiring a newer reply. The other detects missing worker telemetry becoming zero.
- A new reply clears the old view and starts with metadata-only export. Verify the default file excludes token IDs and text even after the previous reply opted in.
- Match project and operation together. Check a late event, a late end, an active remount, cancellation and a successful replacement. Keep local trace content out of remote relays.
- Show and export each completed round's recorded stop reason. Keep interruption distinct from a natural end.
- Check missing, invalid, zero and positive cache counts through the worker and runtime. Keep an unavailable count unknown and describe a partial sum as reported reuse. Never synthesize token IDs.
- Build the renderer and check the timeline in a browser. Identify fixtures and untested delivery paths in the report.

## How to start

Use the existing Foundry worker and chat tests with constructed events. Compare the observed fault on the base and the repaired behavior on the proposed change. No checkpoint, GPU, hosting or release change is needed.

## Rules that apply

Follow the [charter](../../../CHARTER.md), [plan](../../../PLAN.md) and [contributor guide](../../../CONTRIBUTING.md).

## Sources

[Original timeline issue](https://github.com/UOR-Foundation/uor-r4/issues/3572) · [Initial implementation](https://github.com/UOR-Foundation/uor-r4/pull/4651) · [M7](https://github.com/UOR-Foundation/uor-r4/issues/2035)
