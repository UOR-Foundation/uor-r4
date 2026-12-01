# Historical ordinary-client replay on Wick

Run this package after the physical device replay and a separately reviewed Wick release. The final historical inputs come from the published, checksum-verified [4361 custody restore](../../codex-4361/REPLAY.md) and the pinned original CoQA source. Use the original corrected count and frozen V3 members. The [custody member manifest](../historical-run/custody.sha256) gives the independent pins. Verify the complete physical output at intake with its `COMPLETE` and `members.sha256`, before issuing the Wick release. The release and collector then bind the exact completed device rows.

From the repository root, build with the installed Linux Rust toolchain.

```sh
unit=docs/loop/tasks/end-to-end-integration/codex-4386
export CARGO_TARGET_DIR=/absolute/path/to/private/build/target
cargo test --locked --release --manifest-path "$unit/historical-client/Cargo.toml"
cargo build --locked --release --manifest-path "$unit/historical-client/Cargo.toml"
cargo build --locked --release --manifest-path "$unit/grade/Cargo.toml"
```

The approved GO JSON supplies `lab` = `codex`, `unit` = 4386, `decision` = `v4-historical-222`, `rows` = 222, and `cap` = 32. It also supplies `client_sha256`, `capture_sha256`, `grade_sha256`, `physical_complete_sha256`, `physical_rows_sha256`, `device_go_sha256`, `projection_sha256`, `gpu_uuid`, `frozen_sha256`, `counts_sha256`, and `blind_seed_sha256`. Generate the private seed on Wick with `umask 077; head -c 32 /dev/urandom > blind.seed` before authoring the GO. The caller supplies the independently approved GO SHA-256. Preserve the seed separately from the rater material.

```sh
umask 077
"$CARGO_TARGET_DIR/release/butterfly-historical-client" \
  "$go" "$trusted_go_sha" "$client" "$CARGO_TARGET_DIR/release/butterfly-historical-grade" \
  "$manifest" "$checkpoint" "$tokenizer" "$tape" "$histories" "$coqa" \
  "$physical_dir/historical.rows.jsonl" "$physical_rows_sha" \
  "$frozen_rows" "$frozen_sha" "$count_rows" "$counts_sha" "$seed" "$out"
```

Supply a fresh private output directory on Wick. The collector verifies both binaries and its own executable against the release. It checks the physical receipt manifest hash, its seven exact member pins, the approved device GO, physical UUID, no-JIT environment, fixture verdict, every row's projection identity, and the archives' baseline pins, and the independent tokenizer, model, manifest, tape, role sidecar, and CoQA pins. It requires the complete ID set 1–222 for all inputs. The physical projection re-encodes the role prefix before releasing it to the device. The grader independently re-encodes the role prefix and reconstructs the target using the original CoQA record.

Each row starts one fresh ordinary CLI from only the five causal role messages. The output retains the trace, unmodified stdout and stderr, process exit code and wall time. Wall time covers launching and waiting for the process and collecting its output. It includes trace generation. The collector compares against the device output before admitting a row to the grader. It compares full prefix and its little-endian ID hash, all emitted IDs including stop IDs, stop reason and stdout bytes. Any mismatch aborts the capture with the row ID and the first unequal zero-based index where applicable. The verification continues to use the published deterministic grader for exactness and stop diagnostics.

`stream-diagnostics.json` has per-arm stream multiplicity, first-ID and first-content frequencies, wrong first-content frequencies, and paired V4-versus-V3 wins and losses on the reference endpoints. Its whitespace-only first-ID histogram counts only content IDs whose decoded bytes are entirely ASCII whitespace. Raw trajectories, private input material and reference labels remain on Wick.

The recipient packet is in `booklet/` and consists of `blind.jsonl`, `blank-evaluation.csv` and `RUBRIC.md`. Seeded per-row ordering reproduces A–D assignments with the exact same private seed. Historical labels, model identities and stop diagnostics stay outside the packet. Keep `blind-key.jsonl` and the seed private. The packet shows human-readable text using a replacement character for invalid UTF-8. The collector preserves the original bytes. `COMPLETE.json` binds the grade and packet outputs. Its human-grading status is unmeasured until independent readers return judgments.
