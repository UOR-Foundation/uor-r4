# TRAIN staging and D11 readback on Wick

The fixture stages exact original user token spans from the signed TRAIN tape. The previously verified opposing qualifiers identify the three ordered gold byte ranges. The serving `Query::scope_triples` enumerates all candidate tuples in their native order. The packet preserves every address tuple, including same-admission rivals and coordinate aliases. Only staging and offline evaluation use gold annotations.

The learner packet uses little-endian words. A u32 version (2) and a u32 pair count precede the records. Each record has a u32 family followed by its TAKE and DEFER sides. A side contains a counted array of candidate byte spans (two u32 words) and native points (96 i16 words), a counted array of candidate triples (three u32 point indices), and the gold triple index (u32). Pairs follow the ascending signed pair ID. Folds 0 through 7 each exclude their numbered family. Fold 8 uses all eight families.

## Reproduce the measured artifacts

Run the checked recipe on Wick from the research checkout. It verifies the exact archived packer, TRAIN packet, both physical fit outputs, and the **18-entry** registered configuration at SHA-256 `00ac7dbe16722b10dbedf029e6c0aee7ae708172f9dcccb6f60273ebe86c99e5`. The packer validates the original registered component paths on Wick, regenerates all TRAIN annotations, and reconstructs the nine D11 envelopes from the matched earlier artifacts. The recipe compares the new outputs to the published digests for the nine D11s, per-fold bindings, readers and manifests. It requires an unused output directory.

```sh
set -eu
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
here=docs/loop/tasks/m2-train-grounded-replies/codex-4281
work=$(mktemp -d "$r-reproduction.XXXXXXXX")
bash "$here/fit/verify-repack-wick.sh" "$work/models"
```

The D11-only checksum ledger is `c91b335b056456f0586efc2a6aea8f536985c98bb0f16fe738c89ca44364a2c9`. The full ledger is `c72be3b521290d37fb7ace121644f55670bd7b4dfebe757e45c301b2563cf466`. Restoring the already packed result from the private prefix packet uses the signed parent and archived payloads. [Offline artifact restoration](../RESTORE.md) · [Published registration](../evidence/fit-config.sha256)

## Re-stage the inputs or repeat the physical fit

The locked Rust package uses the original workspace crates and the predecessor's measured nine-fold manifest. The bound TRAIN tape has two opposed sides per pair. Its raw byte spans and original token addresses come from the actual current user turn. The 48 unbound sentinel rows are counted separately. Use the archived measured executables for an exact comparison. These commands use `r`, `here` and the unused `work` created above.

```sh
p=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
base="$p/fit-physical-v1/models"
codec="$p/custody-v1/signed/tokenizer.json"
tool="$r/build-fixture-v2/target/release/scope-margin-fixture"
"$tool" stage "$base" "$codec" "$p/custody-v1/teacher.jsonl" \
    "$p/fit-physical-v1/primary.words" "$work/train"
cmp "$work/train/scope-pairs.bin" "$r/train/scope-pairs.bin"
cmp "$work/train/annotations.jsonl" "$r/train/annotations.jsonl"
bash "$here/dispatch-wick.sh" fit "$r/fit-config-v1.sha256" \
    00ac7dbe16722b10dbedf029e6c0aee7ae708172f9dcccb6f60273ebe86c99e5 \
    "$work/lease-fit" "$work/fit"
cmp "$work/fit/primary.words" "$r/device-fit-v1/primary.words"
cmp "$work/fit/repeat.words" "$r/device-fit-v1/repeat.words"
```

To inspect the registered fresh panel, load the actual baseline and candidate D11s with the same framed prompts. The per-row inventory records exact address matches, the one-based gold rank, all rivals at the gold distance, and the signed gap to the strongest wrong tuple. The unchanged SM89 ranker consumes the common query packet.

```sh
reference="$r/panel-v2/fresh/reference.json"
"$tool" replay "$base" "$codec" "$base" "$reference" "$work/replay-baseline"
"$tool" replay "$base" "$codec" "$work/models" "$reference" "$work/replay-fit"
cmp "$work/replay-baseline/queries.bin" "$work/replay-fit/queries.bin"
```

The selection, actual ordinary trace and supported writer transitions have independent receipts. [Physical verification and commands](../evidence/physical/README.md)
