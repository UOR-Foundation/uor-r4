#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "$1")
prior=$(realpath "$2")
recipe=$(realpath "$(dirname "$0")")
cd "$writer"
test ! -e CANDIDATE.sha256
cp "$recipe"/{CONTRACT.md,build-wick.sh,writer.patch,changed-paths.txt,finite-wick.sh,verify-finite.jq,seal-wick.sh} .
sha256sum "$prior/CANDIDATE.sha256" "$prior/source-tree.sha256" \
    "$prior/source-tree-symlinks.txt" "$prior/target/release/direct-retry-writer" > predecessor.sha256
LC_ALL=C find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
LC_ALL=C find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
cmp "$prior/source-tree-symlinks.txt" source-tree-symlinks.txt
diff_status=0
diff -U0 "$prior/source-tree.sha256" source-tree.sha256 > source-delta.txt || diff_status=$?
test "$diff_status" -eq 1
sed -n '/^[-+][a-f0-9][a-f0-9]/{s/.*  source\///;p;}' source-delta.txt | LC_ALL=C sort -u > observed-paths.txt
cmp changed-paths.txt observed-paths.txt
sed -n 's/^+++ b\///p' writer.patch | LC_ALL=C sort -u > patch-paths.txt
cmp changed-paths.txt patch-paths.txt
(cd source && patch --dry-run --quiet --batch --reverse --fuzz=0 -p1 -i "$writer/writer.patch") > reverse-patch.check

mkdir source-delta-proof
while IFS= read -r source_path; do
    mkdir -p "source-delta-proof/$(dirname "$source_path")"
    if [[ -e "$prior/source/$source_path" ]]; then
        cp "$prior/source/$source_path" "source-delta-proof/$source_path"
        chmod u+w "source-delta-proof/$source_path"
    fi
done < changed-paths.txt
(cd source-delta-proof && patch --quiet --batch --forward --fuzz=0 -p1 -i "$writer/writer.patch") > forward-patch.check
while IFS= read -r source_path; do
    cmp "source/$source_path" "source-delta-proof/$source_path"
done < changed-paths.txt > exact-delta.check

sha256sum -c --quiet source-tree.sha256 predecessor.sha256 > source-tree.check
(cd finite && sha256sum -c --quiet finite.sha256 inputs.sha256) > finite.check
rg -q 'release_home_literal_refuses_equal_token_at_real_assistant_address \.\.\. ok' runtime-tests.log
rg -q 'release_protects_native_next_into_an_addressed_fact \.\.\. ok' runtime-tests.log
rg -q 'test result: ok\. 132 passed; 0 failed;' runtime-tests.log
tail -n 1 exact-source-build.log | sha256sum -c --quiet
export PATH="$HOME/.cargo/bin:$PATH"
{
    rustc -Vv
    cargo -V
    uname -sm
} > toolchain.txt

shopt -s nullglob
retained=(finite-attempt-*.log finite-attempt-*/inputs.sha256)
for run in attempt-1 attempt-2 attempt-3; do
    retained+=("$run/exact-source-build.log" "$run/runtime-tests.log" "$run/target/release/direct-retry-writer")
done
retained+=(attempt-1-recipe/* attempt-2/recipe/* attempt-3/recipe/* attempt-1/probe/*.json)
referenced=()
for path in "${retained[@]}"; do
    if [[ -f "$path" ]]; then referenced+=("$path"); fi
done
if (("${#referenced[@]}")); then
    sha256sum "${referenced[@]}" > retained-attempts.sha256
    sha256sum -c --quiet retained-attempts.sha256
else
    : > retained-attempts.sha256
fi
date -u '+%Y-%m-%dT%H:%M:%SZ' > CANDIDATE.utc
sha256sum CANDIDATE.utc CONTRACT.md build-wick.sh finite-wick.sh verify-finite.jq seal-wick.sh \
    writer.patch finite.log finite/inputs.sha256 finite/finite.sha256 finite.check \
    toolchain.txt exact-source-build.log runtime-tests.log source-tree.sha256 source-tree-symlinks.txt \
    changed-paths.txt observed-paths.txt patch-paths.txt source-delta.txt predecessor.sha256 copied-source.check \
    predecessor.check forward-patch.check reverse-patch.check exact-delta.check source-tree.check \
    retained-attempts.sha256 target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod -R a-w source source-delta-proof finite
if [[ "$recipe" == "$writer/recipe" ]]; then chmod -R a-w "$recipe"; fi
if (("${#referenced[@]}")); then chmod a-w "${referenced[@]}"; fi
chmod a-w ./*.sh ./*.jq ./*.sha256 ./*.check ./*.log ./*.txt \
    CANDIDATE.utc CONTRACT.md writer.patch target/release/direct-retry-writer target/release "$writer"
sha256sum CANDIDATE.sha256 source-tree.sha256 finite/finite.sha256 target/release/direct-retry-writer
