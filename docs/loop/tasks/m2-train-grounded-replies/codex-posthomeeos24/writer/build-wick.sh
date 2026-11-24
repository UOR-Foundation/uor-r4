#!/usr/bin/env bash
set -euo pipefail

w=$(realpath "${1:?new writer root containing recipe}")
prior=$(realpath "${2:?sealed #4239 release writer}")
runs=$(dirname "$(dirname "$prior")")
factbind="$runs/20261124-codex-factbind/writer"
recipe=$(realpath "$(dirname "$0")")
harness="$runs/20261123-codex-homepara/writer/target/release/uor-harness"
cd "$w"
test "$(findmnt -n -o FSTYPE --target "$w")" = zfs
test ! -e source
test ! -e target
test ! -e cargo-home
(
    cd "$prior"
    echo 'fd11b537c1758cd2b1e60c3ebc3cded40d31a5dd06743b2da0ab0f34bf1c03c2  CANDIDATE.sha256' |
        sha256sum -c --quiet
    sha256sum -c --quiet CANDIDATE.sha256 changed-source.sha256 executables.sha256 predecessor.sha256
)
(cd "$factbind" && sha256sum -c --quiet CANDIDATE.sha256)
awk 'NR==FNR { changed[$2]=1; next } !($2 in changed)' \
    "$prior/changed-source.sha256" "$factbind/source-tree.sha256" > inherited-source.sha256
(cd "$prior" && sha256sum -c --quiet "$w/inherited-source.sha256")
cp -a --reflink=auto "$prior/source" source
sha256sum -c --quiet inherited-source.sha256 "$prior/changed-source.sha256"
awk '/^\+\+\+ b\// {print substr($2,3)}' "$recipe/writer.patch" > changed-paths.txt
while IFS= read -r f; do
    chmod u+w "source/$(dirname "$f")" "source/$f"
done < changed-paths.txt
(cd source && patch --batch --forward --fuzz=0 -p1 -i "$recipe/writer.patch") > patch.log
cp "$recipe/post_home_release.rs" source/crates/uor-r4-discrete/src/
mkdir cargo-home
cp -a --reflink=auto "$HOME/.cargo/registry" cargo-home/registry
mkdir cargo-home/git
cp -a --reflink=auto "$HOME/.cargo/git/db" cargo-home/git/db
export PATH="$HOME/.cargo/bin:$PATH" CARGO_HOME="$w/cargo-home" CARGO_TARGET_DIR="$w/target"
export CARGO_BUILD_JOBS=6
rustc --version --verbose > toolchain.txt
cargo --version >> toolchain.txt
findmnt -n -o SOURCE,FSTYPE --target "$w" >> toolchain.txt
cargo build --release --offline --locked --manifest-path source/docs/labs/question-causal-state/direct-retry/Cargo.toml \
    --bin statement-release > build-seal.log 2>&1
cargo test --release --offline --locked --manifest-path source/crates/uor-r4-discrete/reader-runtime/Cargo.toml \
    > runtime-tests.log 2>&1
(cd source && UOR_LAB=codex "$harness" check --only harness.native_space_contract) > native-space.log
rg -q '1 rule(s)?, 0 failed' native-space.log
