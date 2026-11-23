#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"
export PATH="/home/callard/.cargo/bin:$PATH"

run_root=/mnt/plexpool/uor-r4-corpus/runs
prior=$run_root/20261123-codex-homevalue/capture
pieces=$run_root/20261122-codex-negator-action/audit/token-pieces.json
pieces_hash=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
program=owned-capture-target/release/release-successor-ordinary-capture

case "${1:?usage: collect.sh prepare|seal|collect|readback}" in
prepare)
    test ! -e tool
    (cd "$prior" && sha256sum -c SEAL-ROOTS.sha256 CAPTURE.sha256 BLIND.sha256 STOCK.sha256 \
        INPUT.sha256 REFERENCES.sha256 WITNESSES.sha256) > predecessor-readback.txt
    sha256sum "$prior/"{CAPTURE.sha256,BLIND.sha256,manifest.json,tool/Cargo.toml,tool/Cargo.lock,tool/main.rs,tool/verify.rs} > predecessor.sha256
    cp "$prior/frozen-inputs.sha256" .
    printf '%s  %s\n' "$pieces_hash" "$pieces" > token-pieces.sha256
    sha256sum -c frozen-inputs.sha256 token-pieces.sha256 > frozen-inputs-check.txt
    mkdir tool
    cp "$prior/tool/"{Cargo.toml,Cargo.lock,main.rs,verify.rs} tool/
    patch --directory tool --strip 1 --forward < stock-tool.patch > tool-patch.log
    cp panel.rs tool/
    CARGO_TARGET_DIR="$PWD/owned-capture-target" cargo build --locked --release --manifest-path tool/Cargo.toml > build.log 2>&1
    "$program" "$PWD" prepare > prepare.log 2>&1
    ;;
seal)
    test ! -e BLIND.sha256
    test ! -e transcripts
    jq -ef design.jq manifest.json > design.json
    jq -e --slurpfile pieces "$pieces" -f blind-values.jq reference-final.json > blind-values.json
    find "$run_root"/202611{21,22,23}-codex-* -maxdepth 3 -name manifest.json -type f \
        ! -path "$(dirname "$PWD")/*" -print | sort > prior-manifests.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -s 'map([.[]? | objects]) | add' < prior-manifests.txt > prior-rows.json
    jq -e --slurpfile old prior-rows.json '
      def common($new;$old):
        ($old|map(select(type=="string"))|INDEX(.)) as $seen
        | [$new | map(select(type=="string")) | unique[] as $item | select($seen|has($item)) | $item];
      {rows:length, prior_rows:($old[0]|length),
       common_values:common([.[]|.job_value,.home_value];[$old[0][]|.job_value,.home_value,.value]),
       common_full_turns:common([.[]|.turns[]];[$old[0][]|.turns[]?]),
       common_ids:common([.[].id];[$old[0][].id])}
      | select(.common_values==[] and .common_full_turns==[] and .common_ids==[])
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

    date -u +%FT%T.%3NZ > blind-seal.utc
    find scripts tool -type f -print0 | sort -z | xargs -0 sha256sum > BLIND.sha256
    sha256sum collect.sh panel.rs stock-tool.patch tool-patch.log design.jq blind-values.jq live-witnesses.jq value-witnesses.jq pairs.jq \
        manifest.json reference-final.json relative-conditions.json design.json blind-values.json \
        prior-overlap.json prior-manifests.sha256 predecessor.sha256 predecessor-readback.txt \
        frozen-inputs.sha256 token-pieces.sha256 frozen-inputs-check.txt train-overlap.json train-value-overlap.json \
        train-held-overlap.json training-novelty.check build.log prepare.log blind-seal.utc "$program" >> BLIND.sha256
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
    test "$(rg -c '^[0-9a-f]{64} exit status: 0$' exits.txt)" = 720
    "$program" "$PWD" verify > verify.stdout 2> verify.stderr
    ;;
