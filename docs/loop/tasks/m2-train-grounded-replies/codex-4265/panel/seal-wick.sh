#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
prepared=$(realpath "${1:?prepared panel}")
out=$(realpath -m "${2:?new frozen panel directory}")
prior=${3:-}
test -s "$prepared/provenance/prepared.utc"
mkdir "$out"
cp -a "$prepared/." "$out/"
cd "$out"
for name in design.json targets.rs validate.jq prepare-wick.sh; do
    cmp "recipe/$name" "$recipe/$name"
done
cp "$recipe"/{raw.jq,grade.jq,summary.jq,fixtures.jq,check-grader.sh,capture-wick.sh,grade-wick.sh,seal-wick.sh,stock-wick.sh,README.md} recipe/
sha256sum --strict --quiet -c provenance/predecessor.sha256 provenance/builder.sha256 train/teacher.sha256
jq -n -e --slurpfile train train/reference.json --slurpfile held held/reference.json \
    --slurpfile role role-order/reference.json --slurpfile regress regress/reference.json \
    --slurpfile stops stops/reference.json --slurpfile prior prior/reference.json \
    -f recipe/validate.jq | cmp - design.check.json
for cohort in train held role-order regress stops prior; do
    jq -er '.[].id' "$cohort/reference.json" | cmp - "$cohort/runtime-ids.txt"
    jq -er '.[]|[.id,(.turns|@json)]|@tsv' "$cohort/reference.json" |
    while IFS=$'\t' read -r id turns; do
        jq -e --argjson turns "$turns" '
          .=={schema:"uor-r4.chat-script/1",turns:[$turns[]|{user:.}]}' \
            "$cohort/scripts/$id.json" >/dev/null
    done
done
bash recipe/check-grader.sh . grade-controls
jq -e 'length==9 and all(.[];.)' grade-controls/checks.json >/dev/null
if [[ -n $prior ]]; then
    prior=$(realpath "$prior")
    (cd "$prior" && sha256sum --strict --quiet -c freeze.sha256)
    sha256sum "$prior/freeze.sha256" > provenance/previous-seal.sha256
    for path in train held role-order regress stops prior; do
        diff -qr "$path" "$prior/$path"
        printf '%s\t%s\n' "$path" "all input files agree byte for byte"
    done > provenance/previous-inputs.check
fi
date -u +%FT%T.%NZ > freeze.utc
find . -type f ! -name freeze.sha256 -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > freeze.sha256
sha256sum --strict --quiet -c freeze.sha256
chmod -R a-w .
sha256sum freeze.sha256 train/teacher.jsonl grade-controls/checks.json
cat freeze.utc
