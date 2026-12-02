#!/usr/bin/env bash
set -euo pipefail

w=$(realpath "${1:?writer root with successful build and finite data}")
prior=$(realpath "${2:?sealed #4239 release writer}")
runs=$(dirname "$(dirname "$prior")")
recipe=$(realpath "$(dirname "$0")")
factbind="$runs/20261124-codex-factbind/writer"
harness="$runs/20261123-codex-homepara/writer/target/release/uor-harness"
cd "$w"
test ! -e CANDIDATE.sha256
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 changed-source.sha256 executables.sha256 predecessor.sha256)
(cd "$factbind" && sha256sum -c --quiet CANDIDATE.sha256)
awk 'NR==FNR { changed[$2]=1; next } !($2 in changed)' \
    "$prior/changed-source.sha256" "$factbind/source-tree.sha256" > inherited-source.sha256
(cd "$prior" && sha256sum -c --quiet "$w/inherited-source.sha256")
awk '/^\+\+\+ b\// {print substr($2,3)}' "$recipe/writer.patch" > changed-paths.txt
mkdir reconstruction
while IFS= read -r f; do
    mkdir -p "reconstruction/$(dirname "$f")"
    cp "$prior/source/$f" "reconstruction/$f"
    chmod u+w "reconstruction/$f"
done < changed-paths.txt
(cd reconstruction && patch --batch --forward --fuzz=0 -p1 -i "$recipe/writer.patch") > reconstruction.log
while IFS= read -r f; do
    cmp "source/$f" "reconstruction/$f"
done < changed-paths.txt
cmp source/crates/uor-r4-discrete/src/post_home_release.rs "$recipe/post_home_release.rs"
awk 'NR==FNR { changed["source/"$1]=1; next } !($2 in changed)' \
    changed-paths.txt inherited-source.sha256 | sha256sum -c --quiet
awk 'NR==FNR { changed["source/"$1]=1; next } !($2 in changed)' \
    changed-paths.txt "$prior/changed-source.sha256" | sha256sum -c --quiet
cmp <(cd "$prior" && find source -type l -printf '%p %l\n' | LC_ALL=C sort) \
    <(find source -type l -printf '%p %l\n' | LC_ALL=C sort)
find source -type l -printf '%p %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
cmp <(cut -d ' ' -f3- source-tree.sha256) <(
    { (cd "$prior" && find source -type f -print)
      printf '%s\n' source/crates/uor-r4-discrete/src/post_home_release.rs
    } | LC_ALL=C sort
)
(cd finite && sha256sum -c --quiet finite.sha256 inputs.sha256)
(cd source && UOR_LAB=codex "$harness" check --only harness.native_space_contract) > native-space.log
rg -q '1 rule(s)?, 0 failed' native-space.log
rg -q 'post_home_release_requires_both_original_periods_and_only_consumes_once .*ok' runtime-tests.log
if test ! -e toolchain.txt; then
    export PATH="$HOME/.cargo/bin:$PATH" CARGO_HOME="$w/cargo-home"
    rustc --version --verbose > toolchain.txt
    cargo --version >> toolchain.txt
    findmnt -n -o SOURCE,FSTYPE --target "$w" >> toolchain.txt
fi
sha256sum "$prior/CANDIDATE.sha256" "$prior/changed-source.sha256" "$prior/executables.sha256" \
    "$factbind/source-tree.sha256" "$harness" > predecessor.sha256
{
    sed 's,^,source/,' changed-paths.txt
    echo source/crates/uor-r4-discrete/src/post_home_release.rs
} | xargs sha256sum > changed-source.sha256
sha256sum target/release/statement-release > executable.sha256
date -u +%Y-%m-%dT%H:%M:%SZ > CANDIDATE.utc
sha256sum CANDIDATE.utc predecessor.sha256 changed-paths.txt changed-source.sha256 executable.sha256 \
    inherited-source.sha256 source-tree.sha256 source-tree-symlinks.txt toolchain.txt build-seal.log \
    runtime-tests.log native-space.log reconstruction.log finite/finite.sha256 finite/matrix.check \
    recipe/* > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
chmod a-w CANDIDATE.sha256 CANDIDATE.utc
sha256sum CANDIDATE.sha256 executable.sha256 target/release/statement-release
