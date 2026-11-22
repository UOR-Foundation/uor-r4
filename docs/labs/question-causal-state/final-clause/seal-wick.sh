#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?owned writer}")
prior=$(realpath "${2:?frozen writer}")
cd "$writer"
test ! -e CANDIDATE.sha256
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 source-tree.sha256) > predecessor.check
sha256sum -c codec.sha256 > codec.check
codec=$(awk 'NR==1 {print $2}' codec.sha256)
./token-pieces "$codec" | cmp - source/crates/uor-r4-discrete/src/instruction_token_pieces.rs
cmp locator.rs source/crates/uor-r4-discrete/src/instruction_clause_locator.rs
cmp "$prior/source/crates/uor-r4-discrete/src/instruction_prototypes.rs" \
    source/crates/uor-r4-discrete/src/instruction_prototypes.rs
sha256sum "$prior/source/crates/uor-r4-discrete/src/instruction_prototypes.rs" \
    source/crates/uor-r4-discrete/src/instruction_prototypes.rs > bank.sha256
LC_ALL=C find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
LC_ALL=C find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
LC_ALL=C sort "$prior/source-tree-symlinks.txt" | cmp - source-tree-symlinks.txt
set +e
diff -U0 "$prior/source-tree.sha256" source-tree.sha256 > source-delta.txt
status=$?
set -e
test "$status" = 1
sed -n '/^[-+][a-f0-9][a-f0-9]/{s/.*  //;p;}' source-delta.txt | LC_ALL=C sort -u > changed-paths.txt
{
    sed -n 's/^+++ b\//source\//p' writer.patch
    printf 'source/crates/uor-r4-discrete/src/%s.rs\n' instruction_clause_locator instruction_token_pieces
} | LC_ALL=C sort -u | cmp - changed-paths.txt
(cd source && git apply --check --reverse "$writer/writer.patch") > reverse-patch.check
sha256sum -c --quiet source-tree.sha256 > source-tree.check
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
sha256sum CANDIDATE.utc source-tree.sha256 source-tree-symlinks.txt source-delta.txt \
    changed-paths.txt reverse-patch.check source-tree.check predecessor.check bank.sha256 \
    writer.patch locator.rs token-pieces.rs token-pieces codec.sha256 codec.check toolchain.txt \
    build-final.log runtime-tests.log calibrate-wick.sh seal-wick.sh \
    target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod a-w CANDIDATE.sha256
