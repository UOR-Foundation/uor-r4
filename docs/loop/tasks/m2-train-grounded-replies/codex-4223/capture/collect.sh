#!/usr/bin/env bash
# Preserve a pre-capture recipe, immutable raw observations and independent stock readback.
set -euo pipefail
umask 077
cd "$(dirname "$0")"
export PATH="/home/callard/.cargo/bin:$PATH"

run_root=/mnt/plexpool/uor-r4-corpus/runs
prior=$run_root/20261123-codex-homelocate/capture
pieces=$run_root/20261122-codex-negator-action/audit/token-pieces.json
pieces_hash=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
program=owned-capture-target/release/release-successor-ordinary-capture

case "${1:?usage: collect.sh prepare|seal|collect|readback}" in
prepare)
    test ! -e manifest.json
    cp "$prior/tool/"{Cargo.toml,Cargo.lock} tool/
    CARGO_TARGET_DIR="$PWD/owned-capture-target" cargo build --locked --release --manifest-path tool/Cargo.toml > build.log 2>&1
    "$program" "$PWD" prepare > prepare.log 2>&1
    ;;
seal)
    test ! -e BLIND.sha256
    test ! -e transcripts
    (cd "$prior" && sha256sum -c SEAL-ROOTS.sha256 CAPTURE.sha256 BLIND.sha256 STOCK.sha256 \
        INPUT.sha256 REFERENCES.sha256 WITNESSES.sha256) > predecessor-readback.txt
    sha256sum "$prior/"{SEAL-ROOTS.sha256,CAPTURE.sha256,manifest.json,tool/Cargo.toml,tool/Cargo.lock,tool/main.rs,tool/verify.rs} > predecessor.sha256
    cp "$prior/frozen-inputs.sha256" .
    printf '%s  %s\n' "$pieces_hash" "$pieces" > token-pieces.sha256
    sha256sum -c frozen-inputs.sha256 token-pieces.sha256 > frozen-inputs-check.txt
    jq -ef design.jq manifest.json > design.json

    find "$run_root"/202611{21,22,23}-codex-* -maxdepth 3 -name manifest.json -type f \
        ! -path "$(dirname "$PWD")/*" -print | sort > prior-manifests.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -sc 'map([.[]? | objects | {id,turns,job_value,home_value,foil_value,value}]) | add' \
        < prior-manifests.txt > prior-rows.json
    jq -e --slurpfile old prior-rows.json '
      def common($new;$old):
        ($old|map(select(type=="string"))|INDEX(.)) as $seen
        | [$new | map(select(type=="string")) | unique[] as $item | select($seen|has($item)) | $item];
      {rows:length, prior_rows:($old[0]|length),
       common_values:common([.[]|.job_value,.home_value,.foil_value];[$old[0][]|.job_value,.home_value,.foil_value,.value]),
       common_full_turns:common([.[]|.turns[]];[$old[0][]|.turns[]?]),
       common_ids:common([.[].id];[$old[0][].id])}
      | if .common_values==[] and .common_full_turns==[] and .common_ids==[] then .
        else error("prior capture overlap "+tojson) end
    ' manifest.json > prior-overlap.json

    readarray -t inputs < <(awk '{print $2}' frozen-inputs.sha256)
    jq 'map(.cohort=(if .conditions.positive then "positive" else "negative" end))' manifest.json > train-input.json
    jq '[([.[]|.job_value,.home_value,.foil_value]|map(select(type=="string"))|unique)[]|
        {id:.,cohort:"fresh_value",turns:[.,.]}]' manifest.json > train-value-input.json
    for suffix in "" -value; do
        "${inputs[4]}" "${inputs[2]}" "${inputs[3]}" "train$suffix-input.json" > "train$suffix-overlap.json"
    done
    jq -e '.turn_occurrences | all(.[]; .bare==0 and .leading_space==0)' \
        train-overlap.json train-value-overlap.json > training-novelty.check
    test "$(rg -cx true training-novelty.check)" = 2

    date -u +%FT%T.%3NZ > blind-seal.utc
    find scripts tool -type f -print0 | sort -z | xargs -0 sha256sum > BLIND.sha256
    sha256sum collect.sh design.jq manifest.json reference-final.json design.json \
        prior-overlap.json prior-manifests.sha256 predecessor.sha256 predecessor-readback.txt \
        frozen-inputs.sha256 token-pieces.sha256 frozen-inputs-check.txt train-overlap.json train-value-overlap.json \
        training-novelty.check build.log prepare.log blind-seal.utc "$program" >> BLIND.sha256
    sha256sum -c BLIND.sha256 frozen-inputs.sha256 token-pieces.sha256 predecessor.sha256 prior-manifests.sha256 > blind-readback.txt
    ;;
