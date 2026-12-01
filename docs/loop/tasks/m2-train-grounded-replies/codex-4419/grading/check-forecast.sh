#!/usr/bin/env bash
# Match predeclared no-address cases to the qualified grade at their exact keys.
set -euo pipefail
umask 077
[[ $# == 2 && $2 =~ ^[0-9a-f]{64}$ ]]
script=$(realpath "$0")
grade=$(realpath "$1")
runs=/mnt/plexpool/uor-r4-corpus/runs
forecast=$runs/codex-4419-invariance-predictions.rADb5qIn
forecast_seal=a266f09d4da6e80c4046bdcfcc3e05f477f8c01ae27e3109e3f93aa6336e692f
stage=$(mktemp -d "$runs/codex-4419-invariance-readback.XXXXXXXX")
printf '%s\n' "$stage"
cd "$stage"
cp -- "$script" check-forecast.sh
verify() {
    (
        cd "$1"
        printf '%s  members.sha256\n' "$2" | sha256sum -c --strict --status -
        sha256sum -c --strict --status members.sha256
        awk -v name="$3" 'substr($0,67)==name {n++} END {exit n!=1}' members.sha256
    )
    printf '%s  %s/members.sha256\n' "$2" "$1"
}
{
    verify "$forecast" "$forecast_seal" expected.private.jsonl
    verify "$grade" "$2" results/case-contrasts.private.jsonl
} > input-manifests.sha256
jq -cS -s '
    def key: [.seed,.train,.id];
    if length!=18 or (unique_by(key)|length)!=18 then error("expected 18 unique forecast keys") else . end |
    sort_by(key)[] |
    {seed,train,id,route,emitted_ids:.expected_cross_emitted_ids,stop:.expected_cross_stop,
     first_wrong:.expected_cross_first_difference}' "$forecast/expected.private.jsonl" > expected.private.jsonl
jq -cS -s '
    def key: [.seed,.train,.id];
    def row($train;$route;$cross): {seed,train:$train,id,route:$route,
        emitted_ids:$cross.emitted_ids,stop:$cross.stop,first_wrong:$cross.first_wrong};
    [ .[] | .effects as $e |
        row("masked";$e.runtime_at_masked_weights.route;$e.runtime_at_masked_weights.exposed),
        row("exposed";$e.runtime_at_exposed_weights.route;$e.runtime_at_exposed_weights.masked)
    ] | map(select(.route.kind=="no_source" or .route.kind=="inconclusive")) |
    if length!=18 or (unique_by(key)|length)!=18 then error("expected 18 unique observed no-address crossed keys") else . end |
    sort_by(key)[]' "$grade/results/case-contrasts.private.jsonl" > observed.private.jsonl
cmp --silent expected.private.jsonl observed.private.jsonl
jq -cn '{"schema":"uor-r4.4419-invariance-forecast-readback/1","predicted":18,"observed":18,
    "unique_seed_train_and_prompt":true,"route_original_ids_stop_and_first_wrong_byte_equal":true}' > summary.json
sha256sum check-forecast.sh expected.private.jsonl observed.private.jsonl input-manifests.sha256 summary.json > members.sha256
sha256sum -c --strict --status members.sha256
cat summary.json
sha256sum members.sha256
