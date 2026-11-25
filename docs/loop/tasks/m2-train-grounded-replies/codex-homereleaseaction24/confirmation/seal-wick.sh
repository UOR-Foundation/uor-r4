#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?confirmation root}")
first=$(realpath "${2:?original study root}")
panel_sha=${3:?detached panel hash}
fit_sha=${4:?detached test fitness}
binding_sha=${5:?final candidate binding}
cd "$r/evidence"
test ! -e dispatch.sha256
(cd "$r/panel/frozen" && echo "$panel_sha  freeze.sha256" | sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
(cd "$r/review" && printf '%s  %s\n' "$fit_sha" FIT.md "$binding_sha" BINDING.md | sha256sum --strict --quiet -c -)
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
(cd "$r/smoke" && sha256sum --strict --quiet -c smoke.sha256)
(cd "$r/scope-controls" && sha256sum --strict --quiet -c controls.sha256)
(cd "$r/ownership-controls" && sha256sum --strict --quiet -c controls.sha256)
(cd "$r/followup-controls" && sha256sum --strict --quiet -c controls.sha256)
sha256sum --strict --quiet -c "$r/build/BINARY.sha256"
echo "c03916be53a807ffdf580668570ccfbbe6686d7a9378dad526673dc276533612  $first/build/target/release/uor-chat" | sha256sum --strict --quiet -c -
cmp <(cut -d' ' -f1 "$r/preflight/workspace.git-blobs") "$r/preflight/workspace.verified"
for suite in runtime tokenizer client carrier; do rg -q 'test result: ok\. [1-9]' "$r/build/$suite-test.log"; done
rg -q 'Finished' "$r/build/no-reader.log"
date -u +%FT%T.%NZ > dispatch.utc
sha256sum dispatch.utc dispatch-wick.sh build-wick.sh smoke-wick.sh scope-controls-wick.sh seal-wick.sh measure-wick.sh \
  sites.jq counts.jq compare.jq repeat-successor.jq source.sha256 "$r/preflight/ORDER.md" "$r/preflight/workspace.git-blobs" \
  "$r/build/BINARY.sha256" "$r/build/target/release/uor-chat" "$first/build/target/release/uor-chat" \
  "$r/panel/frozen/freeze.sha256" "$r/review/FIT.md" "$r/review/BINDING.md" "$r/smoke/smoke.sha256" "$r/scope-controls/controls.sha256" "$r/ownership-controls/controls.sha256" "$r/followup-controls/controls.sha256" > dispatch.sha256
sha256sum --strict --quiet -c dispatch.sha256
sha256sum dispatch.sha256
