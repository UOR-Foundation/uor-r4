#!/usr/bin/env bash
# Print a proposed GO on Wick. This script does not authorize or dispatch.
set -euo pipefail
umask 077
[[ $# == 4 ]] || { echo 'usage: prepare-go.sh STAGE ORDER SHEET NEW_OUTPUT' >&2; exit 2; }
runs=/mnt/plexpool/uor-r4-corpus/runs
stage=$(realpath "$1")
order=$(realpath "$2")
sheet=$(realpath "$3")
out=$4
[[ $(dirname "$stage") == "$runs" && $(basename "$stage") == private-4420-full-prior.* ]]
[[ $(dirname "$out") == "$runs" && $(basename "$out") == codex-4420-full-prior-* && ! -e $out ]]
(cd "$stage" && sha256sum --check --strict --status members.sha256)

pin() {
    local path sha
    path=$(realpath "$1")
    sha=$(sha256sum "$path" | cut -d ' ' -f 1)
    jq -n --arg path "$path" --arg sha256 "$sha" '{path:$path,sha256:$sha256}'
}

jq -n --arg out "$out" \
    --argjson stage_members "$(pin "$stage/members.sha256")" \
    --argjson order "$(pin "$order")" \
    --argjson sheet "$(pin "$sheet")" \
    --argjson p4 "$(pin "$runs/20261126-antigravity-p4-qual-r2/artifacts/p4.d11")" \
    --argjson tokenizer "$(pin "$runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json")" \
    --argjson fit_input "$(pin "$runs/codex-4417-writer-target-admission.Cznrkyir/packet/fit.input.jsonl")" \
    --argjson fit_truth "$(pin "$runs/codex-4417-writer-target-admission.Cznrkyir/packet/fit.truth.jsonl")" \
    --argjson registered_blind "$(pin "$runs/codex-4418-ordinary-packet.6jxiCAfj/blind.jsonl")" \
    --argjson parent_members "$(pin "$runs/codex-4418-writer-run-pod63229579-v6/members.sha256")" '{
        schema:"uor-r4.4420-full-prior-go/1", author:"codex",
        gpu_uuid_hex:"7c813ad02151bb1d5efba3340b9a6a41", $out,
        $stage_members,$order,$sheet,$p4,$tokenizer,$fit_input,$fit_truth,$registered_blind,$parent_members
    }'
