# [codex] Refit the 4411 count baseline from retained candidate state

The tool reconstructs the 4408 crossed sweep from authenticated ordered labels, original-ID request prefixes, block schedule and joins. Every committed prefix is checked through the whole response. For 4411 it reads the matched grouped masked tapes. It verifies each exchanged prefix and the full answer from the other lane in the same passage version. The only target positions are the assistant bytes represented by original IDs and their natural EOS. For input at position t, mask byte t+1 supplies the next-ID target at that boundary. A fresh BOS precedes every history and count suffixes stop at that BOS. Each train tape has fewer than 131,072 rows and fits one stock shard.

The nine suffix orders are 0, 1, 2, 4, 8, 16, 24, 32 and 64. All 108 crossed and all 654 per-pass 4411 supervised positions have at least 64 preceding original IDs. `scale` compares every sorted one-sweep physical cell with an independent readback of the pinned per-boundary next-ID tape before applying checked multiplicity. `check-merge` independently streams the complete input sum against the stock global output without rebuilding base votes. The stock CUDA reducer/elector and stock host rank heap build the deployment. The Rust auditor checks that no genuine global winner outranks a missing retained slot, validates support, successor and row key at every retained slot, and independently reapplies the lowest-ID tie rule.

No model or GPU runs when building and executing the Rust controls. An example finite run is:

```sh
cargo test --locked --offline --manifest-path "$unit/Cargo.toml"
"$tool" finite "$scratch/finite"
```

The fixture generates masked histories with an explicit BOS at each start, EOS labels, a depth-64 witness, repeated exact keys and a lower-ID successor tie. It validates independent pack readback and refuses a packed wrong successor and omitted global candidate. The stock serializer was also extracted from the patched CUDA source and built as standalone C++ on the host. Its full-size synthetic fixture emitted 21,734,384 bytes, refused deficient inventory and passed the independent Rust rank audit. The real input adapter was run as host data preparation against the six sealed TRAIN input files. It recovered 3,220 raw rows and 108 boundaries for 4408, and 28,844 raw rows and 654 boundaries each for aligned and exchanged. The digests are pinned in `src/tape.rs`. No real votes were fitted or scored by those host checks.

## Physical release procedure

Follow [the comparison sheet](SHEET.md) and the 4380 [build and lease procedure](../../../written-state-count-model/codex-4380/merge/README.md). Copy the qualified stock `merge.cu` to a new source directory, apply `stock-exact.patch` there with `patch -p1`, and build both AOT SM89 executables. The patch adds a host retention mode and leaves stock CUDA kernels and prior CLI modes in place. Qualify integer SASS, load the approved release pins, reserve fresh paths on Wick, and obtain the independent physical FIT before real shard or score execution.

In the physical finite controls, compare the stock shard to the independent candidate fixture byte for byte. Exercise the stock merger on separately copied fixture candidates and verify the full doubled stream. Qualify the 4411 layout against a synthetic sufficient inventory and an insufficient inventory, with separate review before real TRAIN. The 4380 finite stress controls also include a successor which only wins after cross-shard summation.

```sh
"$stock_shard" "$scratch/finite/fixture.rows" "$scratch/finite/physical.cells"
cmp "$scratch/finite/expected.cells" "$scratch/finite/physical.cells"
cp "$scratch/finite/physical.cells" "$scratch/finite/second.cells"
printf '%s\n' "$scratch/finite/physical.cells" "$scratch/finite/second.cells" > "$scratch/finite/merge.list"
"$stock_merge" 4096 "$scratch/finite/merged.bin" "$scratch/finite/merge.list" "$scratch/finite/double.cells"
"$tool" verify-finite-double "$scratch/finite/expected.cells" "$scratch/finite/double.cells"
"$stock_merge" --finite-pack-4411 "$scratch/finite-exact"
"$tool" verify-finite-pack "$scratch/finite-exact/global.cells" "$scratch/finite-exact/table.bin"
"$tool" prepare "$train4408" "$train4411" "$scratch/tapes"
for arm in crossed aligned exchanged; do
    "$stock_shard" "$scratch/tapes/$arm.rows" "$scratch/$arm.one-sweep.cells"
    "$tool" scale "$arm" "$scratch/tapes/$arm.json" \
        "$scratch/$arm.one-sweep.cells" "$scratch/$arm.delta.cells"
done
for arm in frozen aligned exchanged; do
    dir="$scratch/$arm"
    mkdir "$dir"
    printf '%s\n' "$scratch/crossed.delta.cells" > "$dir/deltas.list"
    if [ "$arm" != frozen ]; then
        printf '%s\n' "$scratch/$arm.delta.cells" >> "$dir/deltas.list"
    fi
    { printf '%s\n' "$base"; cat "$dir/deltas.list"; } > "$dir/merge.list"
    "$stock_merge" 21734384 "$dir/stock-table.bin" "$dir/merge.list" \
        "$dir/merged.cells" --exact-4411
    "$tool" check-merge "$base" "$dir/deltas.list" "$dir/merged.cells" "$dir/merge.json"
    "$tool" pack "$dir/merge.json" "$dir/merged.cells" "$dir/stock-table.bin" \
        "$tokenizer" "$approved_manifest" "$dir/deployed"
    "$tool" verify "$dir/merge.json" "$dir/merged.cells" "$approved_manifest" "$dir/deployed"
done
```

