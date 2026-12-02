#!/usr/bin/env bash
set -euo pipefail

run=$(realpath "${1:?sealed third-job run}")
out=$(realpath "${2:?new scratch output directory}")
recipe=$(realpath "$(dirname "$0")")
writer="$run/writer"
test "$(findmnt -n -o FSTYPE --target "$out")" = zfs
cd "$writer"
echo 'fde6b5ab5efd78b96aa1e7dc20bc16a05f3aaabc58efea075f58a8aa549bafc4  CANDIDATE.sha256' | sha256sum -c --quiet
sha256sum -c --quiet CANDIDATE.sha256 executable.sha256 source-tree.sha256
cd "$out"
test ! -e source
cp -a --reflink=auto "$writer/source" source
sha256sum -c --quiet "$writer/source-tree.sha256"
crate=source/docs/labs/question-causal-state/direct-retry
conjunction=source/crates/uor-r4-discrete/src/conjunction.rs
chmod u+w "$(dirname "$conjunction")" "$conjunction" "$crate" "$crate/Cargo.toml"
patch --batch --forward --fuzz=0 -d source -p1 -i "$recipe/observer.patch"
cp "$recipe/observe.rs" "$crate/late-ladder-observer.rs"
cat >> "$crate/Cargo.toml" <<'TOML'

[[bin]]
name = "late-ladder-observer"
path = "late-ladder-observer.rs"
TOML
mkdir -p cargo-home/git
cp -a --reflink=auto "$writer/cargo-home/registry" cargo-home/registry
cp -a --reflink=auto "$writer/cargo-home/git/db" cargo-home/git/db
export PATH="$HOME/.cargo/bin:$PATH" CARGO_HOME="$out/cargo-home" CARGO_TARGET_DIR="$out/target" CARGO_BUILD_JOBS=6
cargo build --locked --release --offline --manifest-path "$crate/Cargo.toml" --bin late-ladder-observer
