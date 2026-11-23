#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath -m "${1:?new writer root}")
prior=$(realpath "${2:?sealed scope gate writer}")
patch=$(realpath "${3:?writer patch}")
mkdir "$writer"
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256) > "$writer/predecessor.check"
cp -a "$prior/source" "$writer/source"
(cd "$writer" && sha256sum -c --quiet "$prior/source-tree.sha256") > "$writer/copied-source.check"
while IFS= read -r path; do
    chmod u+w "$writer/source/$(dirname "$path")"
    if [[ -f "$writer/source/$path" ]]; then
        chmod u+w "$writer/source/$path"
    fi
done < <(sed -n 's/^+++ b\///p' "$patch")
(cd "$writer/source" && git apply --check "$patch" && git apply "$patch")
cd "$writer"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$writer/target"
cargo test --offline --locked --release \
    --manifest-path source/crates/uor-r4-discrete/reader-runtime/Cargo.toml > runtime-tests.log 2>&1
cargo build --offline --locked --release \
    --manifest-path source/docs/labs/question-causal-state/direct-retry/Cargo.toml > exact-source-build.log 2>&1
sha256sum target/release/direct-retry-writer >> exact-source-build.log
