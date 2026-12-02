#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?calibrated writer directory}")
prior=$(realpath "${2:?sealed scope and job writer}")
cd "$writer"
test ! -e CANDIDATE.sha256
sha256sum "$prior/CANDIDATE.sha256" "$prior/source-tree.sha256" \
    "$prior/source-tree-symlinks.txt" "$prior/target/release/direct-retry-writer" > predecessor.sha256
LC_ALL=C find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
LC_ALL=C find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
cmp "$prior/source-tree-symlinks.txt" source-tree-symlinks.txt
status=0
diff -U0 "$prior/source-tree.sha256" source-tree.sha256 > source-delta.txt || status=$?
test "$status" -eq 1
sed -n '/^[-+][a-f0-9][a-f0-9]/{s/.*  //;p;}' source-delta.txt | LC_ALL=C sort -u > changed-paths.txt
cmp patch-paths.txt changed-paths.txt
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

sha256sum -c --quiet source-tree.sha256 predecessor.sha256 > source-tree.check
(cd calibration && sha256sum -c --quiet calibration.sha256 inputs.sha256) > calibration.check
rg -q 'addressed_pending_clause_changes_only_which_current_user_sentence_is_bound \.\.\. ok' runtime-tests.log
rg -q 'test result: ok\. 121 passed; 0 failed;' runtime-tests.log
tail -n 1 exact-source-build.log | sha256sum -c --quiet
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
sha256sum CANDIDATE.utc build-wick.sh calibrate-wick.sh seal-wick.sh writer.patch \
    toolchain.txt exact-source-build.log runtime-tests.log calibration.log calibration/inputs.sha256 \
    calibration/calibration.sha256 source-tree.sha256 source-tree-symlinks.txt changed-paths.txt \
    patch-paths.txt source-delta.txt predecessor.sha256 copied-source.check predecessor.check \
    forward-patch.check reverse-patch.check exact-delta.check source-tree.check calibration.check \
    target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod -R a-w source source-delta-proof calibration
chmod a-w "$writer"/*.sh "$writer"/*.sha256 "$writer"/*.check \
    "$writer"/*.log "$writer"/*.txt CANDIDATE.utc writer.patch target/release/direct-retry-writer
sha256sum CANDIDATE.sha256 source-tree.sha256 calibration/calibration.sha256 target/release/direct-retry-writer