Use absolute paths. The retained 4388 base is `codex-4388-count-fit.k6ljUxeu/rental-readback.AFQOEHKS/fit-output/fit/global.cells` under Wick's corpus run directory. It is 60,072,266,299 logical bytes on the zstd-compressed ZFS dataset and has SHA-256 `5ea5a3de2b1edc49edbc2a36c3b64db62ba210bba5e136bcb98405d1d1f7dca7`. Authenticate it at release before giving it to the merger. The full global output per arm has comparable logical size. Gate actual available space and account for verification reads and the archived output before the lease starts. The release manifest must bind the base, all tape and code identities, device, exact byte allocation, and evaluation projection. The final per-arm deployment contains only `table.bin`, `tokenizer.json` and `manifest.json`, with the approved manifest SHA in the `train_manifest_sha256` field. See the separate [ordinary count adapter](../count-client/README.md) for a TRAIN-only release.

Physical candidate fitting, the AOT machine-code audit, the full-size synthetic pack via the AOT executable and same-prompt scoring remain open. Host finite success supplies no matched count score.

## Two Wick dispatch releases

Stage the `count/` directory on Wick in a new `codex-4411-count-dispatch.*` ZFS directory. Run a locked release build and place its target outside `count/`. The retained AOT shard and merger, their machine-code audit, and the host fixture live in `codex-4411-count-build.Kh18l99H`. The checked-in spec generator resolves the historical stock CUDA reader, its independent Rust reader, the authentic count client, the 4411 adapter and controls, and both private TRAIN packets.

```sh
root=/mnt/plexpool/uor-r4-corpus/runs
build="$root/codex-4411-count-build.Kh18l99H"
# Run from the new dispatch directory containing count/.
export CARGO_TARGET_DIR="$PWD/target"
cargo test --locked --offline --manifest-path count/Cargo.toml
cargo build --locked --offline --release --manifest-path count/Cargo.toml
tool="$CARGO_TARGET_DIR/release/v4-4411-count"
{ find count -type f -print0; printf '%s\0' target/release/v4-4411-count; } |
    LC_ALL=C sort -z | xargs -0 sha256sum > source-members.sha256
count/make-spec.sh finite "$build" "$tool" > spec.finite.json
count/prepare-release.sh finite spec.finite.json "$PWD/finite-release" "$PWD/finite-run"
```

The synthetic reviewer reviews the exact GO, sheet, source and AOT pins. The dispatch requires the independent FIT to contain lines `GO SHA-256 <pin>`, `SHEET SHA-256 <pin>`, and `Disposition: PASS for the 4411 count physical synthetic qualifier.` The fourth argument is the reviewer-provided FIT SHA. The output path is fixed by GO. Review and release the TRAIN phase only after the new synthetic qualifier is sealed. The TRAIN FIT disposition is `Disposition: PASS for the 4411 count TRAIN fit and ordinary TRAIN scoring.`

```sh
count/dispatch.sh finite-release/GO.json "$finite_go_sha" "$finite_fit" "$finite_fit_sha"
count/make-spec.sh train "$build" "$tool" "$PWD/finite-run" > spec.train.json
count/prepare-release.sh train spec.train.json "$PWD/train-release" "$PWD/train-run"
count/dispatch.sh train-release/GO.json "$train_go_sha" "$train_fit" "$train_fit_sha"
```

The dispatcher refuses a busy Wick GPU, an occupied shared lock, unexpected physical identity or insufficient ZFS capacity. The lock is held for the complete dispatch. The synthetic phase checks exact shard votes, cross-file doubling, same-file refusal, full exact packing and four numeric-versus-CUDA readbacks that exercise natural EOS, the cap, lookup miss and depth 64. A distinct base/delta fixture adds six before/after readbacks. At prefix `0,70`, the base elects ID 31 with three votes over ID 32 with two. The delta raises ID 32 to four votes, so the packed winner changes and each free reply still reaches EOS. At prefix `0,71` the lower-ID tie remains stable. Prefix `0,72` uses the zero-order fallback before the delta and its new order-2 context afterward. The verifier rejects a different ID with the same per-order vote totals. TRAIN preparation requires a sealed synthetic qualification with these checks.

The independently pinned stock reader receives only original-ID prefix CSV, table bytes, cap and EOS identity. The TRAIN dispatcher preserves the numeric request and raw GPU TSV for each of the 288 comparisons, and verifies the stock GPU and authentic ordinary adapter against the same projection and deployment before grading. All three outputs remain TRAIN only.

`train-run/portable.tar.zst` contains the three deployments, comparison summary and release/parity receipts. The raw count data, ordinary messages, labels, answer traces and complete grades stay in the sealed Wick run. The dispatcher hashes the archive, independently extracts it to a fresh local directory and verifies every member. For off-host readback, authenticate `portable.sha256`, extract to an empty private directory and check the enclosed `portable/SEALED` and `portable/members.sha256`. Each destination is fresh and no phase publishes externally.
