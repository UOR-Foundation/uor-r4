#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned writer}")
prior=$(realpath "${2:?sealed source-finish writer}")
cd "$writer"
test ! -e CANDIDATE.sha256
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 source-tree.sha256) > predecessor.check
sha256sum "$prior/CANDIDATE.sha256" "$prior/source-tree.sha256" \
    "$prior/source-tree-symlinks.txt" > predecessor.sha256

for module in instruction_prototypes instruction_token_pieces instruction_clause_locator \
    instruction_negator_action instruction_source_finish; do
    inherited="source/crates/uor-r4-discrete/src/$module.rs"
    cmp "$prior/$inherited" "$inherited"
    sha256sum "$prior/$inherited" "$inherited"
done > inherited-tables.sha256
cmp first_role.rs source/crates/uor-r4-discrete/src/instruction_first_role.rs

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
    printf '%s\n' source/crates/uor-r4-discrete/src/instruction_first_role.rs
} | LC_ALL=C sort -u | cmp - changed-paths.txt
(cd source && git apply --check --reverse "$writer/writer.patch") > reverse-patch.check
sha256sum -c --quiet source-tree.sha256 > source-tree.check
(cd calibration && sha256sum -c --quiet calibration.sha256 inputs.sha256) > calibration.check
(cd rejected-calibration && sha256sum -c --quiet SHA256SUMS)
(cd pre-stored && sha256sum -c --quiet SHA256SUMS)
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
sha256sum CANDIDATE.utc source-tree.sha256 source-tree-symlinks.txt source-delta.txt \
    changed-paths.txt reverse-patch.check source-tree.check predecessor.check predecessor.sha256 \
    inherited-tables.sha256 writer.patch first_role.rs toolchain.txt build.log runtime-tests.log \
    calibrate-wick.sh verify-calibration.jq seal-wick.sh calibration.log calibration.check \
    calibration/calibration.sha256 rejected-build/writer.patch rejected-build/first_role.rs \
    rejected-build/build.log rejected-calibration/SHA256SUMS pre-stored/SHA256SUMS \
    rejected-order-relation/build.log rejected-order-relation/first_role.rs \
    target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod a-w CANDIDATE.sha256
