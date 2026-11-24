#!/usr/bin/env bash
set -euo pipefail
w=$(realpath "${1:?release work root}")
p=$(realpath "${2:?sealed factbind run}")
cd "$w"
mkdir reconstruction
while IFS= read -r f; do
    mkdir -p "reconstruction/$(dirname "$f")"
    cp "$p/writer/source/$f" "reconstruction/$f"
    chmod u+w "reconstruction/$f"
done < changed-paths.txt
(cd reconstruction && patch --batch --forward --fuzz=0 -p1 -i "$w/recipe/writer.patch") > reconstruction.log
while IFS= read -r f; do
    cmp "source/$f" "reconstruction/$f"
done < changed-paths.txt
cmp source/crates/uor-r4-discrete/src/statement_release.rs recipe/statement_release.rs
cmp source/crates/uor-r4-integer/src/bin/statement_release/batch.rs recipe/batch.rs
cmp donors.json recipe/donors.json
(cd finite && sha256sum -c --quiet finite.sha256)
(cd old-requests && sha256sum -c --quiet requests.sha256)
(cd "$p/writer" && sha256sum -c --quiet CANDIDATE.sha256 stock-inputs.sha256)
(cd "$p/reader" && sha256sum -c --quiet READER.sha256)
sha256sum "$p/writer/CANDIDATE.sha256" "$p/writer/stock-inputs.sha256" \
    "$p/reader/READER.sha256" > predecessor.sha256
{ sed 's,^,source/,' changed-paths.txt
  echo source/crates/uor-r4-discrete/src/statement_release.rs
  echo source/crates/uor-r4-integer/src/bin/statement_release/batch.rs
} | xargs sha256sum > changed-source.sha256
sha256sum target/release/{statement-release,direct-retry-writer,factbind-batch} > executables.sha256
date -u +%Y-%m-%dT%H:%M:%SZ > CANDIDATE.utc
sha256sum CANDIDATE.utc predecessor.sha256 changed-paths.txt changed-source.sha256 executables.sha256 \
    donors.json build.log runtime-tests.log native-space.log reconstruction.log \
    finite/finite.sha256 old-requests/requests.sha256 recipe/* > CANDIDATE.sha256
sha256sum -c --quiet CANDIDATE.sha256
sha256sum CANDIDATE.sha256
