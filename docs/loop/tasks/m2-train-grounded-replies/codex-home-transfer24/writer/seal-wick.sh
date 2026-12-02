#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed #4247 writer root}")
recipe=$(realpath "$(dirname "$0")")
cd "$writer"
test ! -e CANDIDATE.sha256
test ! -e CANDIDATE.utc
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 source-tree.sha256 executable.sha256)
(cd finite && sha256sum -c --quiet finite.sha256 inputs.sha256)
sha256sum "$prior/CANDIDATE.sha256" "$prior/source-tree.sha256" "$prior/target/release/statement-release" \
    predecessor-statement-release > predecessor.sha256
sha256sum target/release/statement-release > executable.sha256
sed 's|^|source/|' changed-paths.txt | xargs sha256sum > changed-source.sha256
awk 'NR==FNR { changed[$2]=1; next } !($2 in changed)' \
    changed-source.sha256 "$prior/source-tree.sha256" > inherited-source.sha256
sha256sum -c --quiet changed-source.sha256 inherited-source.sha256
cat changed-source.sha256 inherited-source.sha256 | LC_ALL=C sort -k2 > source-tree.sha256
find source -type l -printf '%p %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
cmp source-tree-symlinks.txt "$prior/source-tree-symlinks.txt"
date -u +%FT%TZ > CANDIDATE.utc
sha256sum CANDIDATE.utc predecessor.sha256 predecessor.check executable.sha256 changed-paths.txt \
    changed-source.sha256 inherited-source.sha256 source-tree.sha256 source-tree-symlinks.txt \
    patch.log build.log runtime-tests.log native-space.log toolchain.txt finite.log \
    finite/finite.sha256 finite/inputs.sha256 finite/matrix.json finite/summary.json finite/matrix.check \
    "${recipe#"$writer/"}"/{writer.patch,build-wick.sh,finite-wick.sh,check-finite.jq,seal-wick.sh,reconstruct-check-wick.sh} \
    > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod a-w CANDIDATE.sha256 CANDIDATE.utc executable.sha256
sha256sum CANDIDATE.sha256 executable.sha256
