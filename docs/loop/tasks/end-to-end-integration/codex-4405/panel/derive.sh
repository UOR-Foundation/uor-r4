#!/usr/bin/env bash
set -euo pipefail
umask 077

if [[ $# != 2 ]]; then
  echo "usage: derive.sh SEALED_4404_CROSS_PANEL NEW_OUTPUT_DIRECTORY" >&2
  exit 2
fi

panel=$1
output=$2
code=$(dirname "$0")
(
  cd "$panel"
  sha256sum -c <<'PINS'
7a1bb25926c7e6b4fca04bdadc7e0c83b70e418c223d5378c4b807afa12745c6  projection.json
2a2a41c676ae99626caac89fb528ee9d13e696847b8171c4fb026b78be617bf6  truth.json
c03838b0ed55c7d0b3a819fcfe6c66c01d42458d49f102f3f373df59fbb0162d  probes.json
97fef22b38622cd389faf3c2eb8b9423217f0f27d8c4be7b7064df9488e12fe8  boundaries.jsonl
PINS
)

mkdir "$output"
# Slurp every pair before publishing either projection. A failed check leaves an empty run directory.
packets=$(jq -ecn \
  --slurpfile projection "$panel/projection.json" \
  --slurpfile truth "$panel/truth.json" \
  --slurpfile probes "$panel/probes.json" \
  --slurpfile boundaries "$panel/boundaries.jsonl" \
  -f "$code/derive.jq" | jq -ecs 'select(length == 8)')
jq -c '.[] | .request' <<< "$packets" > "$output/requests.jsonl"
jq -c '.[] | .truth' <<< "$packets" > "$output/truth.jsonl"
(
  cd "$output"
  sha256sum requests.jsonl truth.jsonl > members.sha256
)
