#!/usr/bin/env bash
set -euo pipefail
umask 077
base=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
prior="$runs/20261124-codex-jobopener"
archived="$prior/capture/primary"
program="$base/target/release/post-home-ordinary-capture"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
mkdir "$base/calibration"
cd "$base/calibration"
(cd "$archived" && sha256sum --strict -c CAPTURE.sha256 packets.sha256 raw.sha256) > archived.check
sha256sum --strict -c "$prior/grade/dispatch-inputs.sha256" > writer.check
sha256sum --strict -c "$prior/capture/frozen-inputs.sha256" > frozen.check
readarray -t fixed < <(awk '{print $2}' "$prior/capture/frozen-inputs.sha256")
jq --slurpfile label "$base/successor-label.json" 'map(
    .context += (" " + $label[0]) |
    .turns[1] = (.context + " " + .instruction + " " + .question))' "$archived/manifest.json" > manifest.json
cp "$archived/expected-unlocated.json" .
mkdir scripts transcripts stderr exits
jq -rc '.[] | [.id,({schema:"uor-r4.chat-script/1",turns:[.turns[]|{user:.}]}|tojson)] | @tsv' manifest.json |
while IFS=$'\t' read -r id script; do
    printf '%s\n' "$script" > "scripts/$id.json"
done
export BIN="${fixed[0]}" ARTIFACT="${fixed[1]}" TOKENIZER="${fixed[2]}"
date -u +%FT%T.%3NZ > capture-start.utc
jq -r '.[].id' manifest.json | xargs -P8 -I '{}' bash -c '
    "$BIN" --discrete "$ARTIFACT" --tokenizer "$TOKENIZER" --protocol 2 --max-tokens 48 \
        --script "scripts/$1.json" > "transcripts/$1.json" 2> "stderr/$1.txt"
    echo "$?" > "exits/$1.txt"
' stock '{}'
date -u +%FT%T.%3NZ > capture-end.utc
find transcripts stderr exits -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > raw.sha256
bash "$base/collect.sh" verify .
"$prior/writer/target/release/statement-release" "$ARTIFACT" job-authenticated \
    blind.json spans.json first-home.json pending.json rival.json > prior-authenticated.json 2> prior-authenticated.stderr
jq -enf "$base/calibration.jq" --slurpfile raw prior-authenticated.json --slurpfile ref reference.json \
    --slurpfile archived "$archived/reference.json" --slurpfile rivals successor-reference.json > rows.json
jq 'group_by(.pending)|map({pending:.[0].pending,attempted:length,
    passes:map(select(.valid))|length, failures:map(select(.valid|not)),
    successor_token_ids:map(.rival_after_job)|unique,
    replies:group_by(.terminal)|map({terminal:.[0].terminal,count:length})})' rows.json > summary.json
find scripts -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > scripts.sha256
sha256sum archived.check writer.check frozen.check CAPTURE.sha256 scripts.sha256 manifest.json expected-unlocated.json \
    prior-authenticated.json prior-authenticated.stderr rows.json summary.json > calibration.sha256
cat summary.json
jq -e 'length==64 and all(.[];.valid)' rows.json > calibrated.check
