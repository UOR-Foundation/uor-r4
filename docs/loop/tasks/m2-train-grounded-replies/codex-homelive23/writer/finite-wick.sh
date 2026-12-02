#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built home-live writer}")
prior=$(realpath "${2:?sealed release-handoff writer}")
recipe=$(realpath "$(dirname "$0")")
historical=$(dirname "$prior")
binary=$writer/target/release/direct-retry-writer
previous=$prior/target/release/direct-retry-writer
compact=$prior/finite/input.json
archive=$historical/capture/home-writer-input.json
probes=$recipe/historical-probes.json

(cd "$prior/finite" && sha256sum -c --quiet inputs.sha256 finite.sha256)
(cd "$historical/capture" && sha256sum -c --quiet <(awk '$2 == "home-writer-input.json"' INPUT.sha256))
artifact=$(awk 'NR==2 {print $2}' "$prior/finite/inputs.sha256")
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$binary" "$previous" "$artifact" "$compact" "$archive" "$probes" > inputs.sha256

jq -e -s --slurpfile probes "$probes" '
  .[0] as $compact | .[1] as $archived | ($probes[0] | [.[]]) as $ids |
  [$archived.rows[] | select(.id as $id | $ids | index($id))] as $rows |
  if ($rows|length)==4 then $compact | .rows += $rows
  else error("missing old archived control") end
' "$compact" "$archive" > input.json

run_arm() {
    local label=$1 executable=$2 policy=$3
    "$executable" "$artifact" "$policy" both input.json > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run_arm predecessor "$previous" pending-release-handoff
run_arm handoff "$binary" pending-release-handoff
cmp predecessor.json handoff.json > baseline-parity.check
run_arm auth "$binary" pending-home-live-auth
run_arm wrong "$binary" pending-home-live-wrong

printf '{}\n' > forbidden-sidecar.jsonl
jq '.rows[0].home_live_source=27' input.json > forbidden-field.json
for arm in pending-home-live-auth pending-home-live-wrong; do
    if "$binary" "$artifact" "$arm" both input.json forbidden-sidecar.jsonl \
        > "$arm.sidecar.stdout" 2> "$arm.sidecar.stderr"; then
        printf 'home-live arm accepted a sidecar: %s\n' "$arm" >&2
        exit 1
    fi
    if "$binary" "$artifact" "$arm" both forbidden-field.json \
        > "$arm.field.stdout" 2> "$arm.field.stderr"; then
        printf 'home-live arm accepted a supplied source: %s\n' "$arm" >&2
        exit 1
    fi
    test ! -s "$arm.sidecar.stdout"
    test ! -s "$arm.field.stdout"
    test -s "$arm.sidecar.stderr"
    test -s "$arm.field.stderr"
done

jq -e -s --slurpfile probes "$probes" -f "$recipe/verify-finite.jq" \
    handoff.json auth.json wrong.json > finite-check.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
