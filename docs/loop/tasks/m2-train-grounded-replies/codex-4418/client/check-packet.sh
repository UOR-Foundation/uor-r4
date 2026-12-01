#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
runs=${WICK_RUNS_ROOT:-/mnt/plexpool/uor-r4-corpus/runs}
client=${P4_WRITER_SOURCE:-$runs/private-4418-source-writer-client.Bn3bYQhg/source}
lock=${P4_PACKET_LOCK:-$here/../../codex-4417/targets/Cargo.lock}
stage=$(mktemp -d "$runs/private-4418-writer-packet-check.XXXXXXXX")
printf '%s\n' "$stage"
mkdir "$stage/src"
(
    cd "$client"
    sha256sum -c --quiet --strict "$here/source-closure.sha256"
    awk '$2 ~ /^crates\/uor-r4-tokenizer\/(Cargo\.toml|src\/(lib|dialogue|training)\.rs)$/ {print $2}' \
        "$here/source-closure.sha256" | tar -cf - -T - | tar -xf - -C "$stage"
)
cp "$here/writer_packet.rs" "$stage/src/writer_packet.rs"
cp "$here/packet-check.rs" "$stage/src/main.rs"
cat > "$stage/Cargo.toml" <<'TOML'
[package]
name = "p4-full-reply-admission"
version = "0.1.0"
edition = "2021"

[dependencies]
hex = "0.4"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
sha2 = "0.10"
uor-r4-tokenizer = { path = "crates/uor-r4-tokenizer" }

[workspace]
members = ["crates/uor-r4-tokenizer"]
TOML
cp "$lock" "$stage/Cargo.lock"
cd "$stage"
cargo test --locked --offline > host-tests.log 2>&1
RUSTFLAGS="--remap-path-prefix=$PWD=/uor-r4-4418-packet-check" cargo build --locked --offline --release > build.log 2>&1
target/release/p4-full-reply-admission \
    "$runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json" \
    "$runs/codex-4417-writer-target-admission.Cznrkyir/packet" > packet-check.json
sha256sum Cargo.toml Cargo.lock src/main.rs src/writer_packet.rs host-tests.log build.log \
    target/release/p4-full-reply-admission packet-check.json > members.sha256
sha256sum -c --strict --quiet members.sha256
