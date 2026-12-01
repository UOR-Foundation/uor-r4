# Ordinary reply comparison on released TRAIN pairs

[codex] The input is the exact 178 released rows from #4371. Its registrar selected 89 A/B prompt pairs and froze their original target IDs. Both endpoints and the suffix table saw training exposure relevant to these rows. Compare recovery on this exposed cohort. The 26 reserved pairs and official evaluation have no entry point in this driver.

## Build and check

From the repo, build on Wick using its pinned Rust toolchain. The scorer crate uses the original #4363 dialogue type, the #4371 TRAIN intake, and the same ordinary role encoder the frozen V3 client uses.

```bash
eval=docs/loop/tasks/written-state-count-model/codex-4381/eval
cargo test --locked --manifest-path "$eval/Cargo.toml" --target-dir "$target"
cargo build --release --locked --manifest-path "$eval/Cargo.toml" --target-dir "$target"
bash "$eval/run-wick.sh" check "$target/release/fullfit-training-reply-eval"
```

The static check pins original artifacts and tools, independently encodes every ordinary role array, checks original reference bytes, and exercises a changed final question and two leaky inputs. The last two must be refused by the common encoder. The synthetic scorer tests cover exact output, a mutated opening, an interior mutation, early and delayed EOS, a censored prefix, corrupt replay order and unexpected trailing data.

## Run under the separate evaluation FIT and release

Supply the immutable deployment directory with `table.bin`, `manifest.json` and `tokenizer.json`. The separate top-session evaluation release JSON uses schema `uor-r4.4381-eval-release/1`, integer `unit:4381`, `lab:"codex"`, `decision:"run-released-train-only"`, `v3_gpu_evidence:"fresh-wick"`, and these fields.

| Field | Bound content |
|---|---|
| `scorer_sha256` | Built `fullfit-training-reply-eval` |
| `driver_sha256` | Exact `run-wick.sh` |
| `ordinary_count_sha256` | Built `uor-chat` with the exact-suffix ordinary mode |
| `fit_path` and `fit_sha256` | Absolute Wick path and digest of the separate independent evaluation FIT |
| `table_sha256` and `manifest_sha256` | Exact fitted table and deployment manifest |
| `full_fit_members_sha256` | Complete fit manifest, verified during release preparation |

[codex] Before invoking the pinned evaluation driver, compare the digest of the fit directory’s `members.sha256` with `full_fit_members_sha256` and verify every listed file from that directory. The pinned driver verifies the deployable inputs used for scoring. It relies on the separate release check for the complete fit manifest.

```bash
bash "$eval/run-wick.sh" run "$target/release/fullfit-training-reply-eval" "$ordinary_count_cli" \
  "$deployed" "$go_eval" "$go_eval_sha" "$new_wick_run_dir"
```

The driver takes one exclusive Wick GPU lock. It verifies the sm_89 device, runs the frozen GPU calibration, and reruns both frozen step-3422 V3 endpoints using the pinned #4371 CUDA evaluator, cubin, and independent ordinary V3 ELF. It records byte comparison to each historical GPU row file as a regression check. The published CUDA path has two EOS slots that both contain original ID 1. The V3 and suffix ordinary clients and both numeric suffix readers use ID 1 to stop and cap generation at 128 IDs. Only actual self-fed picks enter future context. The count ordinary client reads role/content JSON alone and both numeric readers receive only the causal original-ID prefix.

The retained GPU and historic Rust numeric suffix traces must agree on the full trajectory, every lookup order and winner count, and stop. The new ordinary count client must match all those decisions, the original prefix digest and count, and the independent tokenizer byte decode. The V3 grading requires fresh physical and ordinary agreement on full emitted IDs and stop, including the observed EOS when present. Grade every reply for correct opening, first wrong original ID and its zero-based position, exact through EOS, and exact visible bytes. Report paired totals, the largest wording family and its complement, each wording family, coarse versus fine opposing opening groups, and count lookup order distributions. The group split uses the zero endpoint's originally defined group map across all three arms.

Timings in the raw count rows include total process elapsed for each projection. The ordinary count CLI also records binding and validation, role encoding and bounded history setup, and decode separately. Whole process timings include startup, OS process scheduling and output. The original V3 evaluator reports whole GPU and whole cold client panel elapsed, with startup, loading, validation and trace work included. Those totals cannot isolate hot V3 context or decode throughput. Count prefill and decode timing should be reported independently, with prompt IDs and emitted IDs as their denominators, without a cross-arm speedup claim.

Keep capture directories private. `comparison.json` contains the consolidated aggregates, `score/*/rows.jsonl` contains detailed grades, and the surrounding directories contain the raw traces and response bytes. `score/suffix/openings.tsv` has a header and preserves the registered row order with columns `id`, `actual_opening_id`, `effective_order`, and `winner_support`. Completion requires verifying `members.sha256` and the `COMPLETE` marker.
