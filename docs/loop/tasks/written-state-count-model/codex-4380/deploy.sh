#!/usr/bin/env bash
# Fixed-width fields let the real manifest participate in the byte budget before a table exists.
set -euo pipefail
[[ $# == 2 ]]
exposure=$1
table=$2
[[ "$exposure" =~ ^[a-f0-9]{64}$ && "$table" =~ ^[a-f0-9]{64}$ ]]
jq -cn --arg exposure "$exposure" --arg table "$table" \
   '{format:"UORESC01",table:"table.bin",table_sha256:$table,tokenizer:"tokenizer.json",
     tokenizer_sha256:"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
     train_manifest_sha256:$exposure,eos_id:1,order_limit:64}'
