# Reproduce S23 on the Apple M1

Use the S23 worktree on the owner's D84 workstation. The fit was pinned at `dfa9427fa14429c84ac3ea35f5a6e17eefa43602`, ordinary inference at `75a4784110a102f296ef206155cb60aabf8480aa`, and the probe audit at `a1d3daa4557ed92a66fbc4329961e1282e6810a7`. The delivered source includes the detached auditors. To inspect the original execution revisions from a fresh clone after the squash merge, fetch the preserved PR history with `git fetch origin refs/pull/4401/head`. The historical Claude-468 reproduction on its previously published panel is in [CONTROL-REPRODUCTION.md](CONTROL-REPRODUCTION.md).

| Input | SHA-256 |
|---|---|
| Literal-role BPE tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |
| NCQ starting checkpoint | `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` |
| Claude-468 s5000 checkpoint | `2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d` |
| Original ordinary `uor-chat` executable | `b7c0f0274e075f9c40340beba3356039d80b1852cf65b4f80c053d4d9c317136` |
| Sealed 14-endpoint trainer receipt | `1fbf2b28f5057acd9368d24182a810a1efa8049d82652fd324582a0705579db9` |
| Sealed 224-row trainer log | `2aae404bcf3256a3cee16db46ebe8f7f169485cda9a41a222b0d4a6134a9bc8e` |

Run the blocks in order from the repository root in one shell. Cargo's locked dependencies must be available locally. The session directory below is unique so a rerun preserves the original evidence.

```sh
set -eu
umask 077
repo=$(git rev-parse --show-toplevel)
main=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
unit="$repo/docs/loop/tasks/end-to-end-integration/codex-4424"
tok=/Users/casey.allard/uor-r4-ncq-inputs/tokenizer.json
ncq=/Users/casey.allard/uor-r4-ncq-inputs/kv-ptr.uorbfy04
wick="$main/local/codex/ncq-s23-inputs/claude468-s5000.uorbfy04"
chat="$main/.worktrees/claude-468-wording-balance/local/target/release/uor-chat"
out=$(mktemp -d "$main/local/codex/s23-reproduce.XXXXXX")
export CARGO_TARGET_DIR="$main/target/codex/ncq-s23-reproduce"
cargo build --release --locked --offline --manifest-path "$unit/s23/Cargo.toml" --bins --examples
bin="$CARGO_TARGET_DIR/release"
ex="$bin/examples"
"$ex/check_roster" "$tok" > "$out/roster.json"
"$bin/ncq001s23" surface "$tok" "$out/surface.jsonl"
```

Run the frozen-model comparisons and the 13 native state interventions. Each baseline file contains 192 DEV rows, complete self-fed streams and matched controls. The trained reader uses the actor, two-fact subset of 48 DEV rows.

```sh
for name in ncq wick; do
  case "$name" in ncq) ck="$ncq" ;; wick) ck="$wick" ;; esac
  "$bin/ncq001s23" infer "$tok" "$ck" "$out/$name.jsonl"
  "$ex/audit_inference" "$tok" "$out/$name.jsonl" > "$out/$name-audit.json"
  "$bin/probe" "$tok" "$ck" "$out/$name-probe.jsonl"
  "$ex/client_parity" "$out/surface.jsonl" "$out/$name.jsonl" "$tok" "$ck" "$chat" "$out/client-$name"
  cmp "$out/$name.jsonl" "$unit/evidence/baseline/$name.jsonl"
  cmp "$out/$name-probe.jsonl" "$unit/evidence/probe/$name.jsonl"
done
jq -es -f "$unit/s23/audit-probe.jq" "$out/ncq-probe.jsonl" "$out/wick-probe.jsonl" > "$out/probe-summary.json"
jq -es --slurpfile ncq "$out/ncq.jsonl" --slurpfile wick "$out/wick.jsonl" -f "$unit/s23/audit-donor.jq" "$out/wick-probe.jsonl" > "$out/donor.json"
cmp "$out/donor.json" "$unit/evidence/probe/donor.json"
```

Recreate the 14 native endpoint files on the frozen 16-row TRAIN surface. Seven arms share the same examples in each of two schedules. The auditor checks all supervised source addresses, tensor permissions, update chains and native endpoint TRAIN grades. Every comparison below uses the independently published receipt pin.

```sh
fit="$out/fit"
pin=1fbf2b28f5057acd9368d24182a810a1efa8049d82652fd324582a0705579db9
"$bin/train" "$tok" "$ncq" "$fit"
cmp "$fit/train-steps.jsonl" "$unit/evidence/fit/train-steps.jsonl"
cmp "$fit/train-receipt.json" "$unit/evidence/fit/train-receipt.json"
"$ex/audit_train" "$ncq" "$tok" "$fit" > "$out/train-audit.jsonl"
cmp "$out/train-audit.jsonl" "$unit/evidence/fit/train-audit.jsonl"
"$ex/endpoint_changes" "$ncq" "$fit" "$pin" > "$out/endpoint-directions.jsonl"
cmp "$out/endpoint-directions.jsonl" "$unit/evidence/fit/endpoint-directions.jsonl"
for seed in 11 29; do
  for arm in local trunk odd local_exchanged trunk_exchanged zero frozen; do
    name="$arm-$seed"
    ck="$fit/$name.uorbfy04"
    "$bin/ncq001s23" infer-trained "$tok" "$ck" "$fit/train-receipt.json" "$pin" "$out/$name.jsonl"
    "$ex/audit_inference" "$tok" "$out/$name.jsonl" > "$out/$name-audit.json"
    "$ex/client_parity" "$out/surface.jsonl" "$out/$name.jsonl" "$tok" "$ck" "$chat" "$out/client-$name" "$fit/train-receipt.json" "$pin"
    cmp "$out/$name.jsonl" "$unit/evidence/trained/$name.jsonl"
  done
done
```

The ordinary-client receipts check token IDs, output bytes and stopping reasons. Baseline logs and audits are in `evidence/baseline/`, probe rows in `evidence/probe/`, fit receipts in `evidence/fit/`, and trained inference in `evidence/trained/`. The native files are reproducible private outputs. The Apple M1 comparisons establish CPU development diagnostics. The reported replication units are whole articles. All input and scoring paths above use the registered S23 TRAIN and DEV surfaces.
