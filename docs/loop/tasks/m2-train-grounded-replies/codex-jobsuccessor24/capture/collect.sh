#!/usr/bin/env bash
set -euo pipefail
umask 077
export PATH="/home/callard/.cargo/bin:$PATH"
base=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
prior="$runs/20261124-codex-jobopener/capture"
program=target/release/post-home-ordinary-capture
case "${1:?prepare|seal|capture|verify}" in
prepare)
    cd "$base"
    test ! -e DESIGN.sha256 && test ! -e primary
    cargo build --release --locked > build.log 2>&1
    mkdir primary
    "$program" prepare primary .
    ;;
seal)
    cd "$base"
    test ! -e DESIGN.sha256 && test ! -e primary/transcripts
    cp "$prior/frozen-inputs.sha256" .
    sha256sum -c frozen-inputs.sha256 > inputs.check
    (cd calibration && sha256sum --strict -c calibration.sha256 CAPTURE.sha256 raw.sha256 packets.sha256 scripts.sha256) > calibration.check
    jq -e 'length==64 and all(.[];.valid)' calibration/rows.json | cmp - calibration/calibrated.check
    find "$runs" -maxdepth 6 \( -path "$(dirname "$base")" -o -name .git -o -name source \
        -o -name 'target*' -o -name '*-target' -o -name cargo-home \) -prune \
        -o -type f -name manifest.json -print | LC_ALL=C sort > prior-manifests.txt
    rg -Fx "$prior/primary/manifest.json" prior-manifests.txt > predecessor-manifest.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -c 'if type=="array" then .[]|{id,turns} else empty end' < prior-manifests.txt | jq -s . > prior-rows.json
    sha256sum --quiet -c prior-manifests.sha256
    jq -r '.[].turns[]?|strings' prior-rows.json > prior-turns.txt
    jq -r '.[][]' values.json | LC_ALL=C sort -u > values.txt
    test "$(wc -l < values.txt)" = 16
    if rg -iF -f values.txt prior-turns.txt; then exit 1; else test "$?" = 1; fi
    readarray -t fixed < <(awk '{print $2}' frozen-inputs.sha256)
    jq -Rn '[inputs|{id:.,cohort:"positive",turns:[.,.]}]' < values.txt > values-input.json
    "${fixed[4]}" "${fixed[2]}" "${fixed[3]}" values-input.json > train-values.json
    jq -e '.turn_occurrences | length==16 and all(.[]; .bare==0 and .leading_space==0)' train-values.json > training-values.check
    jq 'map(.cohort="positive")' primary/manifest.json > primary/train-input.json
    "${fixed[4]}" "${fixed[2]}" "${fixed[3]}" primary/train-input.json > primary/train-overlap.json
    jq -ne --slurpfile m primary/manifest.json --slurpfile p prior-rows.json --slurpfile t primary/train-overlap.json --slurpfile v values.json '
        ($m[0]) as $new | ($p[0]) as $old | ($t[0].turn_occurrences) as $train |
        ($old|map(.turns[]?|strings)|INDEX(.)) as $old_turn |
        ($old|map(select(.id|type=="string"))|INDEX(.id)) as $old_id |
        {
            prior_rows:($old|length), prior_turns:([$old[].turns[]?|strings]|length),
            distinct_job_home_values:([$v[0][][]]|unique|length),
            values_prior_hits:0, values_training_hits:0,
            shared_ids:([$new[].id|select($old_id[.]!=null)]|unique),
            greeting:{archive_present:($old_turn["Hello."]!=null), bare:$train["Hello."].bare, leading_space:$train["Hello."].leading_space},
            full_second_turns:([$new[].turns[1]]|unique|length),
            full_second_turn_archive_hits:([$new[].turns[1]|select($old_turn[.]!=null)]|unique|length),
            full_second_turn_train_hits:([$new[].turns[1]|select(($train[.].bare//-1)!=0 or ($train[.].leading_space//-1)!=0)]|unique|length)
        } | select(.shared_ids==[] and .full_second_turns==64 and .full_second_turn_archive_hits==0 and .full_second_turn_train_hits==0)
    ' > primary/novelty.json
    find primary/scripts -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > script-files.sha256
    date -u +%FT%T.%3NZ > design-seal.utc
    sha256sum main.rs panel.rs Cargo.toml Cargo.lock collect.sh calibrate.sh replay.sh verify-pairs.jq stock.jq values.json requests.json decoy.json \
        frozen-inputs.sha256 inputs.check prior-manifests.sha256 prior-manifests.txt prior-rows.json prior-turns.txt \
        predecessor-manifest.txt values.txt train-values.json training-values.check calibration/calibration.sha256 \
        calibration/calibrated.check calibration.check capture.patch stage.sh predecessor.sha256 successor-label.json successor-reference.jq calibration.jq \
        primary/{manifest.json,novelty.json,train-overlap.json,expected-unlocated.json} \
        build.log design-seal.utc script-files.sha256 "$program" > DESIGN.sha256
    sha256sum -c DESIGN.sha256 script-files.sha256 frozen-inputs.sha256 > predispatch.check
    ;;
capture)
    dir=$(realpath "${2:?capture dir}")
    (cd "$base" && sha256sum --quiet --strict -c DESIGN.sha256 script-files.sha256 frozen-inputs.sha256)
    cd "$dir"
    test ! -e transcripts
    cmp "$base/primary/manifest.json" manifest.json
    cmp "$base/primary/expected-unlocated.json" expected-unlocated.json
    (cd scripts && sha256sum --quiet --strict -c <(sed 's@  primary/scripts/@  @' "$base/script-files.sha256"))
    mkdir transcripts stderr exits
    date -u +%FT%T.%3NZ > capture-start.utc
    readarray -t fixed < <(awk '{print $2}' "$base/frozen-inputs.sha256")
    export BIN="${fixed[0]}" ARTIFACT="${fixed[1]}" TOKENIZER="${fixed[2]}"
    jq -r '.[].id' manifest.json | xargs -P8 -I '{}' bash -c '
        id=$1
        "$BIN" --discrete "$ARTIFACT" --tokenizer "$TOKENIZER" --protocol 2 --max-tokens 48 \
            --script "scripts/$id.json" > "transcripts/$id.json" 2> "stderr/$id.txt"
        status=$?
        echo "$status" > "exits/$id.txt"
    ' stock '{}'
    date -u +%FT%T.%3NZ > capture-end.utc
    find transcripts stderr exits -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > raw.sha256
    ;;
verify)
    dir=$(realpath "${2:?capture dir}")
    cd "$dir"
    test "$(find exits -type f | wc -l)" = "$(jq length manifest.json)"
    test "$(find transcripts -type f | wc -l)" = "$(jq length manifest.json)"
    test "$(find stderr -type f | wc -l)" = "$(jq length manifest.json)"
    sha256sum --quiet --strict -c raw.sha256
    "$base/$program" verify .
    jq -enf "$base/successor-reference.jq" --slurpfile reference reference.json \
        --slurpfile opener opener-reference.json --slurpfile label "$base/successor-label.json" > successor-reference.json
    jq '{rows:[.rows[]|{id,rival_your_index}]}' successor-reference.json > successor-rival.json
    jq -ef "$base/verify-pairs.jq" --slurpfile b blind.json --slurpfile s spans.json \
        --slurpfile r roles.json --slurpfile c copy.json --slurpfile w ctrl-spans.json \
        --slurpfile e expected-unlocated.json --slurpfile m manifest.json --slurpfile f first-home.json \
        --slurpfile p pending.json --slurpfile x pending-swapped.json \
        --slurpfile v rival.json --slurpfile o opener-reference.json reference.json > paired.check
    jq -ef "$base/stock.jq" reference.json > census.json
    jq -r '.[] | [.id,.pending] | @tsv' manifest.json | while IFS=$'\t' read -r id pending; do
        exit_status=$(cat "exits/$id.txt")
        if test "$exit_status" = 0; then
            jq -c --arg id "$id" --arg pending "$pending" --argjson exit "$exit_status" \
                '{id:$id,pending:$pending,exit:$exit,turns:[.turns[]|{user,assistant:.reply_text,stop}]}' "transcripts/$id.json"
        else
            jq -nc --arg id "$id" --arg pending "$pending" --argjson exit "$exit_status" \
                '{id:$id,pending:$pending,exit:$exit,turns:[]}'
        fi
    done > stock-transcripts.jsonl
    sha256sum blind.json roles.json spans.json reference.json copy.json ctrl-spans.json \
        first-home.json pending.json pending-swapped.json rival.json opener-reference.json \
        successor-reference.json successor-rival.json paired.check census.json stock-transcripts.jsonl > packets.sha256
    sha256sum raw.sha256 packets.sha256 capture-start.utc capture-end.utc > CAPTURE.sha256
    sha256sum --quiet --strict -c CAPTURE.sha256 packets.sha256 raw.sha256
    ;;
*) exit 2;;
esac
