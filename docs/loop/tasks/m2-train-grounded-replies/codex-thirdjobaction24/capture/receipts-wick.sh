#!/usr/bin/env bash
set -euo pipefail
base=$(realpath "${1:?completed Wick capture directory}")
out=$(realpath -m "${2:?new receipts directory}")
cd "$base"
mkdir "$out"
bash check-wick.sh . > "$out/readback.check"
cp DESIGN.sha256 design-seal.utc frozen-inputs.sha256 predecessor-manifest.txt "$out/"
mkdir "$out"/{calibration,primary,replay-stock,stock-first-attempt}
cp calibration/{calibration.sha256,inputs.sha256,start.utc,end.utc} "$out/calibration/"
jq 'del(.rows)' calibration/summary.json > "$out/calibration/summary.json"
cp calibration-first-attempt/{FIRST-ATTEMPT.sha256,failure.txt} "$out/calibration/"
cp stock-first-attempt/{failure.txt,primary-run.log,DESIGN.sha256} "$out/stock-first-attempt/"
sha256sum stock-first-attempt/primary/{raw.sha256,reference.json,paired.check} > "$out/stock-first-attempt/raw.sha256"
cp primary/{CAPTURE.sha256,capture-start.utc,capture-end.utc,packets.sha256,raw.sha256,paired.check,census.json,novelty.json} "$out/primary/"
cp replay-stock/{CAPTURE.sha256,capture-start.utc,capture-end.utc,packets.sha256,raw.sha256,stock-replay.check} "$out/replay-stock/"
jq '
    .rows|sort_by(.release_action)|group_by(.release_action)|
    map({release_action:.[0].release_action,rows:length,
        expected_ids_including_eos:(map(.expected_full|length)|unique),
        job_tokens_through_period:(map(.sources.job.period-.sources.job.start+1)|unique),
        home_tokens_through_period:(map(.sources.home.period-.sources.home.start+1)|unique),
        third_periods:(map(.third_period)|unique),
        fourth_periods:(map(.fourth_period)|unique)})
' primary/reference.json > "$out/physical-lengths.json"
jq --slurpfile literal primary/manifest.json --slurpfile transcripts <(jq -s . primary/stock-transcripts.jsonl) '
    ($literal[0]|INDEX(.id)) as $manifest |
    ($transcripts[0]|INDEX(.id)) as $stock |
    .rows|group_by(.pair)|first |
    map(. as $r | {id,pair,release_action,third_period,fourth_period,
        user:$manifest[.id].turns,expected_text,expected_full,expected_full_sources,
        stock:$stock[.id].turns})
' primary/reference.json > "$out/pair-example.json"
sha256sum DESIGN.sha256 design-seal.utc frozen-inputs.sha256 prior-manifests.sha256 script-files.sha256 \
    calibration/{calibration.sha256,inputs.sha256} calibration-first-attempt/FIRST-ATTEMPT.sha256 \
    primary/{CAPTURE.sha256,manifest.json,expected-unlocated.json,train-input.json,train-overlap.json,novelty.json} \
    replay-stock/CAPTURE.sha256 train-values.json values-input.json > "$out/WICK.sha256"
(
    cd "$out"
    find . -type f ! -name RECEIPTS.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum
) > "$out/RECEIPTS.sha256"
(cd "$out" && sha256sum --quiet --strict -c RECEIPTS.sha256)
