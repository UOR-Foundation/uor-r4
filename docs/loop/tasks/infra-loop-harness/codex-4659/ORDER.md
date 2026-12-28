# Bring the two R4 integer row operations into an isolated workspace

Lab: codex. Item: [infra-loop-harness](../../../../roadmap/items/infra-loop-harness.md). Base: `13a8d2c5f843c7b4fff32a4b490f8afd22f14893`.

## Goal

[codex] References #2904 and #2028. Begin D98 stage 2 after #4655 and #4656. Transfer the sign projection and the signed three-plane row operation from the pinned R4 source. Preserve the two different output units. Keep the default runtime and root workspace unchanged.

## Scope

- `r4/uor-r4-native/` manifest, lock, README and `crates/r4-bitplanes/` only.
- This order and report only.

## Cancel probe

Check the base for a conflicting destination. Check both Git blob IDs and the source paths against the attribution ledger. Cancel on an unexplained source, access to private data, an existing destination or an unverified build requirement.

## Done when

Compare packed words and row results with the pinned implementation on valid inputs. Check malformed rows, padding, shape, arithmetic bounds and signed scale. Verify the exact Cargo library target and host build in isolation. Attach hosted checks and fresh review to the PR.

## Stop and ask if

Stop if the change requires a different license, a dependency, an engine switch or a change to the model or serving contract.
