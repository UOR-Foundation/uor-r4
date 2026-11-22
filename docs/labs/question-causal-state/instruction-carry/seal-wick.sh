#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?owned writer}")
prior=$(realpath "${2:?sealed #4170 run}")
cd "$writer"
test ! -e CANDIDATE.sha256
(cd "$prior/writer" && sha256sum -c --quiet source-and-binary.sha256) > predecessor.check
(cd "$prior/capture" && sha256sum -c --quiet <(awk '$2=="user-intent-diff.json" || $2=="home-writer-input.json"' CAPTURE.sha256)) > bank-inputs.check
sha256sum "$prior/capture/"{user-intent-diff,home-writer-input}.json > bank-inputs.sha256
jq -c --slurpfile dispatch "$prior/capture/home-writer-input.json" \
    -f build-bank.jq "$prior/capture/user-intent-diff.json" > regenerated-prototypes.json
cmp prototypes.json regenerated-prototypes.json
./verify-bank "$prior/capture/user-intent-diff.json" "$prior/capture/home-writer-input.json" prototypes.json > bank-readback.jsonl
cmp verify-bank.jsonl bank-readback.jsonl
jq -r '["const STOP: &[[u32; 2]] = &[", (.stop[] | "    " + tostring + ","), "];", "const HOME: &[[u32; 2]] = &[", (.home[] | "    " + tostring + ","), "];"][]' prototypes.json > regenerated-prototypes.rs
cmp regenerated-prototypes.rs source/crates/uor-r4-discrete/src/instruction_prototypes.rs

LC_ALL=C find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
LC_ALL=C find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
LC_ALL=C sort "$prior/writer/source-tree-symlinks.txt" > predecessor-symlinks.sorted
cmp source-tree-symlinks.txt predecessor-symlinks.sorted
set +e
diff -U0 "$prior/writer/source-tree.sha256" source-tree.sha256 > source-delta.txt
delta_status=$?
set -e
test "$delta_status" = 1
sed -n '/^[-+][a-f0-9][a-f0-9]/{s/.*  //;p;}' source-delta.txt | LC_ALL=C sort -u > changed-paths.txt
sed -n 's/^+++ b\//source\//p' writer.patch | LC_ALL=C sort -u > patch-paths.txt
cmp changed-paths.txt patch-paths.txt
(cd source && git apply --check --reverse "$writer/writer.patch") > reverse-patch.check
sha256sum -c --quiet source-tree.sha256 > source-tree.check
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
sha256sum CANDIDATE.utc source-tree.sha256 source-tree-symlinks.txt source-delta.txt \
    changed-paths.txt reverse-patch.check source-tree.check predecessor.check \
    writer.patch prototypes.json build-bank.jq verify-bank.rs verify-bank verify-bank.jsonl \
    bank-inputs.sha256 bank-inputs.check bank-readback.jsonl toolchain.txt \
    build-final.log runtime-tests.log finite.log calibrate-wick.sh verify-calibration.jq seal-wick.sh \
    build-initial-red.log writer-build-initial-red.patch \
    runtime-tests-fixture-placement-red.log writer-fixture-placement-red.patch \
    target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod a-w CANDIDATE.sha256
