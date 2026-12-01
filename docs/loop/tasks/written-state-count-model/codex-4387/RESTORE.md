# Restore the TRAIN comparison inputs

[codex] Wick ZFS holds the 1,920 four-byte row files and their private inventory. The reconstruction packet in the private store contains the source-coordinate tape, original-trainer oracle, coordinate hashes, aggregate receipts and the complete per-shard checksum inventory. Recovery requires the two pinned Gate0 TRAIN files. The recipe reads only TRAIN. See [the storage receipt](evidence/restore.json).

Run this on Wick with a fresh private staging directory. Set `store` to the path of the storage receipt in the checkout.

```bash
set -euo pipefail
umask 077
unit=docs/loop/tasks/written-state-count-model/codex-4387
store="$unit/evidence/restore.json"
dest=$(mktemp -d)
key=$(jq -er .path "$store")
"${HF_CLI:-$HOME/.local/bin/hf}" download --repo-type dataset --force-download --local-dir "$dest" --revision "$(jq -er .revision "$store")" "$(jq -er .repository "$store")" "$key"
printf '%s  %s\n' "$(jq -er .sha256 "$store")" "$dest/$key" | sha256sum --check --strict
mkdir "$dest/packet"
tar --zstd -xf "$dest/$key" -C "$dest/packet"
(cd "$dest/packet" && sha256sum --check --strict --status members.sha256)
corp=/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus
export CARGO_TARGET_DIR="$dest/target"
cargo run --offline --locked --release --manifest-path "$unit/tape/Cargo.toml" -- verify "$dest/packet/tape.json" "$dest/packet/oracle.json" "$dest/packet/coordinates.json"
cargo run --offline --locked --release --manifest-path "$unit/shards/Cargo.toml" --bin v4-count-shards -- "$corp" "$dest/packet/tape.json" "$(jq -er .full_input_tape_sha256 "$dest/packet/verification.json")" "$dest/inputs"
cmp "$dest/inputs/shards.tsv" "$dest/packet/shards.tsv"
(cd "$dest/inputs" && sha256sum --check --strict --status "$dest/packet/shards.sha256")
```
