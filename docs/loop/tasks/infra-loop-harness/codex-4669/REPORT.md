# Review incoming source across the R4 transfer

## What did not work, first

[codex] The earlier check accepted the small bit-plane workspace only. It rejected the standalone native core and every incoming Studio or research component. A list of origins written in the same change as a copy would also allow a contributor to accidentally name a different source revision.

## What changed

[codex] Preserve the PR and merge-group identity checks and the read-only hosted job. The [workflow](../../../../../.github/workflows/r4-import.yml) inspects every tracked object under `r4/` and `web/r4-studio/` on import changes. It rejects links, unrecognized formats, malformed text, selected secret markers and unexpected native entries. It checks incoming Markdown and runs the existing Foundry delivery contracts for Studio and workflow changes. Existing documentation continues through the wording check.

The original workspace paths remain covered by the host build. Newly transferred source requires two files.

* `r4/SOURCE.json` records the [pinned source](https://github.com/Casey-allard/R4/tree/06a39da972db687e8dcf24b5803355c3c97850a0). From a clean Git object store use `git ls-tree -rz 06a39da972db687e8dcf24b5803355c3c97850a0`. Keep Git order. Encode each record as an array of path, mode string and object ID. Serialize the outer array with JavaScript JSON.stringify and one final LF. CI pins the SHA-256 of that file.
* `r4/IMPORTS.json` contains one object per new destination with source, target, change, author, terms and verification fields. Use `copy` for an identical Git blob and `adapt` for a reviewed change. Name the owning PR and the verification evidence in the verification field. Keep the registry current. A later source revision requires a reviewed snapshot update.

Only the isolated host crates r4-bitplanes and uor-r4-core are eligible for offline compilation. Check their manifests, library targets, membership and absence of dependencies. Keep CUDA, research, tooling, evidence and incoming web source under static inspection. No training, credentials, publication or GPU access.

## Measurements

[codex] A private source fixture used 28 original core files alongside the existing workspace. The static checks accepted the exact inventory and rejected a changed copy, a missing record, a symlink, an unrecognized binary path and a modified snapshot index under both event shapes. This measures the control only.

## Checks run at the head

[codex] Extracted the shell block and checked its syntax. Ran its event and static portion in local Git fixtures and ran all three Foundry contract files locally. The hosted workflow checks the real merged workspace and the compiler rejection control. The core fixture is outside this PR.

## Skills used

[codex] Applied D98 preservation and review procedures with the owner-approved workflow scope.

## Still open

[codex] The records cannot prove authorship, rights or correctness of an adaptation. Review these in each PR. Static checks do not establish device execution, browser behavior, secret clearance or training quality. Native tests run submitted code with read-only permissions. No claim of sandbox isolation.

## Plain summary

[codex] Contributors can trace a transferred file to its original version. Host builds and Studio contract checks remain distinct from the evidence needed to ship a model.
