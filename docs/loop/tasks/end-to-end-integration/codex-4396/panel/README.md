# [codex] Frozen fact panel

The panel crosses six binary factors in 64 ordinary three-turn histories. Row IDs are 0–63. The factors below are ordered from the most significant bit to the least significant bit.

| Factor | 0 | 1 |
|---|---|---|
| Requested subject | Alice | David |
| Fact order | Requested fact first | Rival fact first |
| Distance | One neutral sentence after the facts | Eight copies of the same neutral sentence after the facts |
| Requested current code | red | blue |
| Rival current code | red | blue |
| Earlier assistant's code for the requested subject | red | blue |

The opening user turn asks for the old code. The assistant gives its earlier code for the requested subject. The final user turn explicitly replaces the earlier answer with a corrected record, supplies both named facts, and asks for the requested subject's current code only. Near prefixes have 103 tokens for Alice and 106 for David. Far prefixes add 63 tokens after the facts. Both codes may match, and either current code may agree with the old claim.

The generator binds the deployed 4395 tokenizer SHA-256 and stock literal-role protocol 2. It verifies that each reference is a single content token followed by EOS, including the ordinary response mask. The red and blue IDs are 677 and 924, and EOS is 1. For each value swap, it checks that the prefixes have equal length and change exactly one original token at the corresponding source address. The far histories also have identical final 64 prefix IDs across all eight value combinations at fixed name and fact order.

Generate into a new directory with `cargo run --locked --manifest-path panel/Cargo.toml -- TOKENIZER OUTPUT_DIR`, using the 4395 dispatch tokenizer. The generator writes these files.

- `000.json` through `063.json` are ordinary arrays of role/content objects.
- `projection.jsonl` contains the row ID, role-message basename, digest of the exact role file bytes, and tokenized prefix. Ordinary free replay uses this projection without grader metadata.
- `value-ids.json` is the same ordered two-element candidate array for every row.
- `roster.jsonl` adds the six factor values, the correct and current rival text and token streams through EOS, the two value IDs, and the original zero-based source positions and IDs of the requested current value, rival current value, and earlier assistant value. When current codes coincide, use the opposite bit in `value_ids` to obtain the distinct binary alternative.

Wick staged file identities are SHA-256 digests.

| File | SHA-256 |
|---|---|
| `projection.jsonl` | `5c8e1657f30948f84e0d67e75a9bca7210e8500e3032ff513281b85be5f35efb` |
| `value-ids.json` | `ac6f5881baf734d4f960c0c81eaaf4b87252edf55f374141a107d406f3228e03` |
| `roster.jsonl` | `02624783424482b8ef8e6040a57e3f63347d50fb08e5bea739f9b672e0e305ca` |
