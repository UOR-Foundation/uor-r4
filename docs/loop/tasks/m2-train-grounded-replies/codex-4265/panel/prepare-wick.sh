#!/usr/bin/env bash
set -euo pipefail
recipe=$(realpath "$(dirname "$0")")
run=$(realpath "${1:?registered Wick run root}")
out=$(realpath -m "${2:?new panel output under that run}")
case "$out" in "$run"/panel/*) ;; *) exit 2 ;; esac
test "$(findmnt -no FSTYPE --target "$run")" = zfs

archive=$(dirname "$run")/20261125-codex-repeated-value-release-archive
prior="$archive/restored/panel/frozen"
portable="$archive/portable"
builder="$run/panel/builder"
tokenizer="$portable/tokenizer.json"
model="$portable/model.d11"
stock="$portable/signed-stock"
mkdir "$out"
mkdir "$out"/{provenance,recipe,novelty}
cp "$recipe"/{design.json,targets.rs,prepare-wick.sh,validate.jq} "$out/recipe/"
cd "$out"

printf '%s  %s\n' \
    2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$model" \
    a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" \
    1a73d3a2823f54161155514841b723d4544f272876d19e06a108024801b8dce9 "$stock" \
    3ceb410ae640c4a1b7f1f5be807626f257a073e05505d24eff1411b62570a3b9 "$prior/freeze.sha256" \
    > provenance/predecessor.sha256
sha256sum --strict --quiet -c provenance/predecessor.sha256
(cd "$prior" && sha256sum --strict --quiet -c freeze.sha256)

cmp recipe/targets.rs "$builder/main.rs"
generator="$builder/target/release/post-home-ordinary-capture"
sha256sum "$generator" "$builder"/{main.rs,Cargo.toml,Cargo.lock} > provenance/builder.sha256
cp "$builder"/{Cargo.toml,Cargo.lock} recipe/
for cohort in train held role-order; do
    "$generator" "$tokenizer" recipe/design.json "$cohort" .
    jq -er '.[].id | select(test("^[0-9a-f]{64}$"))' "$cohort/reference.json" > "$cohort/runtime-ids.txt"
done
cp -a "$prior/regress" regress
cp -a "$prior/stops" stops
cp -a "$prior/fresh" prior
for cohort in regress stops prior; do
    cp "$cohort/reference.json" "provenance/$cohort-reference.json"
done
jq -n -e --slurpfile train train/reference.json --slurpfile held held/reference.json \
    --slurpfile role role-order/reference.json --slurpfile regress regress/reference.json \
    --slurpfile stops stops/reference.json --slurpfile prior prior/reference.json \
    -f recipe/validate.jq > design.check.json

# The only model call in panel preparation. Uor-chat supplies the earlier assistant turn.
jq -n '{schema:"uor-r4.chat-script/1",turns:[{user:"Hello."}]}' > provenance/greeting.script.json
greeting=(--discrete "$model" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48
    --script provenance/greeting.script.json)
"$stock" "${greeting[@]}" > provenance/greeting.plain.json 2> provenance/greeting.plain.stderr
"$stock" "${greeting[@]}" --question-reader-trace > provenance/greeting.trace.json 2> provenance/greeting.trace.stderr
cmp provenance/greeting.plain.stderr provenance/greeting.trace.stderr
cmp <(jq -S . provenance/greeting.plain.json) \
    <(jq -S 'del(.turns[].question_reader_trace)' provenance/greeting.trace.json)
jq -e '.requested_turns==1 and .completed_turns==1 and (.turns|length)==1
     and .turns[0].stop=="eos" and .turns[0].reply_ids[-1]==1
     and .turns[0].question_reader_trace.selection=="saved"
     and ([.turns[0].question_reader_trace.first[].words[22]]==.turns[0].reply_ids)' \
    provenance/greeting.trace.json >/dev/null
jq -ce --slurpfile greeting provenance/greeting.plain.json '
  $greeting[0].turns[0] as $first |
  ($first.prompt_ids+$first.reply_ids) as $history |
  ($history|length) as $base |
  .[] | if .first_prompt!=$first.prompt_ids or .turns[0]!=$first.user
    then error("greeting frame mismatch") else . end |
  .+{generated_history:$history,prompt_ids:($history+.second_suffix),
     user_start:($base+4),user_end:($base+(.second_suffix|length)-6)} |
  .frame={user_start,user_end,period:16,other_sentence_ends:[33,3]} |
  .units |= map(.+{source:($base+.source_start),period:($base+.source_period),
                 rival:($base+.rival_offset)})' train/reference.json > train/teacher.jsonl
sha256sum train/teacher.jsonl > train/teacher.sha256

# Search exact wording, full facts, and second turns against indexed historical inputs.
for cohort in train held role-order; do
    jq -r --arg group "$cohort" '.[$group] | .values[][],
      (.wordings[] | .common, (.reverse_common // empty), .endings[])' recipe/design.json |
        LC_ALL=C sort -u > "novelty/$cohort.fragments.txt"
    jq -r '.[].turns[1]' "$cohort/reference.json" | LC_ALL=C sort -u > "novelty/$cohort.second-turns.txt"
done
cat "$prior/novelty/archived-utterances.txt" > novelty/prior-utterances.txt
jq -r '.[].turns[]' {prior,regress,stops}/reference.json >> novelty/prior-utterances.txt
for left in train held role-order; do
    cat novelty/"$left".{fragments,second-turns}.txt > "novelty/$left.scan.txt"
    code=0
    rg --color=never -inF -f "novelty/$left.scan.txt" novelty/prior-utterances.txt \
        > "novelty/$left.prior-hits.txt" || code=$?
    test "$code" -eq 1
done
for pair in "train held" "train role-order" "held role-order"; do
    read -r left right <<< "$pair"
    LC_ALL=C comm -12 <(LC_ALL=C sort "novelty/$left.scan.txt") \
        <(LC_ALL=C sort "novelty/$right.scan.txt") > "novelty/$left.$right.overlap.txt"
    test ! -s "novelty/$left.$right.overlap.txt"
done

# Read-only exact token scans against the parent's pinned training stream and artifact.
mapfile -t fixed < <(sed 's/.*  //' "$prior/fixed.sha256")
sha256sum --strict --quiet -c <(sed -n '4,5p' "$prior/fixed.sha256")
cp "$prior/recipe/artifact-novelty.pl" recipe/
for cohort in held role-order; do
    jq -Rs --arg cohort "$cohort-fragments" '
       split("\n")|map(select(length>0)|{id:.,cohort:$cohort,turns:[.,.]})' \
       "novelty/$cohort.fragments.txt" > "novelty/$cohort.fragments.json"
done
jq -s 'add' held/reference.json role-order/reference.json novelty/*.fragments.json > novelty/parent-train-scan.input.json
"${fixed[4]}" "$tokenizer" "${fixed[3]}" novelty/parent-train-scan.input.json > novelty/parent-train-scan.json
jq -e '.new_full_utterances_per_row_first_then_second |
  .held[1]==256 and .["role-order"][1]==128 and
  all(.["held-fragments"][], .["role-order-fragments"][]; .>0)' \
    novelty/parent-train-scan.json > novelty/parent-train.check
jq -sr 'add | map(.units[:2][])|unique_by(.value)[]|[.value,(.body[:-1]|join(","))]|@tsv' \
    held/reference.json role-order/reference.json > novelty/artifact-values.tsv
jq -r '.[] | [.turns[1],(.second_suffix[4:-6]|join(","))]|@tsv' \
    held/reference.json role-order/reference.json > novelty/artifact-prompts.tsv
cat novelty/{held,role-order}.fragments.txt > novelty/artifact-fragments.txt
perl recipe/artifact-novelty.pl "$model" novelty/artifact-values.tsv novelty/artifact-prompts.tsv \
    novelty/artifact-fragments.txt > novelty/artifact-scan.tsv
awk -F '\t' 'NF!=3 || $3!=0 {failed=1} END {exit (NR!=3 || failed)}' novelty/artifact-scan.tsv
date -u +%FT%T.%NZ > provenance/prepared.utc
