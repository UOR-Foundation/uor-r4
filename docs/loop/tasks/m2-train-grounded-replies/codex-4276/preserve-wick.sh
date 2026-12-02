#!/usr/bin/env bash
set -euo pipefail
test "$(hostname -s)" = wick
run=$(realpath "${1:?Wick admission quartet run}")
metadata=$(realpath -m "${2:?new custody metadata directory}")
archive=$(realpath -m "${3:?new ZFS sibling archive}")
packet=$(realpath -m "${4:?new packet directory}")
cd "$run"
test "$(findmnt -no FSTYPE --target "$run")" = zfs
test "${metadata%/*}" = "$run"
test ! -e "$archive"
key=${metadata##*/}
store="$run/stage/store-wick.sh"
runs=${run%/*}
prior="$runs/20261125-codex-joint-paired-margins"
predecessor="$runs/20261125-codex-window-pair-ending"

# Recheck producer seals before staging immutable inputs and results.
check() { (cd "$1" && sha256sum --strict --quiet -c "${@:2}"); }
check gpu-results-v1 receipt.sha256
check panel SHA256SUMS
check ordinary-serving-v1 serving.sha256
check ordinary-comparison-v1 comparison.sha256
check ordinary-parity-v1 replay.sha256
check ordinary-trace-scores-v1 trace-scores.sha256
check relation-compact-v1 compact.sha256 inputs.sha256
check relation-fit-v1 fit.sha256
check relation-models-v1 models.sha256
check relation-comparison-v1 comparison.sha256
check relation-replay-v1 receipt.sha256
check relation-build-v1 SOURCES.sha256
check legacy-ordinary-v1 receipt.sha256
for arm in matched displaced; do
    for cohort in dev regress; do
        check "relation-ordinary-v1/$arm/$cohort" lane.sha256 inputs.sha256
    done
done

mkdir "$metadata"
date -u +%FT%T.%NZ > "$metadata/start.utc"
bound="$run/bound-inputs-v1"
mkdir "$bound" "$bound/bin" "$bound/signed" "$bound/prior-controls"
cp -lL "$prior/input/"{parent.d11,tokenizer.json,previous.d11,prior-joint.d11,route-map.json} "$bound/signed/"
cp -lL "$predecessor/build/target/release/uor-chat" "$bound/bin/uor-chat-fixed"
cp -lL "$prior/input/window-bridge" "$bound/bin/window-bridge"
cp -lL "$predecessor/bridge-replay-v1/window-device-int" "$bound/bin/window-device-int"
cp -alL "$predecessor/panel/frozen-v2" "$bound/frozen-v2"
cp -alL "$prior/panel/dev-v1" "$bound/dev-v1"
cp -alL "$prior/panel/train-v1" "$bound/train-v1"
cp -alL "$prior/physical-wick-v1/matched" "$bound/prior-projections"
cp -alL "$prior/models-v1/joint" "$bound/prior-joint-models"
cp -alL "$prior/eval/"{stock-dev-v1,signed-dev-v1,joint-dev-v1,baseline-regress-v1,joint-regress-v1,readback-v4.jq} "$bound/prior-controls/"
test "$(sha256sum "$bound/signed/parent.d11" | cut -d' ' -f1)" = 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302
(cd "$bound" && find . -type f ! -name bound.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum) > "$bound/bound.sha256"
check "$bound" bound.sha256

for arm in capped uncapped matched displaced; do
    for fold in {0..8}; do
        case "$arm" in
            capped|uncapped) base="ordinary-models-v1/$arm/fold-$fold"; field=.sha256 ;;
            matched|displaced) base="relation-models-v1/$arm/fold-$fold"; field=.artifact_sha256 ;;
        esac
        hash=$(jq -er "$field" "$base/manifest.json")
        printf '%s\t%s\t%s\t%s\n' "$arm" "$fold" "$base/ordered-all.d11" "$hash"
    done
done > "$metadata/models.tsv"

# Whole closed outputs, followed by selected exact builds and their source trees.
{
    printf '%s\n' authority bound-inputs-v1 codec-comparison-v1 codec-comparison-v2 gpu-finite-v1 gpu-finite-v2 \
        gpu-input-v1 gpu-launch-v1 gpu-results-v1 legacy-ordinary-v1 ordinary-comparison-v1 ordinary-controls-v1 \
        ordinary-cost-recipe-v1 ordinary-costs-v1 ordinary-fold0-readback-v1 ordinary-models-v1 ordinary-parity-queue-v1 \
        ordinary-parity-v1 ordinary-preflight-v1 ordinary-preflight-v2 ordinary-preflight-v3 ordinary-recipe-v1 \
        ordinary-recipe-v2 ordinary-recipe-v3 ordinary-recipe-v4 ordinary-retention-v1 ordinary-serving-v1 \
        ordinary-trace-scores-v1 panel panel-structure-v1 readback-v1 relation-code-audit-v1 relation-compact-v1 \
        relation-comparison-v1 relation-finite-v1 relation-fit-v1 relation-models-v1 relation-ordinary-v1 \
        relation-readback-recipe-v1 relation-replay-dispatch-v1 relation-replay-finite-v1 relation-replay-smoke-launch-v1 \
        relation-replay-smoke-v1 relation-replay-v1 stage verification-v1 \
        "$key/start.utc" "$key/models.tsv" "$key/measured.paths" "$key/archive.paths"
    printf '%s\n' ordinary-parity-launch-* relation-replay-lease-*
    for build in ordinary-build-v1 ordinary-build-v2; do
        printf '%s\n' "$build/"{build.log,build.sha256,source,target/release/quartet-admission-pack}
    done
    printf '%s\n' relation-build-v1/*.log relation-build-v1/{SOURCES.sha256,ptx.txt,bridge-vec-decode,relation-device,source,scoring} \
        relation-build-v1/{bridge-target/release/quartet-clause-relation,target/release/uor-chat} \
        relation-build-v1/target/debug/deps/uor_r4_integer-5a3102ddf1c15fac \
        relation-replay-build-v1/{crates,docs,relation-replay-device,target/release/clause-replay} \
        relation-replay-build-v1/*.{sha256,version,log,txt,sass} \
        tokenizer-check-v2/{package,lock.log,test.log,sources.sha256,target/debug/deps/uor_r4_tokenizer-e5933ebd55c488f3}
} | LC_ALL=C sort -u > "$metadata/archive.paths"

# Only artifact prefix bytes, hashes, recipes, tests and compact measured receipts go to the private packet.
printf '%s\n' authority/{ORDER.md,FIT.md,PRE-RUN.md,DISPATCH.md} "$key/models.tsv" "$key/archive.paths" "$key/measured.paths" \
    panel/{quartets.json,window-identity.txt,rejected-control.txt} readback-v1/{portable.json,summary.json} \
    ordinary-comparison-v1/{dev,regress}/summary.json ordinary-parity-v1/summary.json ordinary-costs-v1/costs.json \
    ordinary-trace-scores-v1/{capped,uncapped}-summary.json relation-compact-v1/{ordinary-metrics.json,ordinary-quartets.json,score-parity-matched.json,score-parity-displaced.json} \
    relation-replay-v1/clause-summary.json relation-comparison-v1/{dev,regress}/summary.json \
    legacy-ordinary-v1/identical.tsv stage/{store-wick.sh,restore-wick.sh} \
    relation-build-v1/SOURCES.sha256 > "$metadata/measured.paths"

bash "$store" seal "$run" "$metadata/archive.paths" "$archive"
# Verify every archive path from the original listing against the independent destination read.
(cd "$run" && sha256sum --strict --quiet -c "$archive/files.sha256")
sha256sum "$archive/files.sha256" "$metadata/archive.paths" > "$metadata/zfs-source-verified.sha256"
bash "$store" pack "$archive/payload" "$archive/payload/bound-inputs-v1/signed/parent.d11" \
    "$archive/payload/$key/models.tsv" "$archive/payload/$key/measured.paths" "$packet"
date -u +%FT%T.%NZ > "$metadata/complete.utc"
