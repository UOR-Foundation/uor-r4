#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run}")
panel_sha=${2:?detached frozen panel digest}
review_sha=${3:?detached nonauthor fitness digest}
binding_sha=${4:?detached nonauthor final source and control digest}
cd "$r/evidence"
test ! -e dispatch.sha256
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
sha256sum --strict --quiet -c "$r/build/BINARY.sha256"
(cd "$r/panel/frozen" && echo "$panel_sha  freeze.sha256" |sha256sum --strict --quiet -c - &&
  sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$r/review" && printf '%s  %s\n' "$review_sha" FIT.md "$binding_sha" BINDING.md |sha256sum --strict --quiet -c -)
(cd "$r/smoke" && sha256sum --strict --quiet -c smoke.sha256)
for suite in runtime tokenizer client carrier; do rg -q 'test result: ok\. [1-9]' "$r/build/$suite-test.log"; done
rg -q 'Finished' "$r/build/no-reader.log"
test -s "$r/preflight/workspace.verified"
date -u +%FT%T.%NZ > dispatch.utc
sha256sum dispatch.utc pre-run.md build-wick.sh seal-wick.sh smoke-wick.sh dispatch-wick.sh \
  sites.jq counts.jq compare.jq measure-wick.sh source.sha256 "$r/preflight/ORDER.md" "$r/preflight/workspace.git-blobs" \
  "$r/build/BINARY.sha256" "$r/build/target/release/uor-chat" "$r/panel/frozen/freeze.sha256" "$r/review/FIT.md" "$r/review/BINDING.md" \
  "$r/smoke/smoke.sha256" > dispatch.sha256
sha256sum --strict --quiet -c dispatch.sha256
sha256sum dispatch.sha256
