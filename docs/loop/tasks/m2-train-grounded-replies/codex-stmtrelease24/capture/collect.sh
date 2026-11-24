#!/usr/bin/env bash
set -euo pipefail
umask 077
export PATH="/home/callard/.cargo/bin:$PATH"
base=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
prev="$runs/20261124-codex-preemit/capture"
program=target/release/release-successor-ordinary-capture
case "${1:?prepare|seal|capture|verify}" in
prepare)
    cd "$base"
    test ! -e DESIGN.sha256
    test ! -e statement && test ! -e release
    cp "$prev/frozen-inputs.sha256" .
    cargo build --release --locked > build.log 2>&1
    mkdir statement release
    "$program" statement statement
    "$program" release release
    ;;
seal)
    cd "$base"
    test ! -e DESIGN.sha256 && test ! -e statement/transcripts && test ! -e release/transcripts
    sha256sum -c frozen-inputs.sha256 > inputs.check
    for cohort in statement release; do
        jq -ef design.jq "$cohort/manifest.json" > "$cohort/design.json"
    done
    find "$runs" -maxdepth 4 -type f -name manifest.json ! -path "$(dirname "$base")/*" -print | sort > prior-manifests.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -c '.[]|{id,turns}' < prior-manifests.txt | jq -s . > prior-rows.json
    jq -s -r '[.[].[]|.job.value,.home.value,.foil.value,.focal.value]|map(select(type=="string"))|unique[]' \
        statement/manifest.json release/manifest.json > values.txt
    test "$(wc -l < values.txt)" = 32
    jq -r '.[].turns[]' prior-rows.json > prior-turns.txt
    if rg -F -f values.txt prior-turns.txt; then exit 1; else test "$?" = 1; fi
    readarray -t tools < <(awk '{print $2}' frozen-inputs.sha256)
    jq -Rn '[inputs|{id:.,cohort:"positive",turns:[.,.]}]' < values.txt > values-input.json
    "${tools[4]}" "${tools[2]}" "${tools[3]}" values-input.json > train-values.json
    jq -e '.turn_occurrences | length==32 and all(.[]; .bare==0 and .leading_space==0)' train-values.json > training-values.check
    for cohort in statement release; do
        jq 'map(.cohort="positive")' "$cohort/manifest.json" > "$cohort/train-input.json"
        "${tools[4]}" "${tools[2]}" "${tools[3]}" "$cohort/train-input.json" > "$cohort/train-overlap.json"
        jq -ne --slurpfile m "$cohort/manifest.json" --slurpfile p prior-rows.json --slurpfile t "$cohort/train-overlap.json" '
            ($m[0]) as $new | ($p[0]) as $old | ($t[0].turn_occurrences) as $train |
            ($old|map(.turns[]?)|map(select(type=="string"))|INDEX(.)) as $ot | ($old|INDEX(.id)) as $oi |
            {
                prior_rows:($old|length),
                prior_turns:([$old[].turns[]?]|length),
                shared_ids:([$new[].id|select($oi[.]!=null)]|unique),
                greeting:{archive:$ot["Hello."], bare:$train["Hello."].bare, leading_space:$train["Hello."].leading_space},
                full_second_turns:([$new[].turns[1]]|unique|length),
                full_second_turn_archive_hits:([$new[].turns[1]|select($ot[.]!=null)]|unique|length),
                full_second_turn_train_hits:([$new[].turns[1]|select(($train[.].bare//-1)!=0 or ($train[.].leading_space//-1)!=0)]|unique|length)
            }
            | select(.shared_ids==[] and .full_second_turn_archive_hits==0 and .full_second_turn_train_hits==0)' > "$cohort/novelty.json"
    done
    date -u +%FT%T.%3NZ > design-seal.utc
    find statement/scripts release/scripts -type f -print0 | sort -z | xargs -0 sha256sum > script-files.sha256
    sha256sum main.rs panel.rs Cargo.toml Cargo.lock collect.sh design.jq verify-pairs.jq stock.jq replay.sh \
        frozen-inputs.sha256 inputs.check prior-manifests.sha256 prior-manifests.txt \
        train-values.json training-values.check values.txt \
        {statement,release}/{manifest.json,design.json,novelty.json,train-overlap.json,expected-unlocated.json} \
        build.log design-seal.utc script-files.sha256 "$program" > DESIGN.sha256
    sha256sum -c DESIGN.sha256 script-files.sha256 frozen-inputs.sha256 > predispatch.check
    ;;
capture)
    dir=$(realpath "${2:?capture dir}")
    (cd "$base" && sha256sum --quiet -c DESIGN.sha256 script-files.sha256 frozen-inputs.sha256)
    cd "$dir"
    test ! -e transcripts
    mkdir transcripts stderr exits
    date -u +%FT%T.%3NZ > capture-start.utc
    readarray -t tools < <(awk '{print $2}' "$base/frozen-inputs.sha256")
    export BIN="${tools[0]}" ARTIFACT="${tools[1]}" TOKENIZER="${tools[2]}"
    jq -r '.[].id' manifest.json | xargs -P8 -I '{}' bash -c '
        id=$1
        "$BIN" --discrete "$ARTIFACT" --tokenizer "$TOKENIZER" --protocol 2 --max-tokens 48 \
            --script "scripts/$id.json" > "transcripts/$id.json" 2> "stderr/$id.txt"
        status=$?; echo "$status" > "exits/$id.txt"; exit "$status"' stock '{}'
    date -u +%FT%T.%3NZ > capture-end.utc
    find transcripts stderr exits -type f -print0 | sort -z | xargs -0 sha256sum > raw.sha256
    ;;
verify)
    dir=$(realpath "${2:?capture dir}")
    cd "$dir"
    test "$(rg -l '^0$' exits | wc -l)" = "$(jq length manifest.json)"
    sha256sum --quiet -c raw.sha256
    "$base/$program" verify .
    jq -ef "$base/verify-pairs.jq" --slurpfile b blind.json --slurpfile s spans.json \
        --slurpfile r roles.json --slurpfile c copy.json --slurpfile w ctrl-spans.json --slurpfile e expected-unlocated.json reference.json > paired.check
    jq -ef "$base/stock.jq" reference.json > census.json
    packets=(blind.json roles.json spans.json reference.json copy.json ctrl-spans.json paired.check census.json)
    if [[ -e pending.json ]]; then packets+=(pending.json pending-swapped.json); fi
    sha256sum "${packets[@]}" > packets.sha256
    sha256sum raw.sha256 packets.sha256 capture-start.utc capture-end.utc > CAPTURE.sha256
    sha256sum --quiet -c CAPTURE.sha256 packets.sha256 raw.sha256
    ;;
*) exit 2;;
esac
