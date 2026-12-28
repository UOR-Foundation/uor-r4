# R4 integration and research priorities

[codex] Historical scope through 07252e83b. The [current order](../codex-4656/ORDER.md) supersedes this scope and includes the separately approved D98 entry.

## What did not work

[codex] Instrument check before editing the plan. At `677c97e0c` the plan already identifies R4 as the active line and intends its return. The first open owner direction still selects the 8 December conversion proposal. The [task selector](../../../../../crates/uor-r4-harness/src/loopnext.rs) reads the first open direction. This would leave a contributor following the older sequence.

## What changed

[codex] The integration order belongs in the existing D77 plan. This schedules the return already specified there. Earlier directions remain attributable. No change to the charter, model route, acceptance bars or owner-only files.

## Measurements

[codex] Before the planning branch, separate Git bundles of both repositories restored into empty repositories. Their branch, tag and pull head inventories matched the sources, including the Pages and archive branches. Restored main trees were `43401e406b35be2c96cb1244fbdb57fa37a19fc6` for R4 and `77215348fa688eff4b04be7ee3bc425ea5473035` here. This covers Git objects. Separate release assets, conversations, browser state and restricted work need their own records.

## Checks run at the head

[codex] At the order commit, main remained at the recorded base. The other six open pull requests touched neither PLAN.md nor an ORDER. The maintenance item is ready and explicitly covers PLAN.md. The cancellation conditions did not fire.

## Skills used

[codex] Followed the repository loop, the published roadmap scope and the first-open-row selection logic.

## Still open

[codex] Integration, contributor disposition and model qualification remain open. References #2904 and #2028.

## Plan checks

[codex] Confirmed all eight stages, the unchanged owner goal, the first open owner direction, new relative links and the absence of private machine paths in the new text. The claim-wording gate passed. The issue inventory reconciled against the separate pull request inventory. All 24 release assets had their sizes checked and SHA-256 receipts recorded. Git metadata does not include all issue events or review history. Those remain separate preservation work. This PR makes no model-quality or publication claim.
