#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?home-live writer}")
p=$(realpath "${2:?sealed release-handoff writer}")
cd "$r"
test ! -e CANDIDATE.sha256
paths=(
    crates/uor-r4-discrete/src/assistant_next.rs
    crates/uor-r4-discrete/src/conjunction.rs
    crates/uor-r4-discrete/src/pending_action.rs
    crates/uor-r4-discrete/src/pending_home_live.rs
    crates/uor-r4-discrete/src/pending_release_successor.rs
    crates/uor-r4-discrete/src/persistent_cursor_diagnostic.rs
    crates/uor-r4-discrete/src/role_handoff.rs
    docs/labs/question-causal-state/direct-retry/main.rs
)
printf '%s\n' "${paths[@]}" > changed-paths.txt
for path in "${paths[@]}"; do
    prior="$p/source/$path"
    label="a/$path"
    if [[ ! -e "$prior" ]]; then
        prior=/dev/null
        label=/dev/null
    fi
    result=0
    diff -u --label "$label" "$prior" --label "b/$path" "$r/source/$path" || result=$?
    test "$result" -eq 1
done > writer.patch
awk '/^\+\+\+ b\// {print substr($0,7)}' writer.patch > patch-paths.txt
cmp changed-paths.txt patch-paths.txt > patch-paths.check
for f in build-wick.sh finite-wick.sh verify-finite.jq historical-probes.json; do cp -p "recipe/$f" "$f"; done
export PATH="$HOME/.cargo/bin:$PATH"
{ rustc -vV; cargo -V; uname -sm; } > toolchain.txt
sha256sum "$p/CANDIDATE.sha256" "$p/source-tree.sha256" \
    "$p/target/release/direct-retry-writer" "$p/finite/finite.sha256" > predecessor.sha256

# Reconstruct the changed sources with the published patch.
mkdir -p source-delta-proof/source
for path in "${paths[@]}"; do
    mkdir -p "source-delta-proof/source/$(dirname "$path")"
    if [[ -f "$p/source/$path" ]]; then cp "$p/source/$path" "source-delta-proof/source/$path"; fi
done
(cd source-delta-proof/source && patch --quiet --batch --forward --fuzz=0 -p1 -i "$r/writer.patch") > forward-patch.check
for path in "${paths[@]}"; do cmp "source-delta-proof/source/$path" "source/$path"; done > exact-delta.check
(cd source && patch --quiet --dry-run --batch --reverse --fuzz=0 -p1 -i "$r/writer.patch") > reverse-patch.check

# Compare all retained source paths and file bytes against the sealed predecessor.
sed 's@^@source/@' changed-paths.txt > changed-prefixed.txt
(cd "$p" && find source -type f | LC_ALL=C sort) > previous-file-paths.txt
find source -type f | LC_ALL=C sort > file-paths.txt
comm -23 previous-file-paths.txt file-paths.txt > removed-source-paths.txt
test ! -s removed-source-paths.txt
comm -13 previous-file-paths.txt file-paths.txt > added-source-paths.txt
test "$(cat added-source-paths.txt)" = source/crates/uor-r4-discrete/src/pending_home_live.rs
awk 'NR==FNR {touched[$1]; next} !($2 in touched)' changed-prefixed.txt "$p/source-tree.sha256" > unchanged-source.sha256
sha256sum -c --quiet unchanged-source.sha256 > unchanged-source.check
find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
cmp "$p/source-tree-symlinks.txt" source-tree-symlinks.txt > source-symlinks.check
find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
sha256sum -c --quiet source-tree.sha256 > source-tree.check

(cd finite && sha256sum -c --quiet finite.sha256 inputs.sha256) > finite.check
(cd source && "$HOME/.cargo/bin/uor-harness" check --only harness.native_space_contract) > native-space.log
date -u +%FT%TZ > CANDIDATE.utc
sha256sum CANDIDATE.utc CONTRACT.md build-wick.sh finite-wick.sh seal-wick.sh verify-finite.jq \
    historical-probes.json writer.patch changed-paths.txt patch-paths.check predecessor.sha256 \
    predecessor.check copied-source.check source-tree.sha256 source-tree-symlinks.txt \
    source-tree.check source-symlinks.check unchanged-source.check added-source-paths.txt \
    removed-source-paths.txt exact-delta.check forward-patch.check reverse-patch.check \
    exact-source-build.log runtime-tests.log native-space.log toolchain.txt \
    finite/finite-check.json finite/finite.sha256 finite/inputs.sha256 finite.check \
    target/release/direct-retry-writer > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod a-w CANDIDATE.sha256 CANDIDATE.utc CONTRACT.md build-wick.sh finite-wick.sh seal-wick.sh \
    verify-finite.jq historical-probes.json writer.patch changed-paths.txt predecessor.sha256
chmod -R a-w source finite
chmod a-w "$r"
