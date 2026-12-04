# ORDER: end-to-end-integration, claude-487 (CI gate for the `uor-r4-integer` serving builds; no code change)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-486](../claude-486/REPORT.md) and [claude-472](../../m7-parity-library-cli-browser/claude-472/REPORT.md).

## Owner approval

Casey (owner) asked, on `2026-12-04T20:07:58Z` in the project thread: make `main` build the serving features of `uor-r4-integer` again (`chat-client,butterfly-v4-client` for `uor-chat`, and the Studio WASM), and add a CI step so this cannot recur silently. No rented pods (D94).

[claude]'s reading: the first half was done by claude-486 (#4476, merged 15:14Z the same day) after the request was written against `e2e248857`. The remaining ask is the CI step, plus re-checking both named builds on current `main`.

## Work

1. Re-run both named builds on current `main` (`96e5d861`).
2. Add `.github/workflows/serving.yml`, path-filtered and advisory like `discrete.yml`.
3. REPORT; PR; fresh review; queue.

## Native-space contract (D85)

No model, training, artifact or benchmark change; no source file changes. One workflow file and this folder.

## Scope

- `.github/workflows/serving.yml`
- `docs/loop/tasks/end-to-end-integration/claude-487/**`
