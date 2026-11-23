#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
export PATH="/home/callard/.cargo/bin:$PATH"

run_root=/mnt/plexpool/uor-r4-corpus/runs
prior=$run_root/20261123-codex-native-locator/capture
program=owned-capture-target/release/third-period-ordinary-capture

case "${1:?usage: collect.sh prepare|seal|collect|readback}" in
prepare)
    test ! -e BLIND.sha256
    (cd "$prior" && sha256sum -c CAPTURE.sha256 BLIND.sha256 INPUT.sha256 REFERENCES.sha256) > predecessor-readback.txt
    cp -r "$prior/tool" .
    chmod -R u+w tool
    patch --batch -d tool -p1 --fuzz=0 < tool.patch > patch.log
    CARGO_TARGET_DIR="$PWD/owned-capture-target" cargo build --locked --release --manifest-path tool/Cargo.toml > build.log 2>&1
    "$program" "$PWD" prepare > prepare.log 2>&1
    "$program" "$PWD" check-relation > relation-preflight.log 2>&1
    "$program" "$PWD" plan-addresses > address-preflight.log 2>&1
    ;;
seal)
    test ! -e BLIND.sha256
    test ! -e transcripts
    cat "$prior/frozen-inputs.sha256" > frozen-inputs.sha256
    sha256sum -c frozen-inputs.sha256 > frozen-inputs-check.txt
    sha256sum "$prior/"{CAPTURE.sha256,BLIND.sha256,manifest.json} > predecessor.sha256
    jq -ef design.jq --slurpfile man manifest.json --slurpfile refs reference-final.json conditions.json > design.check

    if [[ ! -e prior-manifests.txt ]]; then
        find "$run_root"/202611{21,22,23}-codex-* -maxdepth 3 -name manifest.json -type f \
          ! -path "$run_root/20261123-codex-scope-gate/*" -print | sort > prior-manifests.txt
    fi
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt > prior-rows.json
    jq -e --slurpfile old prior-rows.json --slurpfile immediate "$prior/manifest.json" '
      def common($new;$old):
        ($old|map(select(type=="string"))|INDEX(.)) as $seen
        | [($new|map(select(type=="string"))|unique)[] as $item | select($seen|has($item)) | $item];
      {rows:length, prior_rows:($old[0]|length),
       common_values:common([.[]|.job_value,.home_value];[$old[0][]|.job_value,.home_value,.value]),
       common_full_turns:common([.[]|.turns[]];[$old[0][]|.turns[]?]),
       common_ids:common([.[].id];[$old[0][].id]),
       known_openings:common([.[].opening_instruction];[$immediate[0][].opening_instruction]),
       known_pending_commands:common([.[]|.repeat_instruction,(select(.condition=="conflict")|.other_clause)];[$immediate[0][].repeat_instruction]),
       known_terminal_forms:common([.[].request];[$immediate[0][].request]),
       prior_transfer_qualifiers:common([.[]|select(.wording_set=="conditional_transfer")|.scope_text];[$old[0][].scope_text]),
       known_questions:common([.[].question];[$old[0][].question]),
       known_neutral_clauses:common([.[].neutral_clause];[$old[0][].neutral_clause])}
      | select(.common_values==[] and .common_full_turns==[] and .common_ids==[]
        and .known_questions==[] and .known_neutral_clauses==[] and .prior_transfer_qualifiers==[]
        and (.known_openings|length)==4 and (.known_pending_commands|length)==32
        and (.known_terminal_forms|length)==2)
    ' manifest.json > prior-overlap.json
    readarray -t inputs < <(awk '{print $2}' frozen-inputs.sha256)
    jq 'map(.cohort=(.condition+"_"+.stratum))' manifest.json > train-input.json
    jq '[ ([.[]|.job_value,.home_value]|unique)[] as $v |
      {id:$v,cohort:"fresh_value",turns:[$v,$v]} ]' manifest.json > train-value-input.json
    jq '[ ([.[]|select(.wording_set=="conditional_transfer")|.scope_text]|unique)[] as $v |
      {id:$v,cohort:"transfer_qualifier",turns:[$v,$v]} ]' manifest.json > train-qualifier-input.json
    for suffix in "" -value -qualifier; do
        "${inputs[4]}" "${inputs[2]}" "${inputs[3]}" "train$suffix-input.json" > "train$suffix-overlap.json"
    done
    jq -e '.turn_occurrences | all(.[]; .bare==0 and .leading_space==0)' \
      train-overlap.json train-value-overlap.json train-qualifier-overlap.json > training-novelty.check
    test "$(grep -cx true training-novelty.check)" = 3

    date -u +%FT%TZ > blind-seal.utc
    find scripts tool -type f -print0 | sort -z | xargs -0 sha256sum > BLIND.sha256
    sha256sum README.md collect.sh design.jq address-readback.jq packet-readback.jq tool.patch \
      manifest.json reference-final.json order-plan.json conditions.json relation-preflight.json \
      clause-address-plan.json design.check prior-overlap.json prior-manifests.txt prior-manifests.sha256 \
      predecessor.sha256 predecessor-readback.txt frozen-inputs.sha256 frozen-inputs-check.txt \
      train-overlap.json train-value-overlap.json train-qualifier-overlap.json training-novelty.check \
      patch.log build.log prepare.log relation-preflight.log address-preflight.log blind-seal.utc "$program" >> BLIND.sha256
    sha256sum -c BLIND.sha256 predecessor.sha256 frozen-inputs.sha256 prior-manifests.sha256 > blind-readback.txt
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
    test "$(grep -Ec '^[0-9a-f]{64} exit status: 0$' exits.txt)" = 1216
    "$program" "$PWD" verify > verify.stdout 2> verify.stderr
    "$program" "$PWD" bind-addresses > bind-addresses.stdout 2> bind-addresses.stderr
    ;;
