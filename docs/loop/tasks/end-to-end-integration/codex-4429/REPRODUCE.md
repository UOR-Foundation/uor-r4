# [codex] Reproduce the S24 evidence

At package revision `0581054d6` the Mac fit produced the primary evidence. The follow-up crossover ran from `4d4c3946c` after its [fixed-weight registration](CROSSOVER.md). The commands below use the completed checkout containing both executables. The workstation's artifacts are 20.9 MiB each and are kept outside git.

| File | SHA-256 |
|---|---|
| Original `kv-ptr.uorbfy04` | `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` |
| Tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |
| Correct fit | `d2000057907bbb6c0dfc71a7cb2f571b1c8e30dab94fb6fc42a0a35ecb2358b2` |
| Exchanged fit | `d387e85a9ad534f2141a600ed2013e5b45a089ea32116a149bf373bc6855675c` |
| Raw primary observations | `ef8e7240c79682cc40710dea5a0c31f6660ff8b828da9a5238b00fd3af896f8a` |
| Raw crossover | `78a6d0d8f37d9d8b90e41e773e3107a08a52d8e4cf1281642b2d9a14e2af6e88` |

From the repository root, the independent evidence check only requires jq 1.7 or later and the published observations.

```sh
set -eu
unit=docs/loop/tasks/end-to-end-integration/codex-4429
tmp=$(mktemp -d)
cd "$unit"
jq -es --slurpfile old ../ncq-001s/s21b/evidence/one-article.jsonl \
  -f verify.jq evidence/observations.jsonl > "$tmp/summary.json"
cmp "$tmp/summary.json" evidence/summary.json
jq -es --slurpfile fit evidence/observations.jsonl \
  -f verify-crossover.jq evidence/crossover.jsonl > "$tmp/cross.json"
cmp "$tmp/cross.json" evidence/crossover-summary.json
```

For a complete native workstation replication, start in the repository root. The native programs refuse unexpected inputs. Both executables require fresh output destinations. Use the checkout with the pinned native library and the owner's authorized D84 workstation environment. The example input locations are those used on the Mac.

```sh
set -eu
unit=docs/loop/tasks/end-to-end-integration/codex-4429
inputs=/Users/casey.allard/uor-r4-ncq-inputs
tmp=$(mktemp -d)
export CARGO_TARGET_DIR="$tmp/build"
cargo build --release --offline --locked --bins --manifest-path "$unit/s24/Cargo.toml"
"$CARGO_TARGET_DIR/release/ncq001s24" "$inputs/tokenizer.json" "$inputs/kv-ptr.uorbfy04" "$tmp/fit"
cmp "$tmp/fit/observations.jsonl" "$unit/evidence/observations.jsonl"
"$CARGO_TARGET_DIR/release/crossover" "$inputs/tokenizer.json" "$inputs/kv-ptr.uorbfy04" \
  "$tmp/fit/correct.uorbfy04" "$tmp/fit/exchanged.uorbfy04" \
  "$tmp/fit/observations.jsonl" "$tmp/crossover.jsonl"
cmp "$tmp/crossover.jsonl" "$unit/evidence/crossover.jsonl"
shasum -a 256 "$tmp/fit/"*.uorbfy04
```

The [pinned research archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/1c429c1ee1d9faebbf188682a9d4e34cab0ed3b6/results/codex/ncq-s24-relational-step-2026-12-02-0581054) contains both trained endpoints, both raw observations, the two reconstructed summaries and SHA256SUMS. An authenticated download from this exact revision matched the original checksums for all six data files. The original training inputs retain their prior custody.
