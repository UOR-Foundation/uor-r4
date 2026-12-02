#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned role-slot writer}")
prior=$(realpath "${2:?sealed pending-action writer}")
cd "$writer"
test ! -e CANDIDATE.sha256

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 source-tree.sha256) > predecessor.check
sha256sum "$prior/CANDIDATE.sha256" "$prior/source-tree.sha256" \
    "$prior/source-tree-symlinks.txt" > predecessor.sha256
for module in instruction_carry instruction_prototypes instruction_token_pieces \
    instruction_negator_action instruction_clause_locator instruction_source_finish \
    pending_action job_relation third_period fourth_home job_carry; do
    inherited="source/crates/uor-r4-discrete/src/$module.rs"
    cmp "$prior/$inherited" "$inherited"
    sha256sum "$prior/$inherited" "$inherited"
done > inherited-reader.sha256

module=source/crates/uor-r4-discrete/src/instruction_role_slot.rs
cmp instruction_role_slot.rs "$module"
LC_ALL=C find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
LC_ALL=C find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
LC_ALL=C sort "$prior/source-tree-symlinks.txt" | cmp - source-tree-symlinks.txt
status=0
diff -U0 "$prior/source-tree.sha256" source-tree.sha256 > source-delta.txt || status=$?
test "$status" -eq 1
sed -n '/^[-+][a-f0-9][a-f0-9]/{s/.*  //;p;}' source-delta.txt | LC_ALL=C sort -u > changed-paths.txt
{
    sed -n 's/^+++ b\//source\//p' writer.patch
    printf '%s\n' "$module"
} | LC_ALL=C sort -u | cmp - changed-paths.txt
(cd "$prior/source" && git apply --check "$writer/writer.patch") > forward-patch.check
(cd source && git apply --check --reverse "$writer/writer.patch") > reverse-patch.check
sha256sum -c --quiet source-tree.sha256 > source-tree.check
(cd calibration && sha256sum -c --quiet calibration.sha256 inputs.sha256) > calibration.check
rg -q 'slot_binds_complementary_ordinals_independent_of_mention_order \.\.\. ok' runtime-tests.log
rg -q 'slot_abstains_on_absence_collisions_and_unrelated_role_mentions \.\.\. ok' runtime-tests.log
rg -q 'test result: ok\. 114 passed; 0 failed;' runtime-tests.log
tail -n 1 exact-source-build.log | sha256sum -c --quiet
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc

sha256sum CANDIDATE.utc source-tree.sha256 source-tree-symlinks.txt source-delta.txt \
    changed-paths.txt forward-patch.check reverse-patch.check source-tree.check \
    predecessor.check predecessor.sha256 copy-predecessor.check copied-source.check \
    inherited-reader.sha256 writer.patch instruction_role_slot.rs toolchain.txt \
    exact-source-build.log runtime-tests.log calibrate-wick.sh verify-calibration.jq seal-wick.sh \
    calibration.log calibration.check calibration/calibration.sha256 \
    target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod a-w CANDIDATE.sha256