readback)
    test ! -e CAPTURE.sha256
    jq -ef packet-readback.jq --slurpfile sources source-spans.json \
      --slurpfile gold reference-final.json --slurpfile refs reference-with-history.json \
      --slurpfile ordinary ordinary-replies.json --slurpfile strict writer-input.json \
      --slurpfile conditions conditions.json home-writer-input.json > readback.json
    jq -ef address-readback.jq --slurpfile man manifest.json --slurpfile plans clause-address-plan.json \
      --slurpfile actions action-annotations.json --slurpfile sources source-spans.json \
      --slurpfile refs reference-with-history.json --slurpfile strict writer-input.json \
      --slurpfile conditions conditions.json --slurpfile primary primary-addresses.jsonl \
      --slurpfile other other-addresses.jsonl --slurpfile first first-addresses.jsonl \
      --slurpfile second second-addresses.jsonl clause-address-proof.json > address-readback.json
    sha256sum writer-input.json home-writer-input.json first-addresses.jsonl second-addresses.jsonl \
      primary-addresses.jsonl other-addresses.jsonl > INPUT.sha256
    sha256sum source-spans.json action-annotations.json order-annotations.json relation-spans.json \
      clause-address-proof.json clause-address-plan.json > ADDRESSES.sha256
    sha256sum manifest.json reference-final.json reference-with-history.json order-plan.json conditions.json > REFERENCES.sha256
    sha256sum ordinary-replies.json records.jsonl reachability.json > ORDINARY.sha256
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 ADDRESSES.sha256 REFERENCES.sha256 ORDINARY.sha256 \
      frozen-inputs.sha256 predecessor.sha256 readback.json address-readback.json verify.stdout verify.stderr \
      bind-addresses.stdout bind-addresses.stderr blind-seal.utc capture-start.utc capture-end.utc > CAPTURE.sha256
    sha256sum -c CAPTURE.sha256 INPUT.sha256 ADDRESSES.sha256 REFERENCES.sha256 ORDINARY.sha256 > capture-readback.txt
    chmod -R a-w .
    ;;
*)
    exit 2
    ;;
esac
