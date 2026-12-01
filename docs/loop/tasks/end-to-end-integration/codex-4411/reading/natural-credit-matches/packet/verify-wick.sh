#!/usr/bin/env bash
set -euo pipefail
[[ "$(hostname -s)" == wick && "$#" == 1 ]] || { echo 'usage on Wick: verify-wick.sh SEALED_PRIVATE_PACKET' >&2; exit 2; }
unit="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
cd -- "$1"
sha256sum -c --quiet SEALED
sha256sum -c --quiet members.sha256
verify=(jq -e --slurpfile receipt receipt.json --slurpfile treatment treatment-projection.json -f "$unit/verify.jq")
"${verify[@]}" -s unique-histories.jsonl
reject() {
  local mutation="$1" expected="$2" result
  if result="$(jq -s "$mutation" unique-histories.jsonl | "${verify[@]}" 2>&1)"; then
    echo "mutation was accepted" >&2
    return 1
  fi
  [[ "$result" == *"$expected"* ]]
}
reject '.[0].timing.source_kv_t[0] |= map(. + 1)' 'wrong source K/V positions'
reject '.[0].timing.next_id_input_t[0] += 1' 'wrong absolute target or EOS times'
reject '(.[0].target_ids[-1], .[0].input_ids[-1]) = 2' 'missing, repeated, or unsupervised EOS'
reject '.[0].response_mask[-1] = 0' 'missing, repeated, or unsupervised EOS'
printf '%s\n' 'four independent mutated-readback checks rejected'
