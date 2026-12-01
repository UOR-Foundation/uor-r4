#!/usr/bin/env bash
# Run on Wick in a checkout. All generated files go into a new private directory.
set -euo pipefail
umask 077
unit=$(dirname "$(realpath "$0")")
repo=$(realpath "$unit/../../../../..")
out=$(realpath -m "${1:?new output directory}")
[[ "$(hostname -s)" == wick ]]
mkdir "$out"
cp -R "$unit/gpu" "$out/gpu"
cd "$out"
bash gpu/build-wick.sh
bash gpu/build-replay-wick.sh
rustc --edition=2021 -O -D warnings "$unit/oracle/main.rs" -o oracle
rustc --edition=2021 -O -D warnings "$repo/crates/uor-r4-discrete/src/bin/exact-suffix-count.rs" -o table
rustc --edition=2021 --test -D warnings "$repo/crates/uor-r4-discrete/src/bin/exact-suffix-count.rs" -o table-tests
./table-tests > table-tests.log
./oracle fixture fixture
bash gpu/run-wick.sh fixture/input.tsv events.tsv 2> emit-device.txt
./oracle verify fixture events.tsv ./table > oracle.log
# Empty prompt cells survive splitting on a non-whitespace delimiter.
mkdir replay
while IFS='|' read -r artifact cap eos prompt reference; do
    readback="replay/$reference"
    bash gpu/run-replay-wick.sh "fixture/$artifact" "$cap" "$eos" "$prompt" > "$readback" 2> "$readback.device"
    cmp "fixture/$reference" "$readback"
done < <(tr '\t' '|' < fixture/traces.tsv)
for corrupt in wrong-magic truncated trailing-byte zero-count; do
    if bash gpu/run-replay-wick.sh "fixture/$corrupt.bin" 2 1 "" > "replay/$corrupt.stdout" 2> "replay/$corrupt.device"; then
        echo "accepted corrupt artifact $corrupt" >&2
        exit 1
    fi
    grep -Fxq 'replay: invalid packed table' "replay/$corrupt.device"
    test ! -s "replay/$corrupt.stdout"
done
bash "$unit/paired-control.sh" gpu/run-wick.sh gpu/run-replay-wick.sh ./table pair > pair.log
bash "$unit/exposure-shape.sh" shape
(cat oracle.log; wc -l < fixture/traces.tsv; cat pair.log) > results.txt
sha256sum oracle table gpu/emit gpu/replay fixture/{unpruned,bounded,empty}.bin pair/{full,unigram}.bin events.tsv > artifacts.sha256
