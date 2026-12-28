# First R4 source transfer under D98

## What did not work, first

[codex] The full source workspace combines serving, experiments and training. A full copy would bring in unresolved dependencies and unrelated behavior. The sign projection applies a row scale and shift. The three-plane dot returns a raw sum. Substituting one for the other would change readout values.

## What changed

[codex] Adapted two self-contained integer paths from Casey Allard's R4 revision `06a39da972db687e8dcf24b5803355c3c97850a0` under the owner's MIT authorization for original material. The [component record](../../../../../r4/uor-r4-native/README.md) identifies the two original blobs and source ranges. The new workspace uses borrowed slices with width, overlap, padding and overflow checks. No model, data, third-party library, browser bundle or deployment change.

## Measurements

[codex] On the Mac, compared the port against the original core built from that Git revision. Tested 18 widths from 1 through 4,096 with 13 constructed inputs per width and seven rows. Both encoders matched every packed word. Both row results matched across 1,638 paired comparisons on valid inputs. Padding was cleared in the constructed rows. Wider arithmetic on extreme inputs is covered by the new reference tests separately. No trained weights or performance measurement.

## Checks run at the head

[codex] Verified the destination was empty, both source IDs matched, and all six staged file digests matched the reviewed port. Locked offline Cargo metadata identified one library at the intended path with unit tests enabled and no dependencies. Host build, tests, formatting and strict Clippy passed on the staged bytes. The PR carries the revision-specific policy, CI and review results.

## Skills used

[codex] Applied D98, review of attribution, direct comparison with the pinned code and independent integer reference tests.

## Still open

[codex] The component is separate from the existing engine. Admission, ranking, stopping, full answers, SIMD128, recovery, cost and client parity require their own evidence.

## Plain summary

[codex] This change brings the row arithmetic into UOR-R4 so contributors can build it locally without a model or GPU. It leaves current applications unchanged.
