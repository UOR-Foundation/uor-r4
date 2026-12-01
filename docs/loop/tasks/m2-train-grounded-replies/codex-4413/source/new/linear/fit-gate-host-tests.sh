#!/usr/bin/env bash
set -euo pipefail
stage=$(dirname "$(realpath "$0")")
gate="$stage/fit-readout-gate.jq"
fixture(){
    jq -n --arg c "$1" --arg d "$2" --argjson diff "$3" --argjson eligible "$4" --argjson zero "${5:-true}" '
      {schema:"uor-r4.kv-cross-arm-verifier/1",stock_null_exact:$zero,
       asked_vs_rival_final_checkpoint_differs:$diff,attributable_two_arm_weight_contrast:$eligible,
       plans:[{plan:"stock-unmasked",classification:"baseline"},{plan:"zero-redirection",classification:"baseline"},
              {plan:"omit-asked",classification:$c},{plan:"omit-rival",classification:$d}]}'
}
fixture effective_checkpoint_treatment effective_checkpoint_treatment true true |     jq -ef "$gate" | jq -e '.directional_weight_contrast_eligible==true'
fixture zero_measured_source_credit effective_checkpoint_treatment true false |     jq -ef "$gate" | jq -e '.directional_weight_contrast_eligible==false and .ordinary_weight_contrast_scope=="descriptive_only"'
fixture effective_checkpoint_treatment effective_checkpoint_treatment false false |     jq -ef "$gate" | jq -e '.directional_weight_contrast_eligible==false and .ordinary_weight_contrast_scope=="descriptive_only"'
if fixture effective_checkpoint_treatment effective_checkpoint_treatment false true | jq -ef "$gate"; then exit 3; fi
if fixture zero_measured_source_credit zero_measured_source_credit false false false | jq -ef "$gate"; then exit 4; fi
printf '%s\n' 'PASS authentic inert or aliased fits admit descriptive readout only; forged directional flag and stock/null failure refused'
