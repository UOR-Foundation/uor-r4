# [codex] Independent weight mask for the three checkpoint arms

[codex] This tool verifies the complete saved checkpoint with the native UORBFY04 codec from commit `814b5012eee76def3496ff8a497fef5aa4d53c0e`. Build this folder against that revision of `crates/uor-r4-native-vector` at its usual relative path. The auditor authenticates the crossed parent, checks the candidate checksum, copies the explicitly allowed arrays into a fresh parent, and serializes again. The reconstructed bytes must exactly match the candidate. The last-layer PKM arm must change at least one key and one value. The head control must change a readout row. The frozen control must be exactly the parent. Unit dispatch additionally requires every designated bank to change under the real optimizer.

```sh
cargo build --offline --release --locked --manifest-path "$unit/weights/Cargo.toml"
"$audit" controls "$parent"
"$audit" pkm "$parent" "$candidate"
```

[codex] `plant PARENT FROZEN_CAPTURE CAPTURE_SHA NEW_DIR` performs a separate finite sensitivity check. On the registered synthetic prefix it changes one last-layer value row for head zero in each of two independent copies. The first row is the greatest-weight active route. The second is outside all four selected routes. The absolute i16 change is 8,192 for every coordinate of each row, directed within the representable domain. See the [capture controls](../capture/README.md) for the observed response and the [matched trial](../SHEET.md) for learned outcomes.
