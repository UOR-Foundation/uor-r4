#!/usr/bin/env bash
set -euo pipefail
w=$(realpath "${1:?writer}")
p=$(realpath "${2:?prior}")
cd "$w"
test ! -e CANDIDATE.sha256
(cd "$p" && sha256sum --check --quiet CANDIDATE.sha256)
sha256sum "$p"/{CANDIDATE.sha256,source-tree.sha256,source-tree-symlinks.txt} > predecessor.sha256
cp "$(dirname "$p")/capture/frozen-inputs.sha256" stock-inputs.sha256
sha256sum --check --quiet stock-inputs.sha256
(cd finite && sha256sum --check --quiet finite.sha256)
find source -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > source-tree.sha256
find source -type l -printf '%p -> %l\n' | LC_ALL=C sort > source-tree-symlinks.txt
cmp "$p/source-tree-symlinks.txt" source-tree-symlinks.txt
awk '{path=substr($0,67)} NR==FNR{old[path]=$1;next}{if(!(path in old)||old[path]!=$1)print substr(path,8);delete old[path]} END{for(p in old)print "removed",p}' "$p/source-tree.sha256" source-tree.sha256 | LC_ALL=C sort > observed.txt
{ cat changed-paths.txt; echo crates/uor-r4-discrete/src/fact_source.rs; echo crates/uor-r4-integer/src/bin/factbind/batch.rs; echo crates/uor-r4-integer/src/bin/factbind/serving.rs; } | LC_ALL=C sort > expected.txt
cmp expected.txt observed.txt
while IFS= read -r path; do
    mkdir -p "reconstruction/$(dirname "$path")"
    cp "$p/source/$path" "reconstruction/$path"
    chmod u+w "reconstruction/$path"
done < changed-paths.txt
(cd reconstruction && patch --batch --forward --fuzz=0 -p1 -i "$w/recipe/writer.patch") > reconstruction.log
mkdir -p reconstruction/crates/uor-r4-integer/src/bin/factbind
cp recipe/fact_source.rs reconstruction/crates/uor-r4-discrete/src/
cp recipe/{batch,serving}.rs reconstruction/crates/uor-r4-integer/src/bin/factbind/
(cd source && xargs -d '\n' sha256sum < ../expected.txt) > changed-source.sha256
(cd reconstruction && sha256sum --check --quiet "$w/changed-source.sha256")
sha256sum target/release/{uor-chat,factbind-batch,direct-retry-writer} > executables.sha256
reader="$(dirname "$w")/reader"
(cd "$reader" && sha256sum --check --quiet BINDING.sha256)
sha256sum "$reader"/{bin/native-fact-reader,BINDING.sha256} > finite-reader.sha256
rg -q 'test result: ok. 139 passed' runtime-tests.log
rg -q '1 rules, 0 failed' native-space.log
export PATH="$HOME/.cargo/bin:$PATH"
{ rustc -vV; cargo -V; uname -sm; } > toolchain.txt
date -u +%FT%TZ > CANDIDATE.utc
sha256sum CANDIDATE.utc predecessor.sha256 stock-inputs.sha256 source-tree.sha256 source-tree-symlinks.txt \
    finite-reader.sha256 expected.txt observed.txt reconstruction.log changed-source.sha256 toolchain.txt \
    build-batch.log build-client.log runtime-tests.log native-space.log patch.log executables.sha256 \
    recipe/{build-wick.sh,finite-wick.sh,seal-wick.sh,writer.patch,serving.rs,batch.rs,fact_source.rs} \
    target/release/{uor-chat,factbind-batch,direct-retry-writer} finite/finite.sha256 > CANDIDATE.sha256
sha256sum --check --quiet CANDIDATE.sha256
chmod -R a-w source finite recipe reconstruction
chmod a-w target/release/{uor-chat,factbind-batch,direct-retry-writer} CANDIDATE.sha256 CANDIDATE.utc
