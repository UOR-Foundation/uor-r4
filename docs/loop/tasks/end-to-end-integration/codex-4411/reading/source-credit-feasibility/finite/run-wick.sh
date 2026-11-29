#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick && "$#" == 1 ]] || { echo 'usage on Wick: run-wick.sh NEW_WICK_STAGE' >&2; exit 2; }
unit="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
out="$1"
[[ "$out" == /mnt/plexpool/uor-r4-corpus/runs/* && "$(realpath -m -- "$out")" == "$out" ]] || exit 2
packet=/mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit.nbwttXcj/packet-stage-v1/packet
printf '%s  %s\n' \
  3b12d024e0d8acb11a3ae53e9aa10373390129a9c2495cc51b2d74ecccc32064 "$packet/receipt.json" \
  8f684c26a5908b02dac5cfc666938a3f84b0103a016c7b5f9560cc8b0fb945d0 "$packet/treatment-projection.json" | sha256sum -c --quiet
coords="$(jq -er --slurpfile treatment "$packet/treatment-projection.json" '
  .pairs[0] as $pair | $treatment[0].blocks[0] as $block
  | select($pair.pair_id == $block.pair_id and $block.edited_source_slot == 0
      and ($block.lanes | map(.row_id)) == [0,1,2,3]
      and ($block.lanes | map(.rival_source_slot)) == [1,0,1,0])
  | ($pair.source_kv_t | add)
      + [$pair.next_id_input_t[0], $pair.next_id_input_t[-1]]
      + ($block.lanes | map(.asked_source_slot))
  | @tsv
' "$packet/receipt.json")"
read -r -a coordinates <<< "$coords"
mkdir -m 700 -- "$out"
rustc --edition 2021 -D warnings "$unit/source_credit.rs" -o "$out/source-credit"
"$out/source-credit" "${coordinates[@]}" | tee "$out/receipt.txt"
(
  cd "$out"
  sha256sum receipt.txt source-credit > members.sha256
  sha256sum -c --quiet members.sha256
)
