#!/usr/bin/env bash
set -euo pipefail
base=$(cd "$(dirname "$0")" && pwd)
out="${1:?new calibration directory}"
mkdir "$out"
cd "$out"
jq -n -f "$base/fixture.jq" > fixture.json
jq '.reference' fixture.json > ref.json
jq '.raw' fixture.json > raw.json
jq -ef "$base/recount.jq" --slurpfile raw raw.json ref.json > rows.json
jq -e 'INDEX(.id) |
   .["exact-stop"].returned.source_exact and
   .["exact-continue"].returned.source_exact and
   (.["exact-continue"].returned.boundary_token==617) and
   .["wrong-first-address"].returned.literal_exact and
   (.["wrong-first-address"].returned.first_address_difference==3) and
   (.["wrong-first-address"].returned.first_period_exact|not) and
   .["wrong-home-address"].returned.literal_exact and
   .["wrong-home-address"].returned.first_period_exact and
   (.["wrong-home-address"].returned.first_address_difference==9) and
   .["retry-discarded-correct"].first.source_exact and
   (.["retry-discarded-correct"].returned.source_exact|not) and
   (.["retry-discarded-correct"].retries==1) and
   (.["wrong-stop"].returned.boundary_token==1) and
   (.["wrong-stop"].returned.boundary_expected==617) and
   (.absent.returned.spoke|not) and
   .["ambiguous-claimed"].returned.foil_claim and
   (.["unreached"].reached|not)' rows.json > outcomes.check
jq '.rows[0].passes[0].steps[3].source=1' raw.json > corrupt.json
if jq -ef "$base/recount.jq" --slurpfile raw corrupt.json ref.json > corrupt.stdout 2> corrupt.stderr; then
    exit 1
fi
rg -F 'physically incoherent trace' corrupt.stderr > corrupt.check
sha256sum fixture.json ref.json raw.json rows.json outcomes.check corrupt.json corrupt.stdout corrupt.stderr corrupt.check > calibration.sha256
