#!/usr/bin/env bash
set -euo pipefail
umask 077
stage=$(dirname "$(realpath "$0")")
source "$stage/common.sh"
tmp=$(mktemp -d /tmp/kv-after-fit-host.XXXXXXXX)
trap 'rm -r -- "$tmp"' EXIT
run="$tmp/run"
mkdir "$run"
fit_names | while IFS= read -r rel; do
    mkdir -p "$(dirname "$run/$rel")"
    printf 'PLANTED HOST DATA ONLY %s\n' "$rel" > "$run/$rel"
done
make_receipt(){
    (cd "$run"; fit_names | while IFS= read -r file; do sha256sum -- "./$file"; done)
}
receipt="$tmp/receipt"
make_receipt > "$receipt"
good=$(hash "$receipt")
verify_fit_receipt "$run" "$receipt" "$good"
if verify_fit_receipt "$run" "$receipt" "$(printf '%064d' 0)" 2>/dev/null; then exit 1; fi
sed '$d' "$receipt" > "$tmp/partial"
if verify_fit_receipt "$run" "$tmp/partial" "$(hash "$tmp/partial")" 2>/dev/null; then exit 1; fi
(cat "$receipt"; head -1 "$receipt") > "$tmp/duplicate"
if verify_fit_receipt "$run" "$tmp/duplicate" "$(hash "$tmp/duplicate")" 2>/dev/null; then exit 1; fi
sed '1s#./exit-code#../../secret#' "$receipt" > "$tmp/traversal"
if verify_fit_receipt "$run" "$tmp/traversal" "$(hash "$tmp/traversal")" 2>/dev/null; then exit 1; fi
printf 'tampered\n' >> "$run/omit-asked/steps.jsonl"
if verify_fit_receipt "$run" "$receipt" "$good" 2>/dev/null; then exit 1; fi

verify_stage "$FIT_SOURCE" "$FIT_MEMBERS"
verify_stage "$READOUT" "$READOUT_MEMBERS"
verify_stage "$GRADER_STAGE" "$GRADER_MEMBERS"
fit='{"schema":"uor-r4.kv-cross-arm-verifier/1","stock_null_exact":true,"asked_vs_rival_final_checkpoint_differs":false,"attributable_two_arm_weight_contrast":false,"plans":[{"plan":"stock-unmasked","classification":"baseline"},{"plan":"zero-redirection","classification":"baseline"},{"plan":"omit-asked","classification":"zero_measured_source_credit"},{"plan":"omit-rival","classification":"nonzero_lane_credit_cancels_in_group"}]}'
gate(){ jq -e -f "$READOUT/fit-readout-gate.jq"; }
[[ $(gate <<<"$fit"|jq -er .ordinary_weight_contrast_scope) == descriptive_only ]]
[[ $(jq '.asked_vs_rival_final_checkpoint_differs=true | .attributable_two_arm_weight_contrast=true |
          .plans[2].classification="effective_checkpoint_treatment" |
          .plans[3].classification="effective_checkpoint_treatment"' <<<"$fit" |
      gate | jq -er .ordinary_weight_contrast_scope) == eligible_for_directional_grading ]]
if jq '.stock_null_exact=false' <<<"$fit" | gate 2>/dev/null; then exit 1; fi
if jq '.attributable_two_arm_weight_contrast=true' <<<"$fit" | gate 2>/dev/null; then exit 1; fi
if "$stage/compose-readout-go.sh" "$WICK_RUNS/nonexistent-planted-fit" "$receipt" "$good" \
      "$receipt" "$good" "$receipt" "$good" planted-owner planted-author "$WICK_RUNS/nonexistent-planted-readout" > "$tmp/go"; then exit 1; fi
test ! -s "$tmp/go"
if "$stage/grade-after-replay.sh" "$WICK_RUNS/nonexistent-planted-readout" "$good" "$receipt" "$good" "$receipt" "$good" \
     > "$tmp/grade" 2>&1; then exit 1; fi
printf '%s\n' 'PASS receipt matches actual files; wrong digest, partial, duplicate, traversal and tampering refused' \
    'PASS existing gate admits scientific descriptive and eligible scope; null mismatch and false eligibility refused' \
    'PASS incomplete/unsealed commands refuse; exact fitter/readout/grader custody verifies'
