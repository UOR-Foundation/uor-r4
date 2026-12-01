# [codex] Grade complete cold replies on the 4395 TRAIN roster

This standalone grader reads restricted inputs on Wick and prints aggregate counts. The roster has sixteen rows in eight pairs. The roster receipt binds their order and authentic prompt and reference IDs. Capture roots have frozen, true and exchanged arms, each with a capture.json in the 4390 capture schema. Each selected ordinary/physical pair of trajectories must have identical prefix hash, token IDs, stop, response bytes and state boundaries. The grader recomputes the prefix hash and response bytes with the pinned tokenizer.

```sh
cargo test --locked --offline --manifest-path score/Cargo.toml
cargo build --locked --offline --manifest-path score/Cargo.toml
v4-full-reply-score ROSTER ROSTER_SHA TOKENIZER RELEASE RELEASE_SHA ORDINARY_ROOT PHYSICAL_ROOT
```

For historical inputs, verify the 4391 ordinary and physical capture manifests and evaluation release against the sealed 4391 custody manifests before invoking the grader. For a future release, obtain the release hash and capture checksums from the completed execution receipts. Keep roster, release and captures under restricted custody.

Exact match requires every original response token ID and the natural terminal EOS in at most 32 proposals, and exact decoded bytes. Normalized match also requires natural EOS. It accepts differences in UTF-8 letter case, runs of whitespace and terminal periods, exclamation points and question marks. Internal punctuation, digits and word order are preserved. Normalization can conflate case-sensitive names or utterances distinguished by terminal punctuation. It gives no credit for other paraphrases. The two metrics are reported separately. A cap, misplaced EOS, missing EOS and an over-cap sequence cannot pass, even with matching decoded bytes.

The two reference assignments grade each prompt against its own answer and its partner's answer. A pair passes only when both directions pass under the same assignment. The first wrong offset is zero-based and includes EOS and length mismatch. Lengths count committed IDs, so EOS occupies one slot and a capped sequence has 32 content IDs. Exact prompt-suffix echo is a narrow diagnostic. A reply can reuse text elsewhere in its conversation or passage, or reproduce the gold by copying. The roster rules exclude previous verbatim assistant targets and this diagnostic does not identify the mechanism producing a matching reply. A match to the partner reference detects that particular content substitution. These checks do not detect arbitrary contradictions, establish conversational usefulness or demonstrate transfer.

## Future cold capture

Use the existing [4390 ordinary and physical commands](../../codex-4390/eval/README.md) with the 4391 role projection and artifacts bound to the new checkpoint release, then pass the two capture roots and the pinned release to this grader. The existing driver validates and executes all 178 rows in the released TRAIN projection. Its hard-coded projection census prevents passing an eight-pair projection to those commands. If dispatch is limited to these sixteen prompts, the capture driver needs explicit subset support before use. The scorer accepts capture roots containing only these rows, provided the release and backends use the compatible schema. Keep the references out of both capture clients.

## Historical baseline

The selected historical 4391 trajectories agreed across 48/48 ordinary and physical rows. For each of frozen, true and exchanged, none of 16 prompts matched either target by exact IDs or by normalized content, and none of eight pairs matched in both directions. Each arm hit the cap on 16/16 with zero natural EOS and first incorrect original ID at offset zero on 16/16 for both assignments. Two of sixteen targets occupied 32 IDs, the same length as the capped streams. No exact prompt-suffix echo was observed.

On Wick correct reference replay passed 16/16 responses and 8/8 pairs under both metrics. Exchanging the references failed 16/16 responses and 8/8 pairs under both metrics. The four finite grader tests passed. Baseline scoring reused sealed captures. It performed no new model execution.
