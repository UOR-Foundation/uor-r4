#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?sealed writer directory}")
rebuilt=$(realpath "${2:?independent build directory}")
runs=$(dirname "$(dirname "$writer")")
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256)
(cd "$writer/finite" && sha256sum -c --quiet finite.sha256)
cd "$rebuilt"
test ! -e RECONSTRUCTION.sha256
sha256sum -c --quiet "$writer/source-tree.sha256"
rg '1 rule(s)?, 0 failed' native-space.log
rg 'test result: ok. 141 passed; 0 failed' runtime-tests.log
mkdir comparison
cd comparison
finite="$writer/finite"
id=$(jq -r '.rows[0].id' "$finite/one-blind.json")
packet=("$finite"/one-{blind,spans,first-home,pending,rival,successor-rival}.json)
executable="$rebuilt/target/release/statement-release"
for arm in native authenticated wrong-address; do
    "$executable" "$d11" "next-$arm" "${packet[@]}" > "$arm.json" 2> "$arm.stderr"
    test ! -s "$arm.stderr"
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$finite/$arm.json" | cmp - "$arm.json"
done
jq -c --slurpfile pending "$finite/predecessor.json" '
    ($pending[0].rows | map(select(.passes[0].post_home_receipt.pending == "stop")) | .[0].id) as $stop |
    .rows |= map(select(.id == $stop))
' "$finite/authenticated.json" > stop-reference.json
stop_id=$(jq -er '.rows[0].id' stop-reference.json)
capture=$(dirname "$(awk '/\/calibration.sha256$/ {print $2}' "$finite/inputs.sha256")")
stop=()
for name in blind spans first-home pending rival successor-rival; do
    jq -c --arg id "$stop_id" '.rows |= map(select(.id == $id))' "$capture/$name.json" > "stop-$name.json"
    stop+=("stop-$name.json")
done
"$executable" "$d11" next-authenticated "${stop[@]}" > stop-rebuilt.json 2> stop.stderr
test ! -s stop.stderr
cmp stop-reference.json stop-rebuilt.json
cd ..
sha256sum "$writer/CANDIDATE.sha256" "$writer/target/release/statement-release" \
    target/release/statement-release build.log runtime-tests.log native-space.log toolchain.txt \
    comparison/* > RECONSTRUCTION.sha256
sha256sum -c --quiet RECONSTRUCTION.sha256
sha256sum RECONSTRUCTION.sha256
