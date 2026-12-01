#!/usr/bin/env bash
# Independently verify the returned state rows, both executable receipts and input pins.
set -euo pipefail
[[ $# == 1 ]] || { echo 'usage: verify-capture.sh ARCHIVED_PHASE' >&2; exit 64; }
cd "$1"
[[ $(cat phase.exit) == 0 ]]
sha256sum --strict --status -c RESULT_SHA256
(cd capture-inputs && sha256sum --strict --status -c members.sha256 && sha256sum --strict --status -c ../frozen-capture-pins.sha256)
cd captured
sha256sum --strict --status -c COMPLETE
sha256sum --strict --status -c members.sha256
cmp physical.jsonl portable.jsonl
sha=$(sha256sum physical.jsonl | cut -d' ' -f1)
for backend in portable physical; do
    expected=portable
    [[ $backend != physical ]] || expected=cuda_sm89
    jq -e -s --arg expected "$expected" --arg sha "$sha" '
        length==1 and (.[0] |
          .schema=="uor-r4.v3-occurrence-capture-receipt/1" and .backend==$expected and
          .cases==287 and .candidate_positions==37624 and .query_positions==287 and
          .output_sha256==$sha and
          .input_sha256=="3e867f85e9fd569862fa663cc6dba640b321f8734d996f41061565df846f326e" and
          .checkpoint_sha256=="16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add" and
          .tokenizer_sha256=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" and
          (if .backend=="cuda_sm89" then .cuda.gpu|contains("4090") else .cuda==null end) and
          (if .backend=="cuda_sm89" then .cuda.compute_capability==[8,9] and
            .cuda.cubin_sha256=="8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713"
           else true end))' "$backend.receipt" >/dev/null
done
jq -nc --arg state_sha256 "$sha" '{state_sha256:$state_sha256,prompts:287,candidates:37624,queries:287,portable_cuda_equal:true}'
