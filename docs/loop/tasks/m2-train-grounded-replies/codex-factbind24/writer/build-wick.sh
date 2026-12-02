#!/usr/bin/env bash
set -euo pipefail
w=$(realpath "${1:?writer root}")
p=$(realpath "${2:?predecessor writer}")
cd "$w"
(cd "$p" && echo 'ea28688e111827b5c572e88c791c817cc40030dfe5416a924d0beb2a3368d165  CANDIDATE.sha256' | sha256sum -c --quiet && sha256sum -c --quiet CANDIDATE.sha256)
if [[ ! -d source ]]; then cp -a --reflink=auto "$p/source" source; fi
sha256sum --check --quiet "$p/source-tree.sha256"
awk '/^\+\+\+ b\// {print substr($2,3)}' recipe/writer.patch > changed-paths.txt
while IFS= read -r f; do chmod u+w "source/$(dirname "$f")" "source/$f"; done < changed-paths.txt
(cd source && patch --batch --forward --fuzz=0 -p1 -i "$w/recipe/writer.patch") > patch.log
cp recipe/fact_source.rs source/crates/uor-r4-discrete/src/
mkdir source/crates/uor-r4-integer/src/bin/factbind
cp recipe/{batch,serving}.rs source/crates/uor-r4-integer/src/bin/factbind/
export PATH="$HOME/.cargo/bin:$PATH" CARGO_TARGET_DIR="$w/target" CARGO_BUILD_JOBS=6
cargo build --release --offline --locked --manifest-path source/docs/labs/question-causal-state/direct-retry/Cargo.toml > build-batch.log 2>&1
cargo build --release --offline --locked --manifest-path source/Cargo.toml -p uor-r4-integer --features reader-serving --bin uor-chat > build-client.log 2>&1
cargo test --release --offline --locked --manifest-path source/crates/uor-r4-discrete/reader-runtime/Cargo.toml > runtime-tests.log 2>&1
(cd source && "$p/../../20261123-codex-homepara/writer/target/release/uor-harness" check --only harness.native_space_contract) > native-space.log
