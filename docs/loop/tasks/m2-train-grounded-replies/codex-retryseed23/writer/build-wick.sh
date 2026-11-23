#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath -m "${1:?new writer root}")
prior=$(realpath "${2:?sealed home-relation writer root}")
recipe=$(realpath "$(dirname "$0")")
mkdir -p "$writer"
test ! -e "$writer/source"
test ! -e "$writer/target"
cd "$prior"
echo 'f63fb715abb82a77addea9737f6f8c49beb3520903f0fa778a2ac4a2dcc5b9a2  CANDIDATE.sha256' | sha256sum --check --quiet
sha256sum --check --quiet CANDIDATE.sha256
cp -a --reflink=auto source "$writer/source"
cd "$writer"
sha256sum --check --quiet "$prior/source-tree.sha256"
awk '/^\+\+\+ b\// {print substr($2,3)}' "$recipe/writer.patch" > changed-paths.txt
while IFS= read -r path; do
    chmod u+w "source/$(dirname "$path")" "source/$path"
done < changed-paths.txt
(cd source && patch --batch --forward --fuzz=0 -p1 -i "$recipe/writer.patch") > patch.log
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="$writer/target"
export CARGO_BUILD_JOBS=8
cargo build --offline --locked --release --manifest-path source/docs/labs/question-causal-state/direct-retry/Cargo.toml > build.log 2>&1
cargo test --offline --locked --release --manifest-path source/crates/uor-r4-discrete/reader-runtime/Cargo.toml > runtime-tests.log 2>&1
(cd source && "$prior/../../20261123-codex-homepara/writer/target/release/uor-harness" check --only harness.native_space_contract) > native-space.log
rg -q '1 rule(s)?, 0 failed' native-space.log
(cd source && xargs -d '\n' sha256sum < ../changed-paths.txt) > changed-source.sha256
sha256sum target/release/direct-retry-writer "$prior/target/release/direct-retry-writer" "$recipe/writer.patch" > executables.sha256
