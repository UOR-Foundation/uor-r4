# Ordinary exact-suffix count capture for 4411

This adapter invokes the original `uor-chat --exact-suffix` interface on the sealed native experiment's ordinary projection. It re-encodes each conversation with literal-roles v2, checks the original-ID prefix, and gives the child executable only the conversation and generation cap. All three count deployments are checked before opening the projection. The fitted count tables and the frozen count table occupy the same 22,000,135-byte envelope, including the tokenizer and manifest. Training exposure is accounted for in the separate count fitting receipt.

Build from a checkout with the adjacent `panel` and the workspace tokenizer and exact-suffix table sources. Use the checked-in Cargo lockfile.

```sh
cargo build --locked --release --manifest-path count-client/Cargo.toml
v4-recurrent-count-client controls TOKENIZER NEW_CONTROL_DIR
v4-recurrent-count-client preflight GO GO_SHA PACKET NEW_PREFLIGHT_JSON
v4-recurrent-count-client capture GO GO_SHA PACKET NEW_CAPTURE
v4-recurrent-count-client grade GO GO_SHA PACKET CAPTURE CAPTURE_RECEIPT_SHA NEW_GRADE_JSON
```

The release document has this shape. The deployment order is frozen, aligned, exchanged. `training_manifest_sha256` binds each deployment to the count fitting receipt referenced by its actual manifest.

```jsonc
{
  "schema": "uor-r4.4411-count-client-release/1",
  "cohort": "train",
  "adapter_sha256": "<release adapter executable SHA-256>",
  "client": {"path": "/absolute/path/to/original/uor-chat", "sha256": "<executable SHA-256>"},
  "packet_members_sha256": "<ordinary packet members.sha256 SHA-256>",
  "projection_sha256": "<projection.json SHA-256>",
  "deployments": [
    {"arm": "frozen", "directory": "/absolute/frozen/deployed", "manifest_sha256": "<SHA-256>", "training_manifest_sha256": "<SHA-256>"},
    {"arm": "aligned", "directory": "/absolute/aligned/deployed", "manifest_sha256": "<SHA-256>", "training_manifest_sha256": "<SHA-256>"},
    {"arm": "exchanged", "directory": "/absolute/exchanged/deployed", "manifest_sha256": "<SHA-256>", "training_manifest_sha256": "<SHA-256>"}
  ],
  "transfer": null
}
```

For an authorized transfer, use `"cohort": "transfer"` and provide `transfer` with `train_packet`, `train_packet_members_sha256`, and `train_grade` containing the native TRAIN grade's `path` and `sha256`. Preflight checks the native TRAIN gate before opening the transfer projection. Grading also joins that TRAIN grade identity to the sealed transfer truth.

Capture retains exact message JSON, each raw exact-suffix trace, and its stdout bytes. The receipt binds those files, the release, the executable and the three deployed packages. Each trace records original IDs, effective suffix orders, winning counts, stop, prefix digest, and timings. The grader uses these count observations directly. It checks EOS, cap and lookup miss against the original emitted IDs and checks stdout against the pinned tokenizer's decoded bytes. Lookup miss after correct text remains an incomplete reply.

The grader uses the panel's first-error, repetition and exact paired sign logic. Per-arm scores report exact EOS, decoded content, affected and unaffected pairs, complete four-reply groups, stops and motion from the frozen output. The count contrasts are separate from the native TRAIN gate. Synthetic controls exercise perfect replies, fixed original content, exchanged question answers, a cap, and lookup misses. They reject forged EOS text, an inconsistent stop, a zero winning count, an impossible suffix order, the wrong prefix and a truncated deployment. Controls execute without a model.
