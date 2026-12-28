# Check incoming R4 changes on pull requests and queued merges

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `2bd69d490469da02de94d7ba912d328d3c930b2b`.

## Goal

[codex] References #2904, #2028 and #4655. D98 stage 1 needs a substantive check of incoming native builds. Keep the established five contexts and merge queue. Evaluate the merged tree on both events, including a negative compiler control.

## Scope

- `.github/workflows/r4-import.yml`
- This order and report only.

## Owner approval

[codex] For `.github/**` Casey answered "Approve the workflow and conditional enforcement" in the R4 coordination thread, confirmed by 2026-12-28T12:41:04Z. This covers a read-only hosted check on pull requests and merge groups. Only after hosted success and deliberate rejection on both paths may maintainers require it alongside the existing five. This PR changes no branch settings.

## Cancel probe

Check the effective main rules and existing workflow. Cancel if a required context already compiles the isolated incoming workspace and rejects a broken revision.

## Done when

Check the event identities, path routing, read-only permissions and absence of credentials, publishing, caches and GPU jobs. Demonstrate clean and broken revisions locally. Run the PR policy and claim checks. Record hosted evidence separately as it becomes available.

## Stop and ask if

Stop before enforcing an unverified check or changing another branch rule.
