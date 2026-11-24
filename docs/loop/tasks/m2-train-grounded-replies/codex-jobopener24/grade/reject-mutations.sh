#!/usr/bin/env bash
# Each falsification mutates separately captured raw words or receipts.
set -euo pipefail
g=$(cd "$(dirname "$0")" && pwd)
base=$(realpath "${1:?calibration directory}")
shared=$(realpath "${2:?tokenizer and donor directory}")
mkdir "$base/mutations"
declare -a arms=(predecessor native authenticated wrong-address)
trial() {
  local mutation=$1 needle=$2 edit=$3
  local target="$base/mutations/$mutation"
  mkdir "$target"
  for arm in "${arms[@]}"; do
    if [[ $arm != authenticated ]]; then
      cp "$base/raw/$arm.json" "$target/$arm.json"
    fi
  done
  jq -e --slurpfile wrong "$base/raw/wrong-address.json"     '($wrong[0].rows|INDEX(.id)) as $rivals |
     .rows |= map(.id as $id | .passes |= map(
       if .job_opener_receipt.status=="selected" then .job_opener_receipt.index as $at |
       .job_opener_receipt.source as $source | .job_opener_receipt.wrong_source as $decoy | ('"$edit"')
       else . end))'     "$base/raw/authenticated.json" > "$target/authenticated.json"
  if "$g/score.sh" "$base/input" "$target" "$target/grade" "$shared" > "$target/accepted.out" 2> "$target/rejected.err"; then
    echo "grader accepted $mutation" >&2; exit 1
  fi
  rg -Fq -- "$needle" "$target/rejected.err"
  printf '%s\n' "$mutation" >> "$base/mutations/rejected.txt"
}
trial corrupt-tag 'wrong opener tag' '.job_opener_receipt.arm="wrong-address"'
trial same-token-wrong-source 'single authenticated physical Next read' '
  .steps[$at].source=$decoy | .steps[$at].raw[21]=$decoy | .steps[$at].attempt_source=$decoy'
trial forged-receipt-and-source 'single authenticated physical Next read' '
  ([$rivals[$id].passes[]|select(.job_opener_receipt.status=="selected")][0]) as $wrong |
  .job_opener_receipt=($wrong.job_opener_receipt|.arm="authenticated") |
  .steps[$at]=$wrong.steps[$at]'
trial forged-preserving-token 'single authenticated physical Next read' '
  .steps[$at].raw[0]=2 | .steps[$at].action="released"'
trial corrupt-operator 'single authenticated physical Next read' '.job_opener_receipt.operator="Literal"'
trial corrupt-prefix-form 'changed raw token/source/form/carry/first release before home' '
  .steps[1].raw[2] += 1'
trial corrupt-outgoing-cursor 'missing outgoing cursor on native successor exhaustion' '
  .exhaustion.lookup_cursor=$decoy'
trial repeated-intervention 'single authenticated physical Next read' '
  (.steps[$at] | .index=$at+1) as $new |
  if .steps[$at+1]==null then .steps += [$new] | .reply += [$new.emitted]
  else .steps[$at+1].raw[0]=11 end'
