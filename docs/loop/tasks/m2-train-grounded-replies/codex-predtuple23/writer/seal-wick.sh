#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer}")
prior=$(realpath "${2:?sealed scope gate writer}")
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
printf '%s\n' \
    source/crates/uor-r4-discrete/src/instruction_opening_tuple.rs \
    source/crates/uor-r4-discrete/src/instruction_pending_reader.rs \
    source/crates/uor-r4-discrete/src/instruction_scope_gate.rs \
    source/crates/uor-r4-discrete/src/pending_action.rs \
    source/crates/uor-r4-discrete/src/role_handoff.rs \
    source/docs/labs/question-causal-state/direct-retry/main.rs > expected-paths.txt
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
(cd source-delta-proof && git apply --check "$writer/writer.patch" && git apply "$writer/writer.patch") > forward-patch.check
while IFS= read -r path; do
    cmp "$path" "source-delta-proof/${path#source/}"
done < changed-paths.txt > exact-delta.check

sha256sum -c --quiet source-tree.sha256 predecessor.sha256 > source-tree.check
(cd calibration && sha256sum -c --quiet calibration.sha256 inputs.sha256) > calibration.check
(cd finite && sha256sum -c --quiet finite.sha256 inputs.sha256) > finite.check
rg -q 'opening_tuple_separates_equality_threshold_and_signed_actions \.\.\. ok' runtime-tests.log
rg -q 'opening_tuple_preserves_partial_evidence_and_requires_an_independently_bound_action \.\.\. ok' runtime-tests.log
rg -q 'test result: ok\. 128 passed; 0 failed;' runtime-tests.log
tail -n 1 exact-source-build.log | sha256sum -c --quiet
export PATH="$HOME/.cargo/bin:$PATH"
{
    rustc -Vv
    cargo -V
    uname -sm
} > toolchain.txt

shopt -s nullglob
retained=(*-attempt-*.log)
attempts=(*-attempt-*/)
if (("${#attempts[@]}")); then
    while IFS= read -r -d '' path; do
        retained+=("$path")
    done < <(find "${attempts[@]}" -type f -print0 | LC_ALL=C sort -z)
fi
if (("${#retained[@]}")); then
    sha256sum "${retained[@]}" > retained-attempts.sha256
else
    : > retained-attempts.sha256
fi
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
sha256sum CANDIDATE.utc CONTRACT.md build-wick.sh calibrate-wick.sh verify-calibration.jq \
    finite-wick.sh verify-finite.jq seal-wick.sh writer.patch toolchain.txt exact-source-build.log runtime-tests.log \
    calibration.log calibration/inputs.sha256 calibration/calibration.sha256 calibration.check \
    finite.log finite/inputs.sha256 finite/finite.sha256 finite.check source-tree.sha256 source-tree-symlinks.txt \
    changed-paths.txt expected-paths.txt patch-paths.txt source-delta.txt predecessor.sha256 copied-source.check \
    predecessor.check forward-patch.check reverse-patch.check exact-delta.check source-tree.check \
    retained-attempts.sha256 target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
if [[ -s retained-attempts.sha256 ]]; then
    sha256sum -c --quiet retained-attempts.sha256
fi
chmod -R a-w source source-delta-proof calibration finite "${attempts[@]}"
chmod a-w ./*.sh ./*.jq ./*.sha256 ./*.check ./*.log ./*.txt \
    CANDIDATE.utc CONTRACT.md writer.patch target/release/direct-retry-writer target/release "$writer"
sha256sum CANDIDATE.sha256 source-tree.sha256 calibration/calibration.sha256 finite/finite.sha256 target/release/direct-retry-writer
