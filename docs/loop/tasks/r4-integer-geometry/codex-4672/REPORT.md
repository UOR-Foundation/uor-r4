# Checked E8 and icosian tables

## What did not work, first

[codex] The distance and round-trip checks accepted a reversed relative product. They also accepted an exchange of phases one and three. The new order check rejects both faults. In particular, for the unit quaternions j and i, ji is −k and ij is k.

## What changed

[codex] Added [the table API](../../../../../r4/uor-r4-native/crates/uor-r4-core/src/lib.rs) to the isolated native workspace. The existing bit-plane and readout sources are unchanged. The [four adaptation records](../../../../../r4/IMPORTS.json) refer to the [public R4 snapshot](https://github.com/Casey-allard/R4/tree/06a39da972db687e8dcf24b5803355c3c97850a0). The source inventory lists paths, modes and blob identifiers. It does not import those other implementations.

## Measurements

[codex] On constructed inputs, the independent Hamilton product checked a(a⁻¹b) = b for 14,400 ordered pairs. Right multiplication by i checked the order of all 120 addresses across 30 cosets. The dot checks covered 256 signed extreme vectors for the 240 E8 roots and zero sentinel and 16 extreme vectors for the 120 icosians. Invalid indices and invalid base or phase combinations were rejected.

## Checks run at the head

[codex] On a Linux CPU with Rust 1.97.1 and the GPU hidden, ran `cargo build --workspace --all-targets --locked --offline` and `cargo test --workspace --locked --offline` from the isolated workspace. Eleven reader and bit-plane tests and five table tests passed. The source digests matched before and after.

In two separate copies, replaced a⁻¹b with ba⁻¹ and exchanged right multiplication by i and −i. In each copy `cargo test --locked --offline -p uor-r4-core --lib` returned 101. Only `relative_and_right_phase_order` failed. The clean inputs remained untouched.

The import policy accepted the proposed file set under local pull request and merge group fixtures. An independent byte and mode check rejected a changed source and an executable flag. Hosted checks follow on the PR.

## Skills used

[codex] Used the D98 source and path review, the integer group definitions and a separate arithmetic oracle.

## Still open

[codex] These checks establish the table operations on the stated inputs. Training, model serialization, serving, client parity, speed and M4 qualification remain separate.

## Plain summary

[codex] The library can check a geometric address and find the group element relating two addresses. The multiplication order matters even when the distance looks right.
