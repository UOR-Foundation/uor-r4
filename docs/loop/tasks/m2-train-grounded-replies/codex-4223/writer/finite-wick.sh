#!/usr/bin/env bash
set -euo pipefail
umask 077

writer=$(realpath "${1:?built home-relation writer}")
prior=$(realpath "${2:?sealed home-locator writer}")
recipe=$(realpath "$(dirname "$0")")
binary=$writer/target/release/direct-retry-writer
old_binary=$prior/target/release/direct-retry-writer
old_finite=$prior/finite
archive=$(awk 'NR==2 {print $2}' "$old_finite/inputs.sha256")
artifact=$(awk 'NR==6 {print $2}' "$old_finite/inputs.sha256")
manifest=$(awk 'NR==7 {print $2}' "$old_finite/inputs.sha256")
client=$(awk 'NR==8 {print $2}' "$old_finite/inputs.sha256")
tokenizer=$(awk 'NR==9 {print $2}' "$old_finite/inputs.sha256")
pieces=$(awk 'NR==10 {print $2}' "$old_finite/inputs.sha256")

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$old_finite" && sha256sum -c --quiet finite.sha256 inputs.sha256)
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$binary" "$old_binary" "$old_finite"/{finite.sha256,inputs.sha256} \
    "$archive" "$artifact" "$manifest" "$client" "$tokenizer" "$pieces" > inputs.sha256
sha256sum -c --quiet inputs.sha256

run() {
    local label=$1 policy=$2 packet=$3 exe=${4:-$binary}
    "$exe" "$artifact" "$policy" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}

run historical-baseline pending-home-live-auth "$archive"
run historical-supplied pending-home-value-auth "$archive"
run historical-late-wrong pending-home-value-wrong "$archive"
run historical-discovery pending-home-locate-auth "$old_finite/historical-blind-input.json"
run inherited-fixture-auth pending-home-locate-auth "$old_finite/fixture-input.json"
run inherited-fixture-early-wrong pending-home-locate-wrong "$old_finite/fixture-input.json"
for label in historical-{baseline,supplied,late-wrong,discovery}; do cmp "$old_finite/$label.json" "$label.json"; done
for label in fixture-{auth,early-wrong}; do cmp "$old_finite/$label.json" "inherited-$label.json"; done
run historical-oracle pending-home-supplied-oracle "$archive"
run historical-relation pending-home-relation-auth "$old_finite/historical-blind-input.json"
cmp historical-supplied.json historical-oracle.json
cmp historical-discovery.json historical-relation.json
jq -e 'if length==138 and all(.[]; .home_locator.status=="accepted")
  then {historical_rows:length,inherited_streams:6,legacy_streams_byte_identical:true,
        oracle_matches_old_supplied_bytes:true,relation_matches_old_literal_bytes:true}
  else error("unexpected historical cohort") end' historical-relation.json > historical-parity.json

jq -ef "$recipe/finite-fixtures.jq" "$manifest" > fixture-design.json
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
jq -es '{job_form:1223,home_form:1553,rows:[.[] | select(.expected.status=="accepted") |
    .row + {home_entry_start:.expected.candidate.value_start}]}' fixture-transport.jsonl > oracle-input.json
run finite-relation pending-home-relation-auth fixture-input.json
run finite-literal pending-home-locate-auth fixture-input.json
run previous-finite-literal pending-home-locate-auth fixture-input.json "$old_binary"
cmp finite-literal.json previous-finite-literal.json
run finite-oracle pending-home-supplied-oracle oracle-input.json
jq -es --slurpfile witnesses fixture-witnesses.json -f "$recipe/verify-fixtures.jq" \
    finite-relation.json finite-literal.json finite-oracle.json > fixture-check.json

jq '.rows |= [.[0]]' fixture-input.json > blind-one.json
jq '.rows |= map(select(.id=="finite-possessive"))' oracle-input.json > oracle-one.json
jq '.rows[0].home_entry_start = null' blind-one.json > supplied-null.json
jq '.rows[0].home_entry_start = 79' blind-one.json > supplied-address.json
jq '.rows[0].home_start = 79' blind-one.json > alias-address.json
jq '.rows[0].metadata = {value:"decoy",home_start:79}' blind-one.json > unknown-metadata.json
jq '.refs = {}' blind-one.json > extra-top-level.json
jq 'del(.rows[0].job_entry_start)' blind-one.json > missing-required-job-field.json
jq '.rows[0].ordinary_reply = [1]' blind-one.json > forged-ordinary-reply.json
jq '.rows[0].home_entry_start = .rows[0].job_entry_start' oracle-one.json > oracle-prior-role.json
jq '.rows[0].home_entry_start = (.rows[0].prompt | length) - 7' oracle-one.json > oracle-no-period.json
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
{
    mode=pending-home-relation-auth
    for mutation in supplied-null supplied-address alias-address unknown-metadata extra-top-level; do
        refused "$mutation" "$mode" "$mutation.json" 'unknown field'
    done
    refused missing-job "$mode" missing-required-job-field.json 'missing field'
    refused forged-ordinary "$mode" forged-ordinary-reply.json 'ordinary reply replay mismatch'
    refused sidecar "$mode" blind-one.json 'addresses require' forbidden-sidecar.jsonl
    refused original-oracle-possessive pending-home-value-auth oracle-one.json 'invalid home_entry_start'
    refused oracle-prior-role pending-home-supplied-oracle oracle-prior-role.json 'invalid home_entry_start'
    refused oracle-no-period pending-home-supplied-oracle oracle-no-period.json 'invalid home_entry_start'
} > strict-input.check

jq '.rows[0].id = "finite-relabel-without-address"' blind-one.json > relabeled-input.json
run id-relabel pending-home-relation-auth relabeled-input.json
jq -es '.[0][0] == (.[1][0] | .id="finite-canonical")' finite-relation.json id-relabel.json > id-relabel.check
jq -es '{historical:.[0],fixture:.[1],legacy_on_new_fixtures_byte_identical:true,
         relabeled_id_parity:.[2]}' historical-parity.json fixture-check.json id-relabel.check > finite-check.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
