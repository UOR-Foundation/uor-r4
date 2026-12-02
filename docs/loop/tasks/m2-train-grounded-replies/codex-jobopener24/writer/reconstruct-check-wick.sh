#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?sealed writer directory}")
rebuilt=$(realpath "${2:?independent build directory}")
runs=$(dirname "$(dirname "$writer")")
executable="$rebuilt/target/release/statement-release"
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256)
(cd "$writer/finite" && sha256sum -c --quiet finite.sha256)
cd "$rebuilt"
test ! -e RECONSTRUCTION.sha256
sha256sum -c --quiet "$writer/source-tree.sha256"
rg '1 rule(s)?, 0 failed' native-space.log
rg 'test result: ok. 140 passed; 0 failed' runtime-tests.log
mkdir comparison
cd comparison
finite="$writer/finite"
id=$(jq -r '.rows[0].id' "$finite/one-blind.json")
packet=("$finite"/one-{blind,spans,first-home,pending,rival}.json)
for arm in native authenticated wrong-address; do
    "$executable" "$d11" "job-$arm" "${packet[@]}" > "$arm.json" 2> "$arm.stderr"
    test ! -s "$arm.stderr"
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$finite/$arm.json" | cmp - "$arm.json"
done
jq -c '.rows[].pending = "stop"' "$finite/one-pending.json" > stop.json
"$executable" "$d11" job-authenticated "${packet[@]:0:3}" stop.json "${packet[4]}" \
    > stop-rebuilt.json 2> stop-rebuilt.stderr
"$writer/target/release/statement-release" "$d11" job-authenticated "${packet[@]:0:3}" stop.json "${packet[4]}" \
    > stop-primary.json 2> stop-primary.stderr
test ! -s stop-rebuilt.stderr
test ! -s stop-primary.stderr
cmp stop-primary.json stop-rebuilt.json
jq -e '[.rows[].passes[].post_home_receipt | select(.status == "selected") | .pending] == ["stop"]' \
    stop-rebuilt.json > stop.check
cd ..
sha256sum "$writer/CANDIDATE.sha256" "$writer/target/release/statement-release" \
    target/release/statement-release build.log runtime-tests.log native-space.log toolchain.txt \
    comparison/* > RECONSTRUCTION.sha256
sha256sum -c --quiet RECONSTRUCTION.sha256
sha256sum RECONSTRUCTION.sha256
