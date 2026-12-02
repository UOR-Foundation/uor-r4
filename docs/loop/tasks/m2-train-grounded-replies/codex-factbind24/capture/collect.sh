#!/usr/bin/env bash
set -euo pipefail
umask 077
export PATH="/home/callard/.cargo/bin:$PATH"
base=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
prev=$runs/20261124-codex-preemit/capture
program=$base/target/release/release-successor-ordinary-capture
case "${1:?prepare|seal|capture|verify}" in
prepare)
    cd "$base"
    cp "$prev/tool/"{Cargo.toml,Cargo.lock} .
    cp "$prev/frozen-inputs.sha256" .
    cargo build --release --locked > build.log 2>&1
    "$program" prepare .
    mkdir bridge
    "$program" bridge bridge
    ;;
seal)
    cd "$base"
    test ! -e DESIGN.sha256 && test ! -e transcripts
    sha256sum -c frozen-inputs.sha256 > inputs.check
    sha256sum "$prev/"{CAPTURE.sha256,SEAL-ROOTS.sha256,tool/Cargo.toml,tool/Cargo.lock} > predecessor.sha256
    for target in . bridge; do jq -ef design.jq "$target/manifest.json" > "$target/design.json"; done
    find "$runs" -maxdepth 4 -type f -name manifest.json ! -path "$(dirname "$base")/*" -print | sort > prior-manifests.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -c '.[]|{id,turns}' < prior-manifests.txt | jq -s . > prior-rows.json
    jq -r '[.[]|.job_value,.home_value,.foil_value]|map(select(type=="string"))|unique[]' manifest.json > values.txt
    jq -r '.[].turns[]' prior-rows.json > prior-turns.txt
    if rg -F -f values.txt prior-turns.txt;then exit 1;else test "$?" = 1;fi
    readarray -t tools < <(awk '{print $2}' frozen-inputs.sha256)
    jq -Rn '[inputs|{id:.,cohort:"positive",turns:[.,.]}]' < values.txt > values-input.json
    "${tools[4]}" "${tools[2]}" "${tools[3]}" values-input.json > train-values.json
    jq -e '.turn_occurrences|length==12 and all(.[];.bare==0 and .leading_space==0)' train-values.json > training-values.check
    for target in . bridge; do
      jq 'map(.cohort="positive")' "$target/manifest.json" > "$target/train-input.json"
      "${tools[4]}" "${tools[2]}" "${tools[3]}" "$target/train-input.json" > "$target/train-overlap.json"
      jq -ne --slurpfile m "$target/manifest.json" --slurpfile p prior-rows.json --slurpfile t "$target/train-overlap.json" '
        ($m[0]) as $new | ($p[0]) as $old | ($t[0].turn_occurrences) as $train |
        ($old|map(.turns[]?)|map(select(type=="string"))|INDEX(.)) as $ot | ($old|INDEX(.id)) as $oi |
        ([ $new[].turns[] ]|unique) as $turns |
        {prior_rows:($old|length),prior_turns:([$old[].turns[]?]|length),shared_ids:([$new[].id|select($oi[.]!=null)]|unique),
         turns:[$turns[] as $v|{text:$v,archive:($ot[$v]!=null),bare:$train[$v].bare,leading_space:$train[$v].leading_space}],
         fresh_values_without_prior_substrings:12}
        | select(.shared_ids==[] and all(.turns[];(.bare|type)=="number" and (.leading_space|type)=="number"))' > "$target/novelty.json"
    done
    date -u +%FT%T.%3NZ > design-seal.utc
    find scripts bridge/scripts -type f -print0|sort -z|xargs -0 sha256sum > script-files.sha256
    sha256sum main.rs panel.rs Cargo.toml Cargo.lock collect.sh design.jq census.jq bridge-trigger.jq verify-pairs.jq \
      frozen-inputs.sha256 inputs.check predecessor.sha256 prior-manifests.sha256 prior-manifests.txt \
      train-values.json training-values.check manifest.json bridge/manifest.json design.json bridge/design.json \
      novelty.json bridge/novelty.json train-overlap.json bridge/train-overlap.json build.log design-seal.utc script-files.sha256 "$program" > DESIGN.sha256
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
      "$BIN" --discrete "$ARTIFACT" --tokenizer "$TOKENIZER" --protocol 2 --max-tokens 48 --script "scripts/$id.json" > "transcripts/$id.json" 2> "stderr/$id.txt"
      status=$?; echo "$status" > "exits/$id.txt"; exit "$status"' stock '{}'
    date -u +%FT%T.%3NZ > capture-end.utc
    find transcripts stderr exits -type f -print0|sort -z|xargs -0 sha256sum > raw.sha256
    ;;
verify)
    dir=$(realpath "${2:?capture dir}");cd "$dir"
    test "$(rg -l '^0$' exits|wc -l)" = 128
    sha256sum --quiet -c raw.sha256
    "$program" verify .
    jq -ef "$base/verify-pairs.jq" --slurpfile b blind.json --slurpfile s spans.json --slurpfile roles roles.json reference.json > paired.check
    jq -ef "$base/census.jq" reference.json > census.json
    jq -f "$base/bridge-trigger.jq" reference.json > bridge-trigger.json
    sha256sum blind.json roles.json spans.json reference.json census.json paired.check bridge-trigger.json > packets.sha256
    sha256sum raw.sha256 packets.sha256 capture-start.utc capture-end.utc > CAPTURE.sha256
    sha256sum --quiet -c CAPTURE.sha256 packets.sha256 raw.sha256
    ;;
*) exit 2;;
esac
