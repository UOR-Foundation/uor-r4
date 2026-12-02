#!/usr/bin/env bash
set -euo pipefail

panel=$(realpath "${1:?registered Wick panel directory}")
train=$(realpath "${2:?prepared TRAIN split directory}")
held=${3:?prepared held split directory or train-only}
splits=(train)
if [[ $held != train-only ]]; then
    held=$(realpath "$held")
    splits+=(held)
fi
out=$(realpath -m "${4:?new output directory}")
runs=$(dirname "$(dirname "$panel")")
archive="$runs/20261125-codex-repeated-value-release-archive"
prior="$archive/restored/panel/frozen"
latest="$runs/20261125-codex-learned-role-action/panel/frozen-v2"
admission="$runs/20261125-codex-instruction-admission-phase/panel/frozen"
tokenizer="$archive/portable/tokenizer.json"
model="$archive/portable/model.d11"
mkdir "$out"
cd "$out"

printf '%s  %s\n' \
    3ceb410ae640c4a1b7f1f5be807626f257a073e05505d24eff1411b62570a3b9 "$prior/freeze.sha256" \
    cb4ff04cc8997d5f5651aa3477d105bcc6043674f35182c5c971a6871d1c9d6c "$latest/freeze.sha256" \
    a35934e24a55c35b1c86039df3a1b578ff78f27771a8c24924824e929d555368 "$admission/freeze.sha256" > archives.sha256
sha256sum --strict --quiet -c archives.sha256
(cd "$prior" && sha256sum --strict --quiet -c freeze.sha256)
(cd "$latest" && sha256sum --strict --quiet -c freeze.sha256)
(cd "$admission" && sha256sum --strict --quiet -c freeze.sha256)
jq -r '.[].turns[]' "$latest"/{train,held,role-order,regress,stops,prior}/reference.json > recent-utterances.txt
jq -r '.[].turns[]' "$admission"/{train-v1/train,held}/reference.json >> recent-utterances.txt
older="$prior/novelty/archived-utterances.txt"

for split in "${splits[@]}"; do
    dir="$train"
    if [[ $split == held ]]; then dir="$held"; fi
    reference="$dir/$split/reference.json"
    jq -r '.[].turns[1]' "$reference" | LC_ALL=C sort -u > "$split.prompts.txt"
    jq -r '.[].fact_spans[].value' "$reference" | LC_ALL=C sort -u > "$split.values.txt"
    jq -r '.wordings[] | .roles[],.horizons[],.quoted[],.negated[],.fact_only,.single_role[]' \
        "$dir/provenance/design.json" | LC_ALL=C sort -u > "$split.wording.txt"
    cat "$split".{prompts,values,wording}.txt > "$split.queries.txt"
    code=0
    rg --color=never -inFi -f "$split.queries.txt" "$older" recent-utterances.txt \
        > "$split.history-literal-hits.txt" || code=$?
    test "$code" -eq 1
done
if [[ $held != train-only ]]; then
    LC_ALL=C comm -12 <(LC_ALL=C sort train.queries.txt) <(LC_ALL=C sort held.queries.txt) > split-literal-overlap.txt
    test ! -s split-literal-overlap.txt
fi

mapfile -t fixed < <(sed 's/.*  //' "$prior/fixed.sha256")
sha256sum --strict --quiet -c <(sed -n '4,5p' "$prior/fixed.sha256")
for split in "${splits[@]}"; do
    dir="$train"
    if [[ $split == held ]]; then dir="$held"; fi
    reference="$dir/$split/reference.json"
    jq -Rs --arg cohort "$split-fragments" '
       split("\n")|map(select(length>0)|{id:.,cohort:$cohort,turns:[.,.]})' \
       < <(cat "$split.values.txt" "$split.wording.txt") > "$split.fragments.json"
    jq -s 'add' "$reference" "$split.fragments.json" > "$split.parent-scan-input.json"
    "${fixed[4]}" "$tokenizer" "${fixed[3]}" "$split.parent-scan-input.json" > "$split.parent-train-scan.json"
    rows=$(wc -l < "$split.prompts.txt")
    fragments=$(jq 'length' "$split.fragments.json")
    jq -e --arg base "$split" --argjson rows "$rows" --argjson fragments "$fragments" '
      .new_full_utterances_per_row_first_then_second |
      .[$base][1]==$rows and .[$base+"-fragments"]==[$fragments,$fragments]' \
        "$split.parent-train-scan.json" > "$split.parent-train.check"
    jq -r 'map(.fact_spans[])|unique_by(.value)[]|[.value,(.body[:-1]|join(","))]|@tsv' \
        "$reference" > "$split.artifact-values.tsv"
    jq -r '.[]|[.turns[1],(.second_suffix[4:-6]|join(","))]|@tsv' \
        "$reference" > "$split.artifact-prompts.tsv"
    perl "$prior/recipe/artifact-novelty.pl" "$model" "$split.artifact-values.tsv" \
        "$split.artifact-prompts.tsv" "$split.wording.txt" > "$split.artifact-scan.tsv"
    awk -F '\t' 'NF!=3 || $3!=0 {failed=1} END {exit (NR!=3 || failed)}' "$split.artifact-scan.tsv"
done
date -u +%FT%T.%NZ > checked.utc
find . -type f ! -name novelty.sha256 -print0 |
    LC_ALL=C sort -z | xargs -0 sha256sum > novelty.sha256
sha256sum --strict --quiet -c novelty.sha256
