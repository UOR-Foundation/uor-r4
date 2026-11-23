#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned pending intervention writer}")
prior=$(realpath "${2:?sealed role-slot writer}")
cd "$writer"
test ! -e CANDIDATE.sha256

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 source-tree.sha256) > predecessor.check
sha256sum "$prior/CANDIDATE.sha256" "$prior/source-tree.sha256" \
    "$prior/source-tree-symlinks.txt" > predecessor.sha256

LC_ALL=C find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
LC_ALL=C find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
cmp "$prior/source-tree-symlinks.txt" source-tree-symlinks.txt
status=0
diff -U0 "$prior/source-tree.sha256" source-tree.sha256 > source-delta.txt || status=$?
test "$status" -eq 1
sed -n '/^[-+][a-f0-9][a-f0-9]/{s/.*  //;p;}' source-delta.txt | LC_ALL=C sort -u > changed-paths.txt
sed -n 's/^+++ b\//source\//p' writer.patch | LC_ALL=C sort -u | cmp - changed-paths.txt
(cd "$prior/source" && git apply --check "$writer/writer.patch") > forward-patch.check
(cd source && git apply --check --reverse "$writer/writer.patch") > reverse-patch.check

mkdir source-delta-proof
while IFS= read -r path; do
    relative=${path#source/}
    mkdir -p "source-delta-proof/$(dirname "$relative")"
    cp "$prior/$path" "source-delta-proof/$relative"
done < changed-paths.txt
(cd source-delta-proof && git apply "$writer/writer.patch")
while IFS= read -r path; do
    cmp "$path" "source-delta-proof/${path#source/}"
done < changed-paths.txt > exact-delta.check

sha256sum -c --quiet source-tree.sha256 > source-tree.check
(cd calibration && sha256sum -c --quiet calibration.sha256 inputs.sha256) > calibration.check
rg -q 'a_constant_pending_control_is_consumed_only_at_the_verified_pair \.\.\. ok' runtime-tests.log
rg -q 'test result: ok\. 115 passed; 0 failed;' runtime-tests.log
tail -n 1 exact-source-build.log | sha256sum -c --quiet
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc

sha256sum CANDIDATE.utc source-tree.sha256 source-tree-symlinks.txt source-delta.txt \
    changed-paths.txt forward-patch.check reverse-patch.check exact-delta.check source-tree.check \
    predecessor.check predecessor.sha256 copy-predecessor.check copied-source.check writer.patch \
    toolchain.txt exact-source-build.log runtime-tests.log build-wick.sh calibrate-wick.sh \
    verify-calibration.jq seal-wick.sh calibration.log calibration.check \
    calibration/calibration.sha256 target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
mapfile -t sealed_files < <(cut -c 67- CANDIDATE.sha256)
chmod a-w CANDIDATE.sha256 "${sealed_files[@]}"
chmod -R a-w calibration source source-delta-proof
