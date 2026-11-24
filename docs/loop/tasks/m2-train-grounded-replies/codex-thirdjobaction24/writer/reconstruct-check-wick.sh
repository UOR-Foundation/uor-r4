#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?sealed writer directory}")
rebuilt=$(realpath "${2:?independent build directory}")
runs=$(dirname "$(dirname "$writer")")
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
(
    cd "$writer"
    sha256sum -c --quiet CANDIDATE.sha256 executable.sha256 source-tree.sha256
    cd finite
    sha256sum -c --quiet finite.sha256 inputs.sha256
)
cd "$rebuilt"
test ! -e RECONSTRUCTION.sha256
sha256sum -c --quiet "$writer/source-tree.sha256"
rg '1 rule(s)?, 0 failed' native-space.log
rg 'test result: ok. 141 passed; 0 failed' runtime-tests.log
mkdir comparison
cd comparison
finite="$writer/finite"
capture=$(dirname "$(awk '/\/CAPTURE.sha256$/ {print $2}' "$finite/inputs.sha256")")
packet=("$capture"/{blind,spans,first-home,pending,rival,successor-rival}.json)
executable="$rebuilt/target/release/statement-release"
for arm in native stop home; do
    "$executable" "$d11" "third-action-$arm" "${packet[@]}" > "$arm.json" 2> "$arm.stderr"
    test ! -s "$arm.stderr"
    cmp "$finite/$arm.json" "$arm.json"
done
cd ..
sha256sum "$writer/CANDIDATE.sha256" "$writer/target/release/statement-release" \
    target/release/statement-release build.log runtime-tests.log native-space.log toolchain.txt \
    comparison/* > RECONSTRUCTION.sha256
sha256sum -c --quiet RECONSTRUCTION.sha256
sha256sum RECONSTRUCTION.sha256
