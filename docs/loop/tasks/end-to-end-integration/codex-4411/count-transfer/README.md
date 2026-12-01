# [codex] Execute the count comparison on the completed native 4411 transfer

The existing ordinary count adapter already accepts the sealed transfer packet and checks the native TRAIN gate. The count TRAIN CUDA wrapper fixes its roster at 96 and its projection at the original TRAIN hash. This path leaves both intact. It invokes the same adapter and stock CUDA replay for the exact 200 already scored native transfer prompts. It reads no raw held source and builds no new panel. A completed negative native transfer can still supply the authorized projection.

From Wick, stage this directory and set the already completed native transfer and count TRAIN run paths. Use new sibling release and output paths in an owned ZFS directory under the corpus runs tree.

```sh
./prepare.sh "$native_transfer_run" "$sealed_count_train_run" \
    "$stage/count-transfer-release-v1" "$stage/count-transfer-run-v1"
```

Preparation first admits the sealed native TRAIN gate. It then checks the existing native transfer and count TRAIN releases and their relevant sealed members. It does not take the GPU lock. The independent FIT must include the following literal prefixes and values from the GO and its supplied digest:

- `GO SHA-256 <digest of GO.json>`
- `SHEET SHA-256 <.source.sheet>`
- `NATIVE TRANSFER GRADE SHA-256 <.inputs.native_grade_sha256>`
- `PROJECTION SHA-256 <.inputs.projection_sha256>`
- `Disposition: PASS for the 4411 matched count transfer scoring.`

```sh
"$stage/count-transfer-release-v1/dispatch.sh" \
    "$stage/count-transfer-release-v1/GO.json" "$go_sha" "$independent_fit" "$fit_sha"
```

Dispatch revalidates both origins, checks Wick ZFS capacity, acquires the existing exclusive GPU lock without waiting and checks the UUID and idleness. The stock CUDA client takes only the table, projection IDs, cap and EOS. The parity reader verifies 600 ordinary/device pairs before the authentic adapter grades. Private messages, replies, and traces stay in the sealed output. This execution path performs no publication or aggregate cross-system comparison.
