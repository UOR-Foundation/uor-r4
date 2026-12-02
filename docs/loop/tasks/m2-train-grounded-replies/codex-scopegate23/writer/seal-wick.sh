#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer}")
prior=$(realpath "${2:?sealed native locator writer}")
cd "$writer"
test ! -e CANDIDATE.sha256
sha256sum "$prior/CANDIDATE.sha256" "$prior/source-tree.sha256" \
    "$prior/source-tree-symlinks.txt" "$prior/target/release/direct-retry-writer" > predecessor.sha256
LC_ALL=C find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
LC_ALL=C find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
cmp "$prior/source-tree-symlinks.txt" source-tree-symlinks.txt
diff_status=0
diff -U0 "$prior/source-tree.sha256" source-tree.sha256 > source-delta.txt || diff_status=$?
test "$diff_status" -eq 1
sed -n '/^[-+][a-f0-9][a-f0-9]/{s/.*  //;p;}' source-delta.txt | LC_ALL=C sort -u > changed-paths.txt
{
    printf '%s\n' \
        source/crates/uor-r4-discrete/src/instruction_pending_reader.rs \
        source/crates/uor-r4-discrete/src/instruction_pending_scope.rs \
        source/crates/uor-r4-discrete/src/instruction_scope_gate.rs \
        source/crates/uor-r4-discrete/src/role_handoff.rs \
        source/docs/labs/question-causal-state/direct-retry/main.rs
} > expected-paths.txt
cmp expected-paths.txt changed-paths.txt
while IFS= read -r path; do
    relative=${path#source/}
    diff_status=0
    if [[ -f "$prior/$path" ]]; then
        diff -u --label "a/$relative" "$prior/$path" --label "b/$relative" "$path" || diff_status=$?
    else
        diff -u --label /dev/null /dev/null --label "b/$relative" "$path" || diff_status=$?
    fi
    test "$diff_status" -eq 1
done < changed-paths.txt > writer.patch
sed -n 's/^+++ b\//source\//p' writer.patch | LC_ALL=C sort -u > patch-paths.txt
cmp changed-paths.txt patch-paths.txt
(cd source && git apply --check --reverse "$writer/writer.patch") > reverse-patch.check

mkdir source-delta-proof
while IFS= read -r path; do
    relative=${path#source/}
    mkdir -p "source-delta-proof/$(dirname "$relative")"
    if [[ -f "$prior/$path" ]]; then
        cp "$prior/$path" "source-delta-proof/$relative"
    fi
done < changed-paths.txt
(cd source-delta-proof && git apply --check "$writer/writer.patch") > forward-patch.check
(cd source-delta-proof && git apply "$writer/writer.patch")
while IFS= read -r path; do
    cmp "$path" "source-delta-proof/${path#source/}"
done < changed-paths.txt > exact-delta.check

sha256sum -c --quiet source-tree.sha256 predecessor.sha256 > source-tree.check
(cd calibration && sha256sum -c --quiet calibration.sha256 inputs.sha256) > calibration.check
(cd identity && sha256sum -c --quiet identity.sha256 inputs.sha256) > identity.check
rg -q 'scope_gate_preserves_bound_polarity_and_applies_only_to_the_source_qualifier \.\.\. ok' runtime-tests.log
rg -q 'scope_gate_controls_cannot_recover_orphan_or_conflicting_actions \.\.\. ok' runtime-tests.log
rg -q 'test result: ok\. 126 passed; 0 failed;' runtime-tests.log
tail -n 1 exact-source-build.log | sha256sum -c --quiet
export PATH="$HOME/.cargo/bin:$PATH"
{
    rustc -Vv
    cargo -V
    uname -sm
} > toolchain.txt
sha256sum build-attempt-01.log runtime-attempt-01.log calibration-attempt-01/*.json calibration-missing-sidecar.log calibration-missing-sidecar/inputs.sha256 > retained-attempts.sha256

date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
sha256sum CANDIDATE.utc CONTRACT.md calibrate-wick.sh verify-calibration.jq seal-wick.sh writer.patch \
    toolchain.txt exact-source-build.log runtime-tests.log calibration.log calibration/inputs.sha256 \
    calibration/calibration.sha256 identity/identity.sha256 identity.log identity.check verify-row-identity.sh source-tree.sha256 source-tree-symlinks.txt changed-paths.txt \
    expected-paths.txt patch-paths.txt source-delta.txt predecessor.sha256 copied-source.check predecessor.check \
    forward-patch.check reverse-patch.check exact-delta.check source-tree.check calibration.check \
    retained-attempts.sha256 target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256 retained-attempts.sha256
(cd calibration && sha256sum -c --quiet calibration.sha256 inputs.sha256)
chmod -R a-w source source-delta-proof calibration calibration-attempt-01 calibration-missing-sidecar identity
chmod a-w "$writer"/*.sh "$writer"/*.sha256 "$writer"/*.check "$writer"/*.log "$writer"/*.txt \
    CANDIDATE.utc CONTRACT.md verify-calibration.jq writer.patch target/release/direct-retry-writer
sha256sum CANDIDATE.sha256 source-tree.sha256 calibration/calibration.sha256 target/release/direct-retry-writer
