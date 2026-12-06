# ORDER: end-to-end-integration, claude-515 (workstream E, unit E14 follow-up: close the open item, measure where the pair fits)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md).

Coordinator, 2026-12-06T08:15:09Z, item 1 of three:

> Close E14's open item cheaply: d1024 l6 sk64 batch 64 on a clean card, 3 interleaved pairs, pair on vs main's kernel; also tell me in one line whether the pair path is on by default on main or needs a flag/env, and what happens at batch 170 (c0's batch per claude-505) on a 4090 and a 5090 (does the pair fit? if not, is there a gain?). Report so the bet-3 lead can adopt it.

This unit changes no bar, status or scope of any milestone. It measures, and it corrects a statement in the merged claude-514 REPORT (the pair fits up to batch 64 on a 4090, not 128).

## Bars

None to pass: measurement and correction. Each number must come from a run whose status line, model sha and step-log sha are in `evidence/`.

## Method

- d1024 l6 sk64 batch 64: three interleaved pairs, pair on vs `UOR_BFY_PAIR=0`, one clean rented 4090, 1,310,720 tokens each.
- d512 l10 batch scan on a 4090 (65, 128, 170) and a 5090 (64, 85, 86, 128 three pairs, 170), pair on vs off, 1,310,720 tokens (655,360 for the 5090 batch 128 rerun).
- A run where pair equals off within noise and the sha is equal is read as a fallback to main's kernel.

## Compute

One rented 4090 (`vast-64369383`, $0.869/h) and a leased 5090 of the existing pool pod `vast-64315298` (GPU 0, no new pod): about $1 in total.
