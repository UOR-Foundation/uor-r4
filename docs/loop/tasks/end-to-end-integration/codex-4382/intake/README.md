# Released TRAIN source-address inventory

[codex] Build the two-stage Rust instrument and run it against the frozen Wick inputs with a new private destination.

```bash
cargo test --locked --offline --manifest-path "$intake/Cargo.toml" --target-dir "$target"
cargo build --locked --offline --release --manifest-path "$intake/Cargo.toml" --target-dir "$target"
bash "$intake/run-wick.sh" "$target/release/released-source-inventory" "$fresh_wick_destination"
```

[codex] The inventory command accepts only the pinned tokenizer and the 178 original role-array files selected by checksum from the sealed 4381 ordinary-client capture. Each role array ends with the final user question. The command binds the original prefix IDs using the shared protocol-2 serializer and records original content token occurrences for each turn. Each occurrence carries an absolute prefix coordinate, the original ID, and half-open serialized and original-byte ranges. Split UTF-8 byte pieces remain byte offsets. A synthetic protocol space can produce a zero-byte original interval. Literal protocol marker tokens, separators and EOS are excluded from the content occurrence set.

[codex] The runner seals the candidate file before dispatching the grader. Only the grader opens the pinned 4371 annotated source and reference tapes. It re-encodes every row, checks that the inventory reconstructs exactly, checks the original role and prefix joins, and verifies the annotated original passage bytes and Unicode scalar offset. Repeated original IDs at other addresses never authenticate the annotated source.

[codex] The grade records the original annotated bytes and trimmed content bytes, the original token range covering those trimmed bytes, and the exact direct-copy token range when every original reply content ID can be consumed from that address. A direct copy can begin earlier than its byte cover if the template's leading reply space is a separate token. The last-192-ID window is counted independently for both ranges. Representation classes distinguish an exact direct copy, a contextual byte mismatch that requires re-encoding, and an otherwise matching byte range that crosses a token boundary. Counting byte coverage only locates the annotation. Exact whole content IDs also require the direct-copy test. The authorized full turn is the original passage-bearing first user turn, which also contains its framing and first question. Its candidates retain those positions, while the grader identifies the original answer span separately.

[codex] The abstract zero-authorized-candidate control has a single final question and a valid empty passage role set. In real TRAIN rows, an empty rival set instead means no additional address carrying the target opening ID. A rival is counted once at each distinct original token position. Exact reply-ID sequences at other addresses are counted as rivals because token equality does not identify the occurrence.

[codex] Only safe aggregate counts, stage hashes and finite-control outcomes are kept in repository evidence. The ordinary role arrays, inventory and per-row annotations remain on Wick. This static result measures source availability and ambiguity for the released TRAIN cohort. It does not measure address selection, the writer's termination, or transfer to held data.
