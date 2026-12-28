# Make stage-one admission independently reproducible

Lab: codex. Item: [r4-csr-readout](../../../../roadmap/items/r4-csr-readout.md). Base: `658acce25a8ae8ff61ac286dab1b1c80242804cb`.

## Goal

[codex] For #4663 and #4664, resolve the review of dfaed02f9. Every committed centroid was tied. Make a wrong ranking fail without the external comparison driver.

## Scope

Only the isolated native README and readout_tests.rs, this order and report. Preserve the [first order](../codex-4667/ORDER.md) and its source and behavior.

## Cancel probe

Stop if the fixtures already discriminate the ordering, ownership has changed, or the repair requires a runtime or dependency change.

## Done when

Exercise a mixed selection, bias-driven change in admission, extreme signed activations, malformed shape and out-of-range scaled score. Verify that reversing centroid order fails the new check. Clarify the signed intermediate width. Check the isolated workspace offline and request fresh review.

## Stop and ask if

Stop on any change to rights, protected paths, serving defaults or qualification.
