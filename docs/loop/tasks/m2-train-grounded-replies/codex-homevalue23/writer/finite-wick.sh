#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built home-value writer}")
prior=$(realpath "${2:?sealed home-live writer}")
recipe=$(realpath "$(dirname "$0")")
historical=$(dirname "$prior")
binary=$writer/target/release/direct-retry-writer
previous=$prior/target/release/direct-retry-writer
compact=$prior/finite/input.json
archive=$historical/capture/home-writer-input.json
recount=$historical/recount/auth.jsonl

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$historical/capture" && sha256sum -c --quiet INPUT.sha256)
(cd "$historical/recount" && printf '%s  auth.jsonl\n' \
    d2d1f71a600a1f1cc463005fa42d45fab3c10b17d9d332fa220d0e6ad0399435 | sha256sum -c --quiet)
artifact=$(awk 'NR==3 {print $2}' "$prior/finite/inputs.sha256")
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$binary" "$previous" "$artifact" "$compact" "$archive" "$recount" > inputs.sha256
sha256sum -c --quiet inputs.sha256

jq -e -s '
    def tag($class): {id, class:$class, order, retry};
    ([.[] | select(.stop=="home" and (.passes[-1].physical | not)) | tag("residual")]) as $failures |
    ([.[] | select(.stop=="home" and (.retry|not) and .passes[-1].physical) | tag("physical_home")] |
        group_by(.order) | map(sort_by(.id)[:9]) | add) as $home |
    ([.[] | select(.retry) | tag("retry_" + .stop)]) as $retry |
    ([.[] | select(.stop=="stop" and (.retry|not)) | tag("stop")] | sort_by(.id)[:6]) as $stops |
    $failures+$home+$retry+$stops |
    if length==120 and ($failures|length)==72 and ($retry|length)==24 then .
    else error("unexpected historical control census") end
' "$recount" > historical-selection.json
jq -e -s --slurpfile selection historical-selection.json '
    .[0] as $compact | .[1] as $archived |
    ($selection[0] | map({key:.id,value:true}) | from_entries) as $selected |
    [$archived.rows[] | select($selected[.id])] as $rows |
    if ($rows|length)==120 and ($compact.rows|length)==18 then
        $compact | .rows += $rows |
        if ([.rows[].id]|unique|length) == (.rows|length) then .
        else error("duplicate historical control") end
    else error("missing archived control") end
' "$compact" "$archive" > input.json

run_arm() {
    local label=$1 executable=$2 policy=$3
    "$executable" "$artifact" "$policy" both input.json > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run_arm predecessor "$previous" pending-home-live-auth
run_arm baseline "$binary" pending-home-live-auth
cmp predecessor.json baseline.json > baseline-parity.check
run_arm auth "$binary" pending-home-value-auth
run_arm wrong "$binary" pending-home-value-wrong

printf '{}\n' > forbidden-sidecar.jsonl
jq '.rows[0].home_value_source=27' input.json > forbidden-field.json
for arm in pending-home-value-auth pending-home-value-wrong; do
    if "$binary" "$artifact" "$arm" both input.json forbidden-sidecar.jsonl \
        > "$arm.sidecar.stdout" 2> "$arm.sidecar.stderr"; then
        printf 'value-entry arm accepted a sidecar: %s\n' "$arm" >&2
        exit 1
    fi
    if "$binary" "$artifact" "$arm" both forbidden-field.json \
        > "$arm.field.stdout" 2> "$arm.field.stderr"; then
        printf 'value-entry arm accepted a supplied source: %s\n' "$arm" >&2
        exit 1
    fi
    test ! -s "$arm.sidecar.stdout"
    test ! -s "$arm.field.stdout"
    test -s "$arm.sidecar.stderr"
    test -s "$arm.field.stderr"
done

jq -e -s --slurpfile selection historical-selection.json -f "$recipe/verify-finite.jq" \
    baseline.json auth.json wrong.json > finite-check.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
