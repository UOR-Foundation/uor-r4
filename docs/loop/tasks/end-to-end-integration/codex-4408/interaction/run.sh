#!/usr/bin/env bash
set -euo pipefail
[[ $# == 3 ]] || { echo 'usage: bash run.sh GO GO_SHA256 PERMUTATION_SOURCE' >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
go=$1
perm=$3
pin(){ jq -er --arg k "$1" '.pins[$k].path' "$go"; }
digest(){ jq -er --arg k "$1" '.pins[$k].sha256' "$go"; }
root=$(dirname "$(dirname "$go")")
run=$root/run-v1

jq -n -L "$here" -f "$here/finite.jq" >/dev/null
[[ $(sha "$go") == "$2" && $(cat "$run/exit-code") == 0 ]]
[[ $(sha "$perm") == fc708151b1d40de01bc9e010dfa688c3fe34a7bc03b3aa22d397ed52ab307431 ]]
jq -er '.pins|to_entries[]|.value.sha256+"  "+.value.path' "$go" | sha256sum --strict --quiet -c -
(cd "$run"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c ../run-v1-members.sha256)
panel=$(dirname "$(pin truth)")
(cd "$panel"; sha256sum --strict --quiet -c SEALED; sha256sum --strict --quiet -c members.sha256)

word_digest(){
  jq -c '[.id,.h_coarse,.h_fine,.carry_i32le_sha256,.shift_hist_i32le_sha256]' "$1" | sha256sum | cut -d' ' -f1
}
baseline=$(word_digest "$run/frozen/conditional/features.jsonl")
for arm in frozen single crossed; do
  conditional=$run/$arm/conditional
  checkpoint=$(pin parent)
  [[ $arm == frozen ]] || checkpoint=$run/$arm/fit/checkpoint.bin
  identity=$(sha "$checkpoint")
  tape=$(sha "$conditional/features.jsonl")
  [[ $(word_digest "$conditional/features.jsonl") == "$baseline" ]]
  jq -e --arg c "$identity" --arg f "$tape" '
    .all_gpu_feature_words_state_and_winners_match and .checkpoint_sha256==$c
    and .feature_tape_sha256==$f and .prefixes==252
  ' "$conditional/teacher.json" >/dev/null
  jq -e --arg c "$identity" --arg r "$(digest eval_requests)" --arg f "$(digest feature_cubin)" '
    .checkpoint_sha256==$c and .requests_sha256==$r and .features_sha256==$f
  ' "$conditional/features-go.json" >/dev/null
done

jq -n -L "$here" -f "$here/interaction.jq" \
  --arg checkpoint_digest "$(digest parent)" \
  --arg feature_digest "$(sha "$run/frozen/conditional/features.jsonl")" \
  --arg projection_digest "$(digest projection)" \
  --slurpfile truth "$(pin truth)" --slurpfile projection "$(pin projection)" \
  --slurpfile joins "$(pin eval_joins)" --slurpfile requests "$(pin eval_requests)" \
  --slurpfile labels "$(pin eval_labels)" --slurpfile perm "$perm" \
  --slurpfile features "$run/frozen/conditional/features.jsonl"
