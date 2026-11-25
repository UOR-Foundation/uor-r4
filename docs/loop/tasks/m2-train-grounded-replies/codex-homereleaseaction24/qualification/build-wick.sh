#!/usr/bin/env bash
set -euo pipefail
q=$(realpath "${1:?new qualification root}")
cd "$q/build/source"
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cmp <(cut -d' ' -f1 "$q/workspace.git-blobs") <(cut -d' ' -f2- "$q/workspace.git-blobs" | git hash-object --stdin-paths)
sha256sum --strict --quiet -c "$q/source.sha256"
for mode in stock development; do
    export CARGO_TARGET_DIR="$q/build/target-$mode"
    features=reader-serving,p1-count-serving; runtime=()
    if [[ "$mode" == development ]]; then
        features+=,home-release-dev; runtime=(--features home-release-dev)
    fi
    cargo build --locked --offline --release -p uor-r4-integer --features "$features" --bin uor-chat > "$q/logs/$mode-build.log" 2>&1
    cp "$CARGO_TARGET_DIR/release/uor-chat" "$q/binaries/$mode"
    cargo test --locked --offline --release -p uor-r4-reader-runtime "${runtime[@]}" > "$q/logs/$mode-runtime.log" 2>&1
    cargo test --locked --offline --release -p uor-r4-integer --features "$features" --lib question_reader > "$q/logs/$mode-carrier.log" 2>&1
    cargo test --locked --offline --release -p uor-r4-integer --features "$features" --bin uor-chat > "$q/logs/$mode-cli.log" 2>&1
done
CARGO_TARGET_DIR="$q/build/target-stock" cargo check --locked --offline -p uor-r4-integer --no-default-features --features serving-wasm --bin uor-chat > "$q/logs/no-reader.log" 2>&1
(cd "$q" && sha256sum binaries/{stock,development} logs/*.log workspace.git-blobs source.sha256 > build.sha256)
