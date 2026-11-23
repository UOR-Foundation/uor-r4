#!/usr/bin/env bash
set -euo pipefail
umask 077

run=$(realpath "${1:?home value run root}")
prior="$(dirname "$run")/20261123-codex-homelive"
cd "$(dirname "$0")"
test ! -e historical-layouts.sha256
(
    cd "$prior/capture"
    sha256sum --strict --quiet -c BLIND.sha256
)
(
    cd "$prior/grade/results"
    sha256sum --strict --quiet -c READBACK.sha256
)
(
    cd "$run/capture"
    sha256sum --strict --quiet -c BLIND.sha256
)
sha256sum "$prior/capture/manifest.json" "$prior/grade/results/joined.json" \
  "$run/capture/manifest.json" > historical-layout-inputs.sha256
jq -ec --slurpfile old "$prior/capture/manifest.json" \
  --slurpfile grade "$prior/grade/results/joined.json" \
  -f historical-layouts.jq "$run/capture/manifest.json" > historical-layouts.json
jq -e '{rows:(.rows|length),predecessor_layouts:.census}' historical-layouts.json \
  > historical-layout-census.json
date -u +%FT%T.%3NZ > historical-layout-seal.utc
sha256sum historical-layouts.jq historical-layouts-wick.sh historical-layout-inputs.sha256 \
  historical-layouts.json historical-layout-census.json historical-layout-seal.utc > historical-layouts.sha256
sha256sum --strict -c historical-layouts.sha256 historical-layout-inputs.sha256
chmod a-w historical-layouts.* historical-layout-*.{json,sha256,utc} historical-layouts-wick.sh
