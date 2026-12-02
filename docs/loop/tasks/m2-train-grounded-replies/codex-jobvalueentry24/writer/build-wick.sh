#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?empty writer root}")
prior=$(realpath "${2:?sealed #4244 writer root}")
recipe=$(realpath "$(dirname "$0")")
runs=$(dirname "$(dirname "$prior")")
harness="$runs/20261123-codex-homepara/writer/target/release/uor-harness"
cd "$writer"
test "$(findmnt -n -o FSTYPE --target "$writer")" = zfs
test ! -e source
test ! -e target
test ! -e cargo-home
(
    cd "$prior"
    echo '64fad5c07f2d1fe33e44f3ccc6aa2b3bde7c3b9fef1f828ea115e33cd7b0da71  CANDIDATE.sha256' |
        sha256sum -c --quiet
    sha256sum -c --quiet CANDIDATE.sha256 executable.sha256 source-tree.sha256
    sha256sum target/release/statement-release
) > predecessor.check
cp -a --reflink=auto "$prior/source" source
sha256sum -c --quiet "$prior/source-tree.sha256"
cp -a --reflink=auto "$prior/target/release/statement-release" predecessor-statement-release
echo '39afd9596eb0cc93a78cfc68cff4e8ca285acbe102ab26f06e85da2e18c32ebd  predecessor-statement-release' |
    sha256sum -c --quiet
awk '/^\+\+\+ b\// {print substr($2,3)}' "$recipe/writer.patch" > changed-paths.txt
while IFS= read -r file; do
    chmod u+w "source/$(dirname "$file")"
    if [[ -f "source/$file" ]]; then chmod u+w "source/$file"; fi
done < changed-paths.txt
(cd source && patch --batch --forward --fuzz=0 -p1 -i "$recipe/writer.patch") > patch.log
mkdir -p cargo-home/git
cp -a --reflink=auto "$prior/cargo-home/registry" cargo-home/registry
cp -a --reflink=auto "$prior/cargo-home/git/db" cargo-home/git/db
export PATH="$HOME/.cargo/bin:$PATH" CARGO_HOME="$writer/cargo-home" CARGO_TARGET_DIR="$writer/target"
export CARGO_BUILD_JOBS=6
rustc --version --verbose > toolchain.txt
cargo --version >> toolchain.txt
findmnt -n -o SOURCE,FSTYPE --target "$writer" >> toolchain.txt
(cd source && UOR_LAB=codex "$harness" check --only harness.native_space_contract) > native-space.log
rg -q '1 rule(s)?, 0 failed' native-space.log
cargo build --release --offline --locked --manifest-path source/docs/labs/question-causal-state/direct-retry/Cargo.toml \
    --bin statement-release > build.log 2>&1
cargo test --release --offline --locked --manifest-path source/crates/uor-r4-discrete/reader-runtime/Cargo.toml \
    > runtime-tests.log 2>&1
