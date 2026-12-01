# Restore or rerun the TRAIN key certificate

[codex] The revision-pinned packet in [the receipt](evidence/restore.json) contains private row hashes, grades of key identity, the sealed input and program identities, and the independent table scanner. The role text and model table remain in the upstream 4381, 4382 and 4388 custody roots. Work in an empty private directory on Wick.

```bash
set -euo pipefail
umask 077
receipt=$(realpath docs/loop/tasks/written-state-count-model/codex-4389/evidence/restore.json)
stage=$(mktemp -d)
cd "$stage"
key=$(jq -er .path "$receipt")
hf download --repo-type dataset --force-download --local-dir download \
  --revision "$(jq -er .revision "$receipt")" "$(jq -er .repository "$receipt")" "$key"
printf '%s  %s\n' "$(jq -er .sha256 "$receipt")" "download/$key" | sha256sum --strict -c -
mkdir restored
tar --zstd -xf "download/$key" -C restored
cd restored
printf '%s  members.sha256\n' "$(jq -er .members_sha256 "$receipt")" | sha256sum --strict -c -
sha256sum --strict --status -c members.sha256
```

[codex] To reproduce the primary audit from fresh source, use the five authenticated paths in the restored `sources.sha256` in their listed order. With the repository as current directory, use a new output directory outside the checkout.

```bash
set -euo pipefail
umask 077
unit=docs/loop/tasks/written-state-count-model/codex-4389
export CARGO_TARGET_DIR=$(mktemp -d)
cargo test --offline --release --locked --manifest-path "$unit/audit/Cargo.toml"
cargo build --offline --release --locked --manifest-path "$unit/audit/Cargo.toml"
sha256sum --strict --status -c "$stage/restored/sources.sha256"
mapfile -t inputs < <(cut -c67- "$stage/restored/sources.sha256")
test "${#inputs[@]}" = 5
"$CARGO_TARGET_DIR/release/v4-pair-key-support" "${inputs[@]}" > "$CARGO_TARGET_DIR/pairs.json"
cmp "$CARGO_TARGET_DIR/pairs.json" "$stage/restored/pairs.json"
```

[codex] To reproduce the independent scan, run the following from the repository after the preceding block. The scanner compiles from the restored sealed source. The historical binary digest in its original ledger records the earlier build. This replay verifies the sealed raw inputs and compares the rebuilt scanner's output with the archived rows and with the primary result. All new files go to a private temporary directory.

```bash
bash "$unit/audit/reconcile.sh" "$stage/restored" "$CARGO_TARGET_DIR/pairs.json" \
  "${inputs[0]}" "${inputs[4]}"
```
