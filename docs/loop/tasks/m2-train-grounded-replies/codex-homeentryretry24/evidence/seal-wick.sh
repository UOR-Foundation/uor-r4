#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}")
panel_sha=${2:?detached frozen panel digest}
review_sha=${3:?detached nonauthor FIT digest}
cd "$r/evidence"
test ! -e FIT.sha256
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
sha256sum --strict --quiet -c "$r/build/BINARY.sha256"
(cd "$r/panel/frozen" && echo "$panel_sha  freeze.sha256" | sha256sum --strict --quiet -c - &&
  sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$r/review" && echo "$review_sha  FIT.md" | sha256sum --strict --quiet -c -)
(cd "$r/smoke" && sha256sum --strict --quiet -c smoke.sha256)
for log in runtime tokenizer client carrier; do rg -q 'test result: ok\. [1-9]' "$r/build/$log-test.log"; done
rg -q 'Finished' "$r/build/no-reader.log"
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.utc pre-run.md source.sha256 build-wick.sh smoke-wick.sh seal-wick.sh dispatch-wick.sh boundaries.jq \
   "$r/preflight/ORDER.md" "$r/preflight/base.git-blobs" "$r/build/BINARY.sha256" "$r/build/target/release/uor-chat" \
   "$r/smoke/smoke.sha256" "$r/panel/frozen/freeze.sha256" "$r/review/FIT.md" > FIT.sha256
sha256sum --strict --quiet -c FIT.sha256
sha256sum FIT.sha256
