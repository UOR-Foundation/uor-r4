# 4388 historical matched replay

Build on Wick with a locked dependency graph. Keep each measurement in a new private Wick directory.

```sh
unit=docs/loop/tasks/written-state-count-model/codex-4388
export CARGO_TARGET_DIR=/absolute/path/to/private/4388-eval-target
cargo test --locked --release --manifest-path "$unit/eval/Cargo.toml"
cargo build --locked --release --manifest-path "$unit/eval/Cargo.toml"
harness="$CARGO_TARGET_DIR/release/v4-matched-count-eval"
cargo build --locked --release --target x86_64-unknown-linux-musl --manifest-path "$unit/eval/Cargo.toml"
rental_harness="$CARGO_TARGET_DIR/x86_64-unknown-linux-musl/release/v4-matched-count-eval"
```

Reuse the 4379 SM89 `replay` executable in the qualified 4380 build and the Rust `exact-suffix-count` numerical reader. Both use `read TABLE.bin CAP EOS_ID PROMPT_IDS_CSV`. The count ordinary client must expose the 4381 `--exact-suffix` entry point. Build the latter two with the same reviewed source used for the fit. Bind the exact staged executable hashes, even when reusing a build. Verify the AOT SM89 SASS and absence of PTX from the pinned replay in the rental admission. The previously qualified Wick copies are at `/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-4380.f8bJahlc/integer-build/{replay,table}` at SHA-256 `accd156723b15fe600231a89035f151cf26126fb521ac82d00dc35d615770e4d` and `b44546a442596b7c1473cc4769f9bc3cec63c8c49eaeaaca78be833a2cde8ef2`, respectively. Rebuild and repin the replay if its Wick-linked libraries cannot load on the rental.

Both GO files use `schema` = `uor-r4.4388-eval-go/1`, `unit` = 4388, `lab` = `codex`, `rows` = 222, `cap` = 32, and the fixed `projection_sha256` below. Both bind `sheet_sha256`, `fit_sha256` for the independent evaluation review, `harness_sha256` for that phase’s executable, `table_sha256`, `manifest_sha256`, `fit_seal`, and the assigned `gpu_uuid`. The `fit_seal` is the digest recorded in the published fit’s `SEALED`, which must match the fit root’s `COMPLETE`. Independently verify the complete fit member ledger before releasing either phase. The harness cross-checks the supplied seal and ledger, deployment and exposure identities, and all three fit readback pairs. The top session supplies each independently approved GO digest from its release record.

## Rental

Stage a fresh directory with only `v4-matched-count-eval` from the portable build, the AOT `replay`, `table.bin`, the fit’s `SEALED` and `members.sha256`, the digest-bound `projection.json`, the evaluation sheet and FIT, and the device GO. Take the projection from `/mnt/plexpool/uor-r4-corpus/runs/20261129-codex-4386-historical.ouoXDWmn/projected/projection.json`. The digest is `4887b374e2cdf7105def8f816ee65b768b1515678a389dde4e25ae1c631de1e2`. Each row has an integer ID and its original causal prefix. Include only these filenames in the input allowlist. The executable also refuses extra JSON properties or mismatched projection bytes. Reference labels, raw messages, V4 captures and the tokenizer stay on Wick.

After lease, no-other-process and runtime library checks, set GO `phase` = `device` and include `replay_sha256`. Run under the lease watcher with the same accepted GPU UUID. Run the established rental initial and tail checks, and record the GPU UUID, driver and elapsed time. The binary independently checks UUID, SM89 and disabled PTX JIT before reading any prompt.

```sh
umask 077
export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES="$leased_gpu_uuid"
./v4-matched-count-eval device GO-DEVICE.json "$trusted_device_go_sha" FIT-EVAL.md EVAL-SHEET.md \
    SEALED members.sha256 ./replay table.bin projection.json measured
(cd measured && find . -maxdepth 1 -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > measured.sha256
tar -cf measured.tar measured measured.sha256 GO-DEVICE.json
sha256sum measured.tar
```

Restore the archive on Wick and independently compare its digest, verify every member and inspect `measured/COMPLETE.json`. Preserve raw traces, per-process timings and receipts. Close the lease after the readback. The previous V4 physical trace was already released by 4386. This phase executes only the matched count reader.

## Wick

Issue a separate Wick scoring GO after verified return. Set `phase` = `wick-score` and add `device_go_sha256`, `device_complete_sha256`, `ordinary_sha256`, and `numeric_sha256`. Point the harness to the verified measurement directory and unchanged fitted deployment with `table.bin`, `tokenizer.json` and `manifest.json`, totaling 20,661,285 bytes.

```sh
umask 077
history=/mnt/plexpool/uor-r4-corpus/runs/20261129-codex-4386-historical.ouoXDWmn
"$harness" score "$score_go" "$trusted_score_go_sha" "$fit" "$sheet" "$fit_stage/SEALED" "$fit_stage/members.sha256" "$history" \
    "$verified/measured" "$deploy" "$count_client" "$numeric_reader" "$new_wick_output"
```

Each ordinary process receives the same five role messages in a fresh invocation. The numerical readers receive only the original-ID prefix. The tokenizer reconstructs reply bytes from the physical and numeric count IDs on Wick and those bytes must match the ordinary client's raw stdout. The count trace must match physical IDs, orders, support counts and stop. The fresh ordinary V4 archive must match the pinned previously released ordinary and physical V4 in prefix, emitted IDs, stop and raw bytes. The existing 4386 grader independently reconstructs the source labels from original CoQA and the historical tape and reproduces its released grade hash. Raw process stdout, stderr, timings and traces remain Wick-private. `pairs.json` retains the per-row grades. `summary.json` reports paired success cells, stop counts, first-divergence offsets and distributions for cold process wall times and count binding, prefill, and decode times. `first_complete_word` requires a following ASCII whitespace byte unless the reply stops on natural EOS. `first_word` preserves the released historical whitespace-segment endpoint.

The frozen 4386 historical pins are in the checker, the [original input custody manifest](../../../end-to-end-integration/codex-4386/historical-run/custody.sha256), and the [release](../../../end-to-end-integration/codex-4386/HISTORICAL-CLIENT-GO.json). The raw client rows digest is `1a097df6d077d1f93aba07f7c7ab0abd8528fa61b902f1668f4899b87ddcfeed`. The raw 4386 physical rows digest is `20c8d9cdaf79db1b8c29ff4b1090f152d25ef5ce1c18d9b00bb94af130d8966d`. The 4386 deterministic grade digest is `8b722a43dac2f7844e0d27a08dd262a98a9b3247b1a4fe7c63b9f2c6d0f136d6`.
