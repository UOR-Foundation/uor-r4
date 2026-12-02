# [codex] Reproduce the registered causal latch

Registration `f67b3673d`, complete training/inference source `485e73675`, selected integer artifact lock `1800b1d9f`. Apple M1 CPU development experiment under D84. The stock tokenizer SHA-256 is `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`; the original model is `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. The pinned research copy of native-vector exposes only a callback on pre-selection scores. See [protocol](PROTOCOL.md) and [independent FIT](FIT.md).

From an isolated checkout, with `MODEL` and `TOKENIZER` naming these exact files:

```sh
set -eu
unit=docs/loop/tasks/end-to-end-integration/codex-4432
scratch=$(mktemp -d)
export CARGO_TARGET_DIR="$scratch/build"
sh "$unit/prepare-native.sh"
cargo build --offline --locked --release --manifest-path "$unit/latch/Cargo.toml"
bin="$CARGO_TARGET_DIR/release/ncq-causal-latch"
sh "$unit/check-parity.sh" "$MODEL" "$scratch/parity"
"$bin" fit "$TOKENIZER" "$MODEL" "$scratch/fit"
cmp "$scratch/fit/model.json" "$unit/evidence/model.json"
cmp "$scratch/fit/selection.json" "$unit/evidence/selection.json"
digest=$(jq -r .sha256 "$scratch/fit/selection.json")
for split in dev holdout; do
  "$bin" grade "$TOKENIZER" "$MODEL" "$scratch/fit/model.json" "$digest" "$split" "$scratch/$split.jsonl"
done
jq -cne --slurpfile selection "$scratch/fit/selection.json" -f "$unit/verify.jq" "$scratch/dev.jsonl" "$scratch/holdout.jsonl" > "$scratch/results.json"
cmp "$scratch/results.json" "$unit/evidence/results.json"
jq -ne -f "$unit/gate-errors.jq" "$scratch/holdout.jsonl" > "$scratch/gate-errors.json"
cmp "$scratch/gate-errors.json" "$unit/evidence/gate-errors.json"
jq -ne -f "$unit/retention.jq" "$scratch/holdout.jsonl" > "$scratch/retention.json"
cmp "$scratch/retention.json" "$unit/evidence/retention.json"
```

The label-free interface is `"$bin" read "$TOKENIZER" "$MODEL" "$scratch/fit/model.json" "$digest" "$text"`. It accepts one ordinary user message. It returns competing memory entries and self-fed output IDs. Each non-null coordinate code and recorded origin already existed at its causal native step. The two timing oracles are available only in the separate grader.

The [pinned immutable archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/bd9f97da7fd0428c8a44fa504c5ea93e9036919a/results/codex/causal-latch-4432-20261202) contains all 3,072 raw outcomes, integer parameters, DEV selection, timings and three native parity traces. SHA-256 of the compressed archive is `0caeb1cda0ff1d7a73b5976e03f105144c77f3e2e564bc5ae9bc9fd7ea04221d`. A fresh download verified every decompressed member. Holdout JSONL is `edf8bf2da04fdb0d57643219aec86d0aa483b54a74d12b602a3e6eb83d35b37b`. DEV JSONL is `5836f23fad6941df8e6c10c964566bb336aeab6e4fcfa399f0c8510282a39bc6`.

All the published articles are controlled single-message fixtures. The eight new actor pairs are the independent transfer units. Wordings are familiar; the actor and value literals are new to these study panels. Gold names/positions were available only for supervised fitting, oracle controls and grading. No reserved earlier panel was opened. Nothing in the result qualifies a GPU milestone or changes a client.

[Exact DEV JSONL](evidence/raw/dev.jsonl) and [exact held-out JSONL](evidence/raw/holdout.jsonl) are also preserved directly in this GitHub PR. Both copies have the hashes above.