readback)
    test ! -e CAPTURE.sha256
    jq -e 'keys == ["home_form","job_form","rows"] and .home_form == 1553 and .job_form == 1223 and
      (.rows | length) == 720 and all(.rows[];
      keys == ["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"])' \
      home-writer-input.json > strict.check
    jq -c 'del(.rows[].home_entry_start)' home-writer-input.json > blind-writer-input.json
    jq -e 'keys == ["home_form","job_form","rows"] and .home_form == 1553 and .job_form == 1223 and
      (.rows | length) == 720 and all(.rows[];
      keys == ["id","job_entry_start","ordinary_reply","prompt","role"])' blind-writer-input.json >> strict.check
    sha256sum blind-writer-input.json home-writer-input.json > INPUT.sha256
    sha256sum conditions.json source-spans.json reference-with-history.json > REFERENCES.sha256
    jq -nce --slurpfile packet home-writer-input.json --slurpfile refs reference-with-history.json \
       --slurpfile sources source-spans.json --slurpfile labels conditions.json -f live-witnesses.jq > live-addresses.jsonl
    jq -nce --slurpfile packet home-writer-input.json --slurpfile blind blind-values.json \
       --slurpfile refs reference-with-history.json --slurpfile sources source-spans.json \
       --slurpfile live live-addresses.jsonl -f value-witnesses.jq > value-addresses.jsonl
    jq -nce --slurpfile packet home-writer-input.json --slurpfile manifest manifest.json \
       --slurpfile refs reference-with-history.json --slurpfile sources source-spans.json \
       --slurpfile live live-addresses.jsonl -f pairs.jq > matched-pairs.jsonl
    jq -es 'length == 792 and (group_by(.dimension) | map([.[0].dimension,length])) ==
         [["home_location",144],["opening_order",288],["terminal_instruction",360]]' matched-pairs.jsonl > pairs.check
    jq -es 'length == 720 and all(.[]; .token == 2097 and .assistant_live < .declaration_live and
      .declaration_live < .terminal_live and .current_user_live == [.declaration_live,.terminal_live])' \
      live-addresses.jsonl > live.check
    jq -es 'select(length == 720 and (map(.id)|unique|length) == 720 and
      all(.[]; .job.address < .home.address and .job.at_divergence != .home.at_divergence)) |
      (group_by(.token)|map({token:.[0].token,piece:.[0].piece,rows:length})) as $tokens |
      {rows:length, tokens:$tokens, first_differing_offsets:(group_by(.first_differing_offset)|map({offset:.[0].first_differing_offset,rows:length})),
       job_addresses: (map(.job.address)|unique), home_addresses: (map(.home.address)|unique),
       distinct_assistant_live_addresses: (map(.assistant_live)|unique)}' value-addresses.jsonl > witness-census.json

    negative=$(mktemp -d "$PWD/value-negative.XXXXXX")
    jq '.[0].job.entry_start = .[0].home.entry_start' source-spans.json > "$negative/wrong-address.json"
    jq '.[0].job.ids[0] = 617' source-spans.json > "$negative/wrong-token.json"
    for mutation in wrong-address wrong-token; do
        if jq -nce --slurpfile packet home-writer-input.json --slurpfile blind blind-values.json \
            --slurpfile refs reference-with-history.json --slurpfile sources "$negative/$mutation.json" \
            --slurpfile live live-addresses.jsonl -f value-witnesses.jq > "$negative/$mutation.out" 2> "$negative/$mutation.err"; then
            exit 1
        fi
        rg -q 'invalid two-address lexical value witness' "$negative/$mutation.err"
        printf 'Rejected %s mutation\n' "$mutation"
    done > witness-negative.check
    jq -nce --slurpfile packet home-writer-input.json --slurpfile refs reference-with-history.json '
      ($refs[0]|INDEX(.id)) as $gold | $packet[0].rows |
      {rows:length, exact_through_eos:([.[]|select(.ordinary_reply == $gold[.id].gold)]|length),
       eos:([.[]|select(.ordinary_reply[-1]==1)]|length),
       cap:([.[]|select(.ordinary_reply[-1]!=1)]|length),
       distinct_first_assistant:($refs[0]|map(.first_reply)|unique|length)}' > stock-recount.json
    sha256sum live-addresses.jsonl live.check value-addresses.jsonl witness-census.json witness-negative.check \
        matched-pairs.jsonl pairs.check stock-recount.json > WITNESSES.sha256
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 frozen-inputs.sha256 predecessor.sha256 \
        WITNESSES.sha256 design.json readback.json strict.check verify.stdout verify.stderr \
        blind-seal.utc capture-start.utc capture-end.utc > CAPTURE.sha256
    sha256sum -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 token-pieces.sha256 \
        WITNESSES.sha256 > capture-readback.txt
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 WITNESSES.sha256 CAPTURE.sha256 > SEAL-ROOTS.sha256
    chmod -R a-w .
    ;;
*)
    exit 2
    ;;
esac
