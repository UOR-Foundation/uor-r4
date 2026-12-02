#!/usr/bin/env bash
set -euo pipefail
umask 077
base=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
prior="$runs/20261124-codex-jobsuccessor"
archived="$prior/capture/primary"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
mkdir "$base/calibration"
cd "$base/calibration"
sha256sum --strict -c "$prior/grade/dispatch-inputs.sha256" > predecessor.check
(cd "$archived" && sha256sum --strict -c CAPTURE.sha256 packets.sha256 raw.sha256) > archived.check
(cd "$prior/results" && sha256sum --strict -c runtime.sha256 raw.sha256) > results.check
d11=$(awk 'NR==2 {print $2}' "$prior/capture/frozen-inputs.sha256")
writer="$prior/writer/target/release/statement-release"
packets=(blind spans first-home pending rival successor-rival)
args=()
for packet in "${packets[@]}"; do args+=("$archived/$packet.json"); done
sha256sum "$writer" "$d11" "$UOR_FACT_READER" "${args[@]}" \
    "$archived/reference.json" "$prior/results/authenticated.json" > inputs.sha256
"$writer" "$d11" next-authenticated "${args[@]}" > authenticated.json 2> authenticated.stderr
test ! -s authenticated.stderr
cmp authenticated.json "$prior/results/authenticated.json"
jq -en --slurpfile observed authenticated.json --slurpfile references "$archived/reference.json" \
    --slurpfile spans "$archived/spans.json" -f "$base/cancel.jq" > summary.json
sha256sum predecessor.check archived.check results.check inputs.sha256 authenticated.json authenticated.stderr summary.json \
    > calibration.sha256
