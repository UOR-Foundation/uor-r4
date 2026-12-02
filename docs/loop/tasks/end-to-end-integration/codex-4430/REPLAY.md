# [codex] Reproduce the native language-key studies

The primary fit ran on the Apple M1 at `7b3a334d803fc7c2d6df369174dec5339dea1cfd`. The write-gate fit ran at `00f68ed86b197c234b78e7df50822f49482a2b10`. The no-fit collision read ran at `8343da63abdaae6f015b7c06ea93931a3d8d4010`. All input and output operations use the same Rust-native tokenizer, checkpoint representation and greedy recurrent step. The training path consumes measured recurrent coordinates and serialized projection choices. The supplemental attachment does not replace the ordinary model or add an answer to its transcript.

From the repository root on the authorized workstation, provide an empty scratch parent for outputs. Each runner creates its own new directory and exits if that directory already exists. The fitted key files, small writer gate, and all raw results are committed in this unit.

```sh
set -eu
unit=docs/loop/tasks/end-to-end-integration/codex-4430
tok="$HOME/uor-r4-ncq-inputs/tokenizer.json"
model="$HOME/uor-r4-ncq-inputs/kv-ptr.uorbfy04"
tmpdir=$(mktemp -d)
export CARGO_TARGET_DIR="$tmpdir/build"
cargo build --offline --locked --release --manifest-path "$unit/key/Cargo.toml"
"$CARGO_TARGET_DIR/release/ncq-state-keys" "$tok" "$model" "$tmpdir/primary"
"$CARGO_TARGET_DIR/release/write_gate" "$tok" "$model" "$tmpdir/primary" "$tmpdir/write"
"$CARGO_TARGET_DIR/release/write_gate" "$tok" "$model" "$tmpdir/primary" "$tmpdir/collision" "$tmpdir/write/gate.json"
cmp "$tmpdir/primary/observations.jsonl" "$unit/evidence/observations.jsonl"
cmp "$tmpdir/write/gate-observations.jsonl" "$unit/evidence/write/gate-observations.jsonl"
cmp "$tmpdir/collision/gate-observations.jsonl" "$unit/evidence/collision/gate-observations.jsonl"
jq -es -f "$unit/verify.jq" "$tmpdir/primary/observations.jsonl" > "$tmpdir/primary-summary.json"
cmp "$tmpdir/primary-summary.json" "$unit/evidence/summary.json"
jq -es --slurpfile primary "$tmpdir/primary/observations.jsonl" -f "$unit/verify-write.jq" "$tmpdir/write/gate-observations.jsonl" "$tmpdir/collision/gate-observations.jsonl" > "$tmpdir/write-summary.json"
cmp "$tmpdir/write-summary.json" "$unit/evidence/write-summary.json"
```

| Data | SHA-256 |
|---|---|
| Original NCQ checkpoint | `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e` |
| Original tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |
| Primary observations | `c9fcccc1fc8e7d75f8b7be38a239c456154bb7e3800a3e1e8b2985ca9bc6918e` |
| Fitted causal gate | `8647a842aa6c20c2b95804b16a51f7a7b18493032f55753a7e34eff04a21b3a2` |
| Write-gate observations | `96feb07426a066a0333e3783e2e99959c180fd152613c563c20051315371bc69` |
| Suffix-collision observations | `f38f87f17eebc89672f3db9db91ec6b79534223b934009518e060bdbaeabb87d` |

The primary data include keyed hashes of the full entry-key sequence and the observed strict winners and ties. Replaying the pinned inputs verifies the underlying entry scores and vocabulary search. The independent JSON verifiers audit identities, completeness, arithmetic and internal consistency; hashes alone cannot reconstruct unrecorded arrays. Both development forms and the public lexical challenge use previously exposed material. The reserved S21 and S22 TEST panels are independent of these commands.
