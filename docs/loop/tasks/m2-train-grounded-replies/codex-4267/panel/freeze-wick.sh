#!/usr/bin/env bash
set -euo pipefail

recipe=$(realpath "$(dirname "$0")")
panel=$(realpath "${1:?Wick panel root}")
train=$(realpath "${2:?prepared TRAIN split}")
held=$(realpath "${3:?prepared held split}")
novelty=$(realpath "${4:?completed novelty directory}")
out=$(realpath -m "${5:?new sealed panel directory}")
previous="$(dirname "$(dirname "$panel")")/20261125-codex-learned-role-action/panel/frozen-v2"
case "$out" in "$panel"/*) ;; *) exit 2 ;; esac
test "$(findmnt -no FSTYPE --target "$panel")" = zfs
(cd "$train" && sha256sum --strict --quiet -c split.sha256 train/teacher.sha256)
(cd "$held" && sha256sum --strict --quiet -c split.sha256)
(cd "$novelty" && sha256sum --strict --quiet -c novelty.sha256)
(cd "$previous" && sha256sum --strict --quiet -c freeze.sha256)

mkdir "$out"
cd "$out"
mkdir recipe provenance
cp "$recipe"/{README.md,targets.rs,train-design.json,held-design.json,prepare-split-wick.sh,validate.jq,novelty-wick.sh,raw.jq,grade.jq,summary.jq,compare.jq,check-grader.sh,fixtures.jq,capture-wick.sh,grade-wick.sh,compare-wick.sh,freeze-wick.sh} recipe/
cp "$panel/builder"/{Cargo.toml,Cargo.lock} recipe/
cp -a "$train" train-v1
cp -a "$held/held" held
cp -a "$previous"/{regress,stops} .
cp "$held/split.sha256" provenance/held-prepared.sha256
cp "$held/provenance"/{input.sha256,builder.sha256,prepared.utc} provenance/
cp -a "$novelty" novelty
for cohort in held regress stops; do
    jq -er '.[].id' "$cohort/reference.json" | cmp - "$cohort/runtime-ids.txt"
    jq -ne --slurpfile actual <(
      while IFS= read -r id; do
        jq -ce --arg id "$id" '{id:$id,script:.}' "$cohort/scripts/$id.json"
      done < "$cohort/runtime-ids.txt"
      ) --slurpfile expected "$cohort/reference.json" '
      $actual==[$expected[0][] | {id,script:{schema:"uor-r4.chat-script/1",turns:[.turns[]|{user:.}]}}]' \
      > "provenance/$cohort-scripts.check"
done
jq -ne --slurpfile train train-v1/train/reference.json --slurpfile held held/reference.json \
    --slurpfile regress regress/reference.json --slurpfile stops stops/reference.json \
    -f recipe/validate.jq > design.json
sha256sum "$previous/freeze.sha256" "$train/split.sha256" "$held/split.sha256" "$novelty/novelty.sha256" \
    > provenance/sources.sha256
bash recipe/check-grader.sh . grade-controls
jq -e 'length==9 and all(.[];.)' grade-controls/checks.json >/dev/null
jq -e 'length==9 and all(.[];.)' grade-controls/routing-checks.json >/dev/null
date -u +%FT%T.%NZ > freeze.utc
find . -type f ! -name freeze.sha256 -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > freeze.sha256
sha256sum --strict --quiet -c freeze.sha256
chmod -R a-w .
sha256sum freeze.sha256 train-v1/train/teacher.jsonl design.json \
    grade-controls/checks.json grade-controls/routing-checks.json
cat freeze.utc
