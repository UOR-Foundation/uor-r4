# Original job source witness

This Wick D11 serving experiment keeps the preceding `both` arm's guarded home release, form 1223, sentence-local history, native row reads and selective retry. It examines an otherwise unresolved rank-zero own-row pointer `[2,7,4,0,268]` with the paired-stand failure `no_bound_stand`, at offset +3 from the actual third-job opener. The original expected address comes from the existing dispatch entry and must also match the pass-local first job copy's emitted source and attempted address. The opener itself must be present in the emitted prefix.

Verified requires the distinct read that actually won and supplied the unmodified token and source at that step. The witness must share the losing read's native row coordinate and have qualified support. It can resolve only that miss. The reader still consults every later row and any other unresolved event still triggers the existing retry. No loss, optimizer, artifact write, token injection or EOS override participates in this diagnostic. The frozen D11 and packed history representation remain the replay inputs.

| Policy | Witness passed to the new decision |
| --- | --- |
| `off` | Gate disabled, with scope recorded |
| `verified` | Actual same-step selected read |
| `absent` | No presented witness |
| `wrong-address` | Same selected token at another address in the actual prompt, when present |

The wrong-address arm finds the first distinct prompt occurrence while excluding both the winning address and the original job address. It leaves the observed row evidence untouched. A missing alternate is counted separately from a wrong-address rejection. The writer input schema remains the prior address-only packet. Full pass telemetry retains the native proposal, actual emission, history, read misses, retry decision and terminal. On scoped misses, `certificate` adds the policy, anchor index, original and confirmed copy address, any alternate prompt address, presented source and token, and the decision outcome. The selected read remains in `decision.witness`.

The finite control uses the same native generator on constructed held rows. It tests a real winning read of the first copy's address, suppression of the presented witness, same-token substitution at a second prompt address, an actual native winner at a different address, no prompt alias, and a later unresolved failure on an otherwise certified first pass.

## Reproduction on Wick

Start from a private copy of the sealed `20261121-codex-relocated-job-carry/source`. Place this package at `docs/labs/question-causal-state/source-witness-retry` in that private copy.

```sh
p=docs/labs/question-causal-state/source-witness-retry
patch --fuzz=0 -p1 < "$p/native.patch"
export CARGO_TARGET_DIR="$OWNED_RUN/target"
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml
cargo test --locked --offline --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml source_witness_controls -- --nocapture
cargo build --release --locked --offline --manifest-path "$p/Cargo.toml"
for policy in off verified absent wrong-address; do
  "$CARGO_TARGET_DIR/release/source-witness-trace" "$D11" "$policy" "$SEALED_INPUT" > "$OWNED_RUN/$policy.json"
done
```

The fixed D11 digest is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. For calibration use the sealed post-home intent and relocated job-carry writer packets. Compare `off` against each respective prior `both` result after removing only the new certificate field. Compare fresh output byte-for-byte with an independent build from a clean predecessor copy, using the same source patch and dispatch.
