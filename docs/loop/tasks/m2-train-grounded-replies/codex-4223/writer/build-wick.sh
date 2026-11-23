#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath -m "${1:?new writer root}")
prior=$(realpath "${2:?sealed home-locator writer}")
recipe=$(realpath "$(dirname "$0")")
mkdir -p "$writer"
test ! -e "$writer/source"
test ! -e "$writer/target"
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256) > "$writer/predecessor.check"
cp -a --reflink=auto "$prior/source" "$writer/source"
(cd "$writer" && sha256sum -c --quiet "$prior/source-tree.sha256") > "$writer/copied-source.check"
while IFS= read -r source_path; do
    chmod u+w "$writer/source/$(dirname "$source_path")"
    if [[ -e "$writer/source/$source_path" ]]; then chmod u+w "$writer/source/$source_path"; fi
done < "$recipe/changed-paths.txt"
(cd "$writer/source" && patch --quiet --batch --forward --fuzz=0 -p1 -i "$recipe/writer.patch")
cd "$writer"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$writer/target"
export CARGO_BUILD_JOBS=8
cargo build --offline --locked --release \
    --manifest-path source/docs/labs/question-causal-state/direct-retry/Cargo.toml > exact-source-build.log 2>&1
sha256sum target/release/direct-retry-writer >> exact-source-build.log
cargo test --offline --locked --release \
    --manifest-path source/crates/uor-r4-discrete/reader-runtime/Cargo.toml > runtime-tests.log 2>&1
cargo build --offline --locked --release -p uor-r4-harness \
    --manifest-path source/Cargo.toml > harness-build.log 2>&1
