#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
export PATH="/home/callard/.cargo/bin:$PATH"

run_root=/mnt/plexpool/uor-r4-corpus/runs
prior=$run_root/20261123-codex-cmpowner/capture
program=owned-capture-target/release/third-period-ordinary-capture

case "${1:?usage: collect.sh prepare|seal|collect|readback}" in
prepare)
    test ! -e BLIND.sha256
    (cd "$prior" && sha256sum -c CAPTURE.sha256) > predecessor-readback.txt
    if [[ -e frozen-inputs.sha256 ]]; then
        cmp "$prior/frozen-inputs.sha256" frozen-inputs.sha256
    else
        cp "$prior/frozen-inputs.sha256" .
    fi
    sha256sum -c frozen-inputs.sha256 > frozen-inputs-check.txt
    CARGO_TARGET_DIR="$PWD/owned-capture-target" cargo build --locked --release --manifest-path tool/Cargo.toml > build.log 2>&1
    "$program" "$PWD" prepare > prepare.log 2>&1
    ;;
seal)
    test ! -e BLIND.sha256
    test ! -e transcripts
    if [[ ! -e frozen-inputs.sha256 ]]; then
        (cd "$prior" && sha256sum -c CAPTURE.sha256) > predecessor-readback.txt
        cp "$prior/frozen-inputs.sha256" .
        sha256sum -c frozen-inputs.sha256 > frozen-inputs-check.txt
    fi
    jq -ef design.jq manifest.json > design.json
    sha256sum "$prior/"{CAPTURE.sha256,BLIND.sha256,manifest.json} > predecessor.sha256
    find "$run_root"/202611{21,22,23}-codex-* -maxdepth 3 -name manifest.json -type f \
        ! -path "$run_root/20261123-codex-uniqueoperands/*" -print | sort > prior-manifests.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt > prior-rows.json
    jq -e --slurpfile old prior-rows.json '
      def common($new;$old):
        ($old|map(select(type=="string"))|INDEX(.)) as $seen
        | [$new | map(select(type=="string")) | unique[] as $item | select($seen|has($item)) | $item];
      {rows:length, prior_rows:($old[0]|length),
       common_values:common([.[]|.job_value,.home_value];[$old[0][]|.job_value,.home_value,.value]),
       common_full_turns:common([.[]|.turns[]];[$old[0][]|.turns[]?]),
       common_ids:common([.[].id];[$old[0][].id]),
       held_qualifier_overlap:common(
         [.[]|select(.conditions.carrier=="held_a" or .conditions.carrier=="held_b")|
          .conditions.clauses[]|select(.activity=="primary")|.spans.qualifier];
         [$old[0][]|.scope_text,
          (.conditions.clauses[]?|select(.activity=="primary")|.spans.clause|strings|split(", ")[0])])}
      | select(.common_values==[] and .common_full_turns==[] and .common_ids==[]
        and .held_qualifier_overlap==[])
    ' manifest.json > prior-overlap.json

    readarray -t inputs < <(awk '{print $2}' frozen-inputs.sha256)
    jq 'map(.cohort=.conditions.condition)' manifest.json > train-input.json
    jq '[ ([.[]|.job_value,.home_value]|unique)[] | {id:.,cohort:"fresh_value",turns:[.,.]} ]' \
        manifest.json > train-value-input.json
    jq '[([.[]|select(.conditions.carrier=="held_a" or .conditions.carrier=="held_b")|
        .conditions.clauses[]|select(.activity=="primary")|.spans.qualifier]|unique)[]|
        {id:.,cohort:"held_qualifier",turns:[.,.]}]' manifest.json > train-held-input.json
    for suffix in "" -value -held; do
        "${inputs[4]}" "${inputs[2]}" "${inputs[3]}" "train$suffix-input.json" > "train$suffix-overlap.json"
    done
    jq -e '.turn_occurrences | all(.[]; .bare==0 and .leading_space==0)' \
        train-overlap.json train-value-overlap.json train-held-overlap.json > training-novelty.check
    test "$(rg -cx true training-novelty.check)" = 3

    date -u +%FT%TZ > blind-seal.utc
    find scripts tool -type f -print0 | sort -z | xargs -0 sha256sum > BLIND.sha256
    sha256sum collect.sh derive-addresses.sh design.jq manifest.json reference-final.json relative-conditions.json \
        design.json prior-overlap.json prior-manifests.sha256 predecessor.sha256 predecessor-readback.txt \
        frozen-inputs.sha256 frozen-inputs-check.txt train-overlap.json train-value-overlap.json \
        train-held-overlap.json training-novelty.check build.log prepare.log blind-seal.utc "$program" >> BLIND.sha256
    sha256sum -c BLIND.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256 > blind-readback.txt
    ;;
collect)
    test ! -e transcripts
    sha256sum -c BLIND.sha256 frozen-inputs.sha256 > sealed-dispatch.check
    date -u +%FT%TZ > capture-start.utc
    "$program" "$PWD" capture > capture.stdout 2> exits.txt
    date -u +%FT%TZ > capture-end.utc
    find transcripts stderr -type f -print0 | sort -z | xargs -0 sha256sum > STOCK.sha256
    sha256sum exits.txt capture.stdout capture-start.utc capture-end.utc sealed-dispatch.check >> STOCK.sha256
    sha256sum -c BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 > raw-readback.txt
    test "$(rg -c '^[0-9a-f]{64} exit status: 0$' exits.txt)" = 848
    "$program" "$PWD" verify > verify.stdout 2> verify.stderr
    ;;
readback)
    test ! -e CAPTURE.sha256
    jq -e '(.rows | length) == 848 and all(.rows[];
      (keys | sort) == ["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"])' \
      home-writer-input.json > strict.check
    sha256sum home-writer-input.json > INPUT.sha256
    sha256sum conditions.json source-spans.json reference-with-history.json > REFERENCES.sha256
    bash derive-addresses.sh
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 frozen-inputs.sha256 predecessor.sha256 \
        PRIMARY-ADDRESSES.sha256 SIDE-ADDRESSES.sha256 design.json readback.json strict.check \
        verify.stdout verify.stderr blind-seal.utc capture-start.utc \
        capture-end.utc > CAPTURE.sha256
    sha256sum -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 \
        PRIMARY-ADDRESSES.sha256 SIDE-ADDRESSES.sha256 > capture-readback.txt
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 \
        PRIMARY-ADDRESSES.sha256 SIDE-ADDRESSES.sha256 CAPTURE.sha256 > SEAL-ROOTS.sha256
    chmod -R a-w .
    ;;
*)
    exit 2
    ;;
esac
