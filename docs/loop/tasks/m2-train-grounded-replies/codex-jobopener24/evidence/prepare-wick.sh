#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?new run root}")
p="$(dirname "$r")/20261124-codex-posthomerelease"
mkdir "$r/shared"
cd "$r/shared"
cp "$p/analysis/independent.jq" "$p/analysis/paired.jq" "$p/verification/donors.json" "$p/verification/tokenizer.json" .
cat > inherited.sha256 <<'PINS'
1efd01bcbfde64f89a810ccdcf0f93e70571ec68446107c222e38583d1b43331  independent.jq
e8ca4cc1696cc385728f05a07a31909fe522f80536284ff221baefa33ea41a78  paired.jq
3732257ab6829fea08499db74fe38496b1d34a835df34733b2116d4334e7f7e3  donors.json
a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377  tokenizer.json
PINS
sha256sum --strict -c inherited.sha256
sha256sum --strict -c "$p/results/runtime.sha256"
