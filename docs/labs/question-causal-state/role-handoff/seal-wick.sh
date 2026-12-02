#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned role-handoff writer}")
prior=$(realpath "${2:?sealed first-role writer}")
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
cmp role_handoff.rs source/crates/uor-r4-discrete/src/role_handoff.rs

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
    printf '%s\n' source/crates/uor-r4-discrete/src/role_handoff.rs
} | LC_ALL=C sort -u | cmp - changed-paths.txt
(cd source && git apply --check --reverse "$writer/writer.patch") > reverse-patch.check
sha256sum -c --quiet source-tree.sha256 > source-tree.check
(cd calibration && sha256sum -c --quiet calibration.sha256 inputs.sha256) > calibration.check
(cd initial-lookup && sha256sum -c --quiet SHA256SUMS) > initial-lookup.check
(cd initial-lookup/pre-key/calibration && sha256sum -c --quiet calibration.sha256)
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
sha256sum CANDIDATE.utc source-tree.sha256 source-tree-symlinks.txt source-delta.txt \
    changed-paths.txt reverse-patch.check source-tree.check predecessor.check predecessor.sha256 \
    inherited-tables.sha256 writer.patch role_handoff.rs toolchain.txt build.log runtime-tests.log \
    calibrate-wick.sh verify-calibration.jq seal-wick.sh calibration.log calibration.check \
    calibration/calibration.sha256 initial-lookup/SHA256SUMS initial-lookup.check \
    target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod a-w CANDIDATE.sha256
