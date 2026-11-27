# Restore the word-ending experiment

The ordinary model packs the frozen #4315 native D11 byte-for-byte with the trained 4,096 signed i16 words and a reference to the fit receipt. Restore the original D11 and tokenizer using the [parent recipe](../codex-4315/RESTORE.md). The copy implementation and its original-ID/address behavior are pinned by [#4318](../codex-copy-id/REPORT.md).

Build the native tools and set `BASE` to the verified #4315 artifact. From a fresh extraction of the evidence packet, repack the trained state and check the actual predictions against the GPU.

```sh
cargo build --manifest-path "$REPO/Cargo.toml" --release --locked -p uor-r4-integer \
  --features p1-count-serving --bin pack-native-word-ending --bin verify-native-word-ending --bin uor-chat
```

The panel includes each raw prefix, independent reference through natural EOS, supplied factual source address, fact and instruction family, and decoded conversation. The output observations preserve the original source commit, native proposal, chosen instruction and actual native third event for every arm. The third step is present only when the second step emitted a non-EOS ID. The [independent trace audit](audit.jq) works on the frozen panel and raw observations:

```sh
jq -n --slurpfile p panel-v1/held/rows.jsonl \
  --slurpfile t measurement-v1/measured/observations.jsonl -f "$UNIT/audit.jq"
jq -n --slurpfile obs measurement-v1/measured/observations.jsonl -f "$UNIT/wording.jq"
```
