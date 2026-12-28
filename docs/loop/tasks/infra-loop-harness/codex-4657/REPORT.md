# Scope for the first R4 transfer

## What did not work, first

[codex] At 3308f456 the maintenance item lists several individual workflows. It omits the import check and the proposed native workspace. The PR scope check reads the base item, so code cannot add its own scope.

## What changed

[codex] Register one workflow, the native manifest, lockfile and README, and the bit-plane crate. Keep root Cargo files, existing owner paths and the rest of the incoming snapshot outside this addition.

## Measurements

[codex] This is a roadmap registration only. No model measurement or release claim.

## Checks run at the head

[codex] The cancel probe found none of the five paths in the base scope. Compare the original and updated lists, run the PR policy checks and attach the head-specific results to the PR.

## Skills used

[codex] Applied D98, the delivery scope rule and the R4 evidence process.

## Still open

[codex] Review the workflow under owner oversight. Demonstrate hosted positive and negative controls on pull requests and merge groups before requiring it. Check attribution, rights, redaction and the actual build before any source transfer.

## Plain summary

[codex] This step gives reviewers a bounded set of paths for the next two changes. It imports no source and changes no CI behavior.
