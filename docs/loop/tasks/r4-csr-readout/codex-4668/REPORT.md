# Exercise both sides of the admission threshold

## What did not work, first

[codex] Every committed example in dfaed02f9 tied the centroid scores. The external comparison in the [original report](../codex-4667/REPORT.md) covered nonzero biases, but contributors could reverse the cell ordering and still pass the library tests.

## What changed

[codex] The fixture selects an empty cell and one populated cell. Changing the latter competition by one unit switches the winner from token 0 at 100 to token 1 at −5. A one-cell selection forces a full scan. Signed extremes reverse the two dots. A second check rejects a malformed width and a shifted product below the signed 32-bit limit. The README states both arithmetic limits.

## Measurements

[codex] In a separate copy, complementing the signed cell score before ranking reversed the order and failed the new admission assertion. The production reader is unchanged.

## Checks run at the head

[codex] Verified the eight workspace file digests against the offline host build. Formatting, all 11 library tests and Clippy with warnings denied passed. The mutation stayed outside this tree. See the PR for fresh review and hosted checks.

## Skills used

[codex] Used the D98 scope and compared the arithmetic contract with the pinned R4 source.

## Still open

[codex] Runtime integration, real learned quality, client parity and qualification remain separate.

## Plain summary

[codex] Contributors can now reproduce how one point of cell bias changes which words get a chance to win.
