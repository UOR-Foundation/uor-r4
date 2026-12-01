#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
jq -n -f fixture.jq > "$temp/fixture.json"
for input in perm prompts intake provenance tape rows; do
  jq -c --arg input "$input" '.[$input][]' "$temp/fixture.json" > "$temp/$input"
done
grade() {
  jq -es --slurpfile perm "$temp/perm" --slurpfile prompts "$temp/prompts" \
    --slurpfile intake "$temp/intake" --slurpfile provenance "$temp/provenance" \
    --slurpfile tape "$temp/tape" -f grade.jq "$1"
}
grade "$temp/rows" | jq -e '
  (.rows|all(.elected_coarse_cell == 4 and .elected_fine_slot == 0 and .coarse_tied_maxima == [4,5])) and
  (.rows|all((has("reference_id")) == (.passage == .history))) and
  (.contrasts|all(.passage_A_minus_B_at_history.A.a_minus_b == 11 and
    .passage_A_minus_B_at_history.B.a_minus_b == 2 and
    .history_A_minus_B_at_passage.A.a_minus_b == 6 and
    .history_A_minus_B_at_passage.B.a_minus_b == -3 and .cross_difference.a_minus_b == 9))
' >/dev/null
refuse() {
  jq -cs "$1 | .[]" "$temp/rows" > "$temp/planted"
  if grade "$temp/planted" >"$temp/output" 2>"$temp/refusal" || ! rg -Fq "$2" "$temp/refusal"; then
    cat "$temp/refusal" >&2
    exit 1
  fi
}
refuse '.[1].gold = 128' 'unexpected gold or reference annotation'
refuse '.[2].prefix_u16le_sha256 = ("a" * 64)' 'prefix digest or length mismatch'
refuse '.[3].b_opening.token = 193' 'target or third-group scores disagree'
refuse '.[4].elected_fine_slot = 1' 'stable coarse or fine election mismatch'
jq -cn '{stable_ties:true, oriented_contrasts:true, hybrid_gold_refused:true,
  altered_prefix_digest_refused:true, altered_source_id_refused:true, wrong_fine_tie_refused:true}'
