#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned writer directory}")
prior=$(realpath "${2:?sealed scope and job writer}")
cd "$writer"
test ! -e CANDIDATE.sha256
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 source-tree.sha256) > predecessor.check
if [[ ! -d source ]]; then
    cp -a --reflink=auto "$prior/source" source
fi
sha256sum -c --quiet "$prior/source-tree.sha256" > copied-source.check
sed -n 's/^+++ b\//source\//p' writer.patch | LC_ALL=C sort -u > patch-paths.txt
(cd source && git apply --check "$writer/writer.patch") > forward-patch.check
while IFS= read -r file; do
    chmod u+w "$file" "$(dirname "$file")"
done < patch-paths.txt
(cd source && git apply "$writer/writer.patch")
chmod -R a-w source

export PATH="$HOME/.cargo/bin:$PATH"
{
    rustc -Vv
    cargo -V
    uname -sm
} > toolchain.txt
{
    (cd source && CARGO_TARGET_DIR="$writer/target" cargo build \
        --manifest-path docs/labs/question-causal-state/direct-retry/Cargo.toml \
        --offline --locked --release)
    sha256sum target/release/direct-retry-writer
} > exact-source-build.log 2>&1
(cd source && CARGO_TARGET_DIR="$writer/target" cargo test \
    --manifest-path crates/uor-r4-discrete/reader-runtime/Cargo.toml \
    --offline --locked --release --lib) > runtime-tests.log 2>&1
