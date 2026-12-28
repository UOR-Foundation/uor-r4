# Attribute the D98 decision and carry the R4 workflow into the public plan

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `677c97e0c586a0785e0b18a974086f6d57aa8ead`.

## Goal

[codex] References #2904 and #2028. Earlier orders in this PR are historical. This order governs the entire PR. At `07252e83b` the first order added the integration schedule. At `e8fa51a46` the second order added the explicitly owner-approved D98 decision and source references. Review found ambiguity between the historical reports and the final scope. Keep research on geometric replies under the existing ladder.

## Scope

- `PLAN.md`, including source pins and explicit schedule provenance.
- `docs/integration/DECISIONS.md`, D98 only. Casey approved the specific decision text in the R4 coordination conversation, recorded at 03:13 UTC on 28 December 2026. The lab owns the explanation, alternatives and reversal costs.
- This PR's three order and report folders under `docs/loop/tasks/infra-loop-harness/`, codex-4654 through codex-4656. Preserve the history of the first two scopes.

## Cancel probe

Check the D98 wording against the exact entry Casey approved. Stop if it changed.

## Done when

Check earlier records for conflicting instructions, include attribution and label historical scopes. Verify new links and preserve the goal and all prior decision rows. Describe how the R4 board and evidence process transfer independently of repository CI. Run the repository checks at the resulting head and attach the exact revision to the PR. No milestone, technical rule, training, model import or deployment change.

## Stop and ask if

Cancel if the recorded D98 text differs from the approved decision. A missing approval or a new owner-only change blocks that change.
