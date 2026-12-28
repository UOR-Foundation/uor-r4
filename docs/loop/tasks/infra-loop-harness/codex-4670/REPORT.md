# Register the import check under the PR policy build step

## What did not work, first

[codex] The first review on #4665 did not count. The full PR policy reported a missing setup row. The local subset had passed.

## What changed

[codex] Matched both orders to row 5 for hosted PR policy checks. The original [measurements and limits](../codex-4669/REPORT.md) still apply.

## Measurements

[codex] No workflow or imported source changed in this repair. Regenerating the source index from the full pinned Git tree reproduced all 2,347 entries and the pinned digest.

## Checks run at the head

[codex] Check the order and workflow diff, then obtain independent review for the updated commit. Require a counted review before queueing.

## Skills used

[codex] Applied D98 preservation and the repository review contract.

## Still open

[codex] Hosted checks, each transfer and client verification remain separate.

## Plain summary

[codex] The order now identifies the CI step for review.
