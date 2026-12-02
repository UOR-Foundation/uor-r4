#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed home-relation writer root}")
cd "$writer"
test ! -e CANDIDATE.sha256
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
sha256sum "$prior"/{CANDIDATE.sha256,source-tree.sha256,source-tree-symlinks.txt,finite/finite.sha256} > predecessor.sha256
find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
cmp "$prior/source-tree-symlinks.txt" source-tree-symlinks.txt
find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
cmp <(cut -c67- "$prior/source-tree.sha256") <(cut -c67- source-tree.sha256)
paste "$prior/source-tree.sha256" source-tree.sha256 |
    awk -F '\t' 'substr($1,1,64)!=substr($2,1,64) {print substr($1,74)}' > observed-paths.txt
cmp changed-paths.txt observed-paths.txt
while IFS= read -r file; do
    mkdir -p "reconstruction/$(dirname "$file")"
    cp "$prior/source/$file" "reconstruction/$file"
    chmod u+w "reconstruction/$file"
done < changed-paths.txt
(cd reconstruction && patch --batch --forward --fuzz=0 -p1 -i "$writer/recipe/writer.patch") > reconstruction.log
(cd reconstruction && sha256sum --check --quiet "$writer/changed-source.sha256")
(cd source && sha256sum --check --quiet "$writer/changed-source.sha256")
(cd finite && sha256sum --check --quiet finite.sha256 inputs.sha256)
sha256sum --check --quiet executables.sha256
export PATH="$HOME/.cargo/bin:$PATH"
{ rustc -vV; cargo -V; uname -sm; } > toolchain.txt
date -u +%FT%TZ > CANDIDATE.utc
sha256sum CANDIDATE.utc recipe/{build-wick.sh,finite-wick.sh,seal-wick.sh,check-writer.jq,finite-ordinary.rs,writer.patch} \
    predecessor.sha256 toolchain.txt changed-paths.txt observed-paths.txt changed-source.sha256 source-tree.sha256 \
    source-tree-symlinks.txt reconstruction.log build.log runtime-tests.log native-space.log patch.log executables.sha256 \
    target/release/direct-retry-writer finite/{finite.sha256,inputs.sha256,cases.json,abstain.check} > CANDIDATE.sha256
sha256sum --check --quiet CANDIDATE.sha256
chmod -R a-w source finite recipe reconstruction
chmod a-w target/release/direct-retry-writer CANDIDATE.sha256 CANDIDATE.utc
