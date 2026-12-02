#!/usr/bin/env bash
set -euo pipefail
umask 077

writer=$(realpath "${1:?built home locator writer}")
prior=$(realpath "${2:?sealed home-value writer}")
recipe=$(realpath "$(dirname "$0")")
sealed_capture=$(dirname "$prior")/capture
binary=$writer/target/release/direct-retry-writer
archive=$prior/finite/input.json
artifact=$(awk 'NR==3 {print $2}' "$prior/finite/inputs.sha256")
client=$(awk 'NR==1 {print $2}' "$sealed_capture/frozen-inputs.sha256")
tokenizer=$(awk 'NR==3 {print $2}' "$sealed_capture/frozen-inputs.sha256")
pieces=$(awk 'NR==1 {print $2}' "$sealed_capture/token-pieces.sha256")

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$prior/finite" && sha256sum -c --quiet finite.sha256 inputs.sha256)
(cd "$sealed_capture" && sha256sum -c --quiet BLIND.sha256 frozen-inputs.sha256 token-pieces.sha256)
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$binary" "$archive" "$prior/finite/"{baseline,auth,wrong}.json "$artifact" \
    "$sealed_capture/manifest.json" "$client" "$tokenizer" "$pieces" > inputs.sha256
sha256sum -c --quiet inputs.sha256

run_arm() {
    local label=$1 policy=$2 input=$3
    "$binary" "$artifact" "$policy" both "$input" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}

jq '.rows |= map(del(.home_entry_start))' "$archive" > historical-blind-input.json
run_arm historical-baseline pending-home-live-auth "$archive"
run_arm historical-supplied pending-home-value-auth "$archive"
run_arm historical-late-wrong pending-home-value-wrong "$archive"
run_arm historical-discovery pending-home-locate-auth historical-blind-input.json
cmp "$prior/finite/baseline.json" historical-baseline.json
cmp "$prior/finite/auth.json" historical-supplied.json
cmp "$prior/finite/wrong.json" historical-late-wrong.json
jq -cS '.[] | del(.home_locator)' historical-discovery.json > discovery-without-receipt.jsonl
jq -cS '.[]' historical-supplied.json > supplied-canonical.jsonl
cmp supplied-canonical.jsonl discovery-without-receipt.jsonl
jq -c '.[] | {id,receipt:.home_locator}' historical-discovery.json > historical-receipts.jsonl
jq -es --slurpfile packet "$archive" '
    ($packet[0].rows | INDEX(.id)) as $source |
    if length==138 and (map(.id)|sort)==($source|keys) and
       all(.[]; .receipt.status=="accepted" and .receipt.source_verified and
         .receipt.candidate_count==1 and
         .receipt.candidate.value_start==$source[.id].home_entry_start and
         .receipt.admitted_start==$source[.id].home_entry_start) then
      {historical_rows:length,predecessor_baseline_bytes:true,predecessor_supplied_bytes:true,
       predecessor_late_wrong_bytes:true,discovery_matches_supplied_without_receipt:true}
    else error("historical discovery differs from sealed original addresses") end
' historical-receipts.jsonl > historical-parity.json

jq -ef "$recipe/finite-fixtures.jq" "$sealed_capture/manifest.json" > fixture-design.json
mkdir scripts stock
jq -cr '.[] | .id' fixture-design.json | while IFS= read -r id; do
    jq -e --arg id "$id" '.[] | select(.id==$id)' fixture-design.json > "scripts/$id.fixture.json"
    jq -e '{schema:"uor-r4.chat-script/1",turns:[.turns[] | {user:.}]}' \
        "scripts/$id.fixture.json" > "scripts/$id.json"
    "$client" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 --max-tokens 48 \
        --script "scripts/$id.json" > "stock/$id.json" 2> "stock/$id.stderr"
    test ! -s "stock/$id.stderr"
    jq -nce --slurpfile in "scripts/$id.fixture.json" --slurpfile pieces "$pieces" \
        -f "$recipe/finite-transport.jq" "stock/$id.json"
done > fixture-transport.jsonl
jq -es '{job_form:1223,home_form:1553,rows:map(.row)}' fixture-transport.jsonl > fixture-input.json
jq -es 'map(.expected)' fixture-transport.jsonl > fixture-witnesses.json
run_arm fixture-auth pending-home-locate-auth fixture-input.json
run_arm fixture-early-wrong pending-home-locate-wrong fixture-input.json
jq -es --slurpfile witnesses fixture-witnesses.json -f "$recipe/verify-fixtures.jq" \
    fixture-auth.json fixture-early-wrong.json > fixture-check.json

jq '.rows |= [.[0]]' fixture-input.json > schema-base.json
jq '.rows[0].home_entry_start = null' schema-base.json > supplied-null.json
jq '.rows[0].home_entry_start = 79' schema-base.json > supplied-address.json
jq '.rows[0].home_start = 79' schema-base.json > alias-address.json
jq '.rows[0].metadata = {value:"decoy",home_start:79}' schema-base.json > unknown-metadata.json
jq '.refs = {}' schema-base.json > extra-top-level.json
jq 'del(.rows[0].job_entry_start)' schema-base.json > missing-required-job-field.json
jq '.rows[0].ordinary_reply = [1]' schema-base.json > forged-ordinary-reply.json
printf '{}\n' > forbidden-sidecar.jsonl
refused() {
    local label=$1 policy=$2 input=$3 expected=$4
    shift 4
    if "$binary" "$artifact" "$policy" both "$input" "$@" \
        > "$label.stdout" 2> "$label.stderr"; then
        printf 'accepted a forbidden dispatch: %s\n' "$label" >&2
        exit 1
    fi
    test ! -s "$label.stdout"
    rg -Fq "$expected" "$label.stderr"
    printf 'Rejected %s\n' "$label"
}
for mode in pending-home-locate-auth pending-home-locate-wrong; do
    for mutation in supplied-null supplied-address alias-address unknown-metadata extra-top-level; do
        refused "$mode.$mutation" "$mode" "$mutation.json" 'unknown field'
    done
    refused "$mode.missing-job" "$mode" missing-required-job-field.json 'missing field'
    refused "$mode.forged-ordinary" "$mode" forged-ordinary-reply.json 'ordinary reply replay mismatch'
    refused "$mode.sidecar" "$mode" schema-base.json 'addresses require' forbidden-sidecar.jsonl
done > strict-input.check

jq '.rows[0].id = "finite-relabel-without-address"' schema-base.json > relabeled-input.json
run_arm id-relabel pending-home-locate-auth relabeled-input.json
jq -es '.[0][0] == (.[1][0] | .id="finite-canonical")' fixture-auth.json id-relabel.json > id-relabel.check
jq -es '{historical:.[0],finite_cases:.[1].cases,
    finite_auth_statuses:(.[1].auth|group_by(.receipt.status)|map({status:.[0].receipt.status,rows:length})),
    finite_early_wrong_statuses:(.[1].early_wrong|group_by(.receipt.status)|map({status:.[0].receipt.status,rows:length})),
    relabeled_id_parity:.[2]}' historical-parity.json fixture-check.json id-relabel.check > finite-check.json

find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
