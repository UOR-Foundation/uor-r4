# Transfer the signed integer CSR readout

Lab: codex. Item: [r4-csr-readout](../../../../roadmap/items/r4-csr-readout.md). Base: `658acce25a8ae8ff61ac286dab1b1c80242804cb`.

## Goal

[codex] Deliver #4663 under D98 after #4657. Preserve both the ordinary and recalled winners for a validated, nonempty partition and representable signed integer scores. Keep M4 qualification and the served engine unchanged.

## Scope

Only the isolated native README, `r4-bitplanes/src/lib.rs`, `readout.rs`, `readout_tests.rs` and this order and report.

## Cancel probe

Inspect current main, claims and the original source. Stop if main has the selector already, a competing owner has the work, attribution is uncertain, or it needs a new dependency, runtime change or private fixture.

## Done when

Check both winners and scores against the pinned source with constructed inputs. Include mixed and empty selections, nonzero centroid bias, extreme activations, ties, signed shifts and unsupported tables. Omitting recall must change the winning token in a constructed case where the recalled ID would otherwise be excluded. Check offline host build and tests, scope, attribution, fresh review and hosted checks.

## Stop and ask if

Stop for any change to rights, protected paths, serving defaults, published models, live hosting or qualification rules.