collect)
    test ! -e transcripts
    sha256sum -c BLIND.sha256 frozen-inputs.sha256 token-pieces.sha256 > sealed-dispatch.check
    date -u +%FT%T.%3NZ > capture-start.utc
    "$program" "$PWD" capture > capture.stdout 2> exits.txt
    date -u +%FT%T.%3NZ > capture-end.utc
    find transcripts stderr -type f -print0 | sort -z | xargs -0 sha256sum > STOCK.sha256
    sha256sum exits.txt capture.stdout capture-start.utc capture-end.utc sealed-dispatch.check >> STOCK.sha256
    sha256sum -c BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 > raw-readback.txt
    test "$(rg -c '^[0-9a-f]{64} exit status: 0$' exits.txt)" = 224
    "$program" "$PWD" verify > verify.stdout 2> verify.stderr
    ;;
readback)
    test ! -e CAPTURE.sha256
    jq -e 'keys==["home_form","job_form","rows"] and .home_form==1553 and .job_form==1223' \
        home-writer-input.json blind-writer-input.json blind-negative-input.json > strict.check
    jq -e '(.rows|length)==200 and all(.rows[];
        keys==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"])' \
        home-writer-input.json >> strict.check
    jq -e '(.rows|length)==200 and all(.rows[];
        keys==["id","job_entry_start","ordinary_reply","prompt","role"])' blind-writer-input.json >> strict.check
    jq -e '(.rows|length)==24 and all(.rows[];
        keys==["id","job_entry_start","ordinary_reply","prompt","role"])' blind-negative-input.json >> strict.check
    diff -q <(jq -c 'del(.rows[].home_entry_start)' home-writer-input.json) <(jq -c . blind-writer-input.json) >> strict.check
    jq -e '[.[]|select(.positive)|{key:[.assertion,.frozen_supplied_admissible]}]
        | group_by(.key)|map({assertion:.[0].key[0],admissible:.[0].key[1],rows:length})' \
        conditions.json > frozen-supplied-admission.json
    jq -nce --slurpfile packet home-writer-input.json --slurpfile neg blind-negative-input.json \
      --slurpfile refs reference-with-history.json --slurpfile neg_refs negative-reference-with-history.json '
      def exact($rows;$gold):
       ($gold|INDEX(.id)) as $lookup
       | {rows:($rows|length),
          exact_through_eos:([$rows[]|select(.ordinary_reply==$lookup[.id].gold)]|length),
          eos:([$rows[]|select(.ordinary_reply[-1]==1)]|length),
          cap:([$rows[]|select(.ordinary_reply[-1]!=1)]|length),
          authentic_history_blocks:($gold|map(.first_prompt)|unique|length),
          distinct_first_assistant:($gold|map(.first_reply)|unique|length)};
      {positive:exact($packet[0].rows;$refs[0]),negative_stock:exact($neg[0].rows;$neg_refs[0])}
    ' > stock-recount.json

    sha256sum blind-writer-input.json home-writer-input.json blind-negative-input.json > INPUT.sha256
    sha256sum conditions.json source-spans.json reference-with-history.json negative-reference-with-history.json \
        matched-pairs.jsonl frozen-supplied-admission.json stock-recount.json > REFERENCES.sha256
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 frozen-inputs.sha256 predecessor.sha256 \
        design.json strict.check verify.stdout verify.stderr blind-seal.utc capture-start.utc capture-end.utc \
        > CAPTURE.sha256
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 CAPTURE.sha256 > SEAL-ROOTS.sha256
    sha256sum -c SEAL-ROOTS.sha256 CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 \
        token-pieces.sha256 > capture-readback.txt
    chmod -R a-w .
    ;;
*)
    exit 2
    ;;
esac
