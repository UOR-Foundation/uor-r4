#!/usr/bin/env bash
set -euo pipefail
umask 077
stage=$(dirname "$(realpath "$0")")
R=/mnt/plexpool/uor-r4-corpus/runs
reg="$R/private-73-real-kv-registration.p8g8TjBw"
rp=95ff39930be35fb5e3fab83179c111ab73e69b737ba058ff09323af9d15bef40
initial=$(sha256sum -- "$reg/members.sha256")
[[ "${initial%% *}" == "$rp" ]]
(cd "$reg" && sha256sum --strict --quiet -c members.sha256)
source "$reg/release-common.sh"
readout="$R/private-kv-linear-five-arm-v2.oXAmoa8Z"
readout_pin=1dae1e78e482f0eaeff52e0d962711f6d71ab3391d63addbed9f44adbc71fdef
as_json_pin(){
    local h
    h=$(hash "$1")
    pin "$1" "$h"
    jq -cn --arg path "$1" --arg sha "$h" '{path:$path,sha256:$sha}'
}
[[ $(hostname -s) == wick ]]
case "${1:-}" in
    train)
        [[ $# == 6 ]] || { echo 'train GRAD_RUN GRAD_MEMBERS_SHA ISSUER AUTHOR FRESH_OUT' >&2; exit 2; }
        [[ "$(dirname "$2")" == "$R" ]]
        check_grad "$2" "$3" "$rp"
        require_new_out "$6"
        [[ -n "$4" && -n "$5" ]]
        sealed "$FITTER" "$FITTER_STAGE"
        parent="$R/codex-4408-crossed-facts.s1RaxY3d/run-v1/crossed/fit/checkpoint.bin"
        p="$R/codex-4411-natural-credit.nbwttXcj"
        packet="$p/packet-stage-v1/packet/members.sha256"
        candidates="$p/run-v4/census/private-candidates.jsonl"
        tok="$R/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json"
        pin "$parent" 0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b
        pin "$packet" da32842570930d568c26a83349baf61d96001840583041dd0adbb3de722f95a5
        pin "$candidates" 971820aa634ca3bb97858ecdd39ec10881e51dc7a9704f2952cb9951fd4a0cbd
        pin "$tok" a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
        jq -n --arg issuer "$4" --arg author "$5" --arg out "$6" --arg stock "$STOCK" --arg omission "$OMIT" --arg gpu "$GPU" \
          --argjson bin "$(as_json_pin "$FITTER/target/device/release/v4-real-kv-fitter")" \
          --argjson host "$(as_json_pin "$FITTER/target/host/release/v4-real-kv-fitter")" \
          --argjson launcher "$(as_json_pin "$FITTER/dispatch.sh")" --argjson src "$(as_json_pin "$FITTER/source-closure.sha256")" \
          --argjson finite "$(as_json_pin "$2/physical-capture.json")" --argjson parent "$(as_json_pin "$parent")" \
          --argjson packet "$(as_json_pin "$packet")" --argjson candidates "$(as_json_pin "$candidates")" --argjson tok "$(as_json_pin "$tok")" '
          {schema:"uor-r4.real-kv-go/2",scope:"real-wick-device",decision:"PROPOSED-NOT-AUTHORIZED",issued_by:$issuer,
           fitter_author:$author,binary:$bin,host_verifier:$host,launcher:$launcher,sources:$src,finite:$finite,
           parent:$parent,packet_members:$packet,candidates:$candidates,tokenizer:$tok,stock_cubin:$stock,omission_cubin:$omission,
           device:$gpu,optimizer:"write",sweeps:32,plans:["stock-unmasked","zero-redirection","omit-asked","omit-rival"],out:$out}'
        ;;
    chain)
        [[ $# == 8 ]] || { echo 'chain GO GO_SHA FIT FIT_SHA GRAD_RUN GRAD_MEMBERS_SHA REVIEWED_ADDENDUM_SHA' >&2; exit 2; }
        pin "$2" "$3"; pin "$4" "$5"
        sealed "$stage" "$8"
        [[ "$(dirname "$6")" == "$R" ]]
        check_grad "$6" "$7" "$rp"
        check_seq "$SEQ_RUN" "$SEQ_RUN_SHA"
        sealed "$readout" "$readout_pin"
        [[ $(jq -er '.finite.path' "$2") == "$6/physical-capture.json" &&
           $(jq -er '.finite.sha256' "$2") == "$(hash "$6/physical-capture.json")" ]]
        host="$FITTER/target/host/release/v4-real-kv-fitter"
        bin="$FITTER/target/device/release/v4-real-kv-fitter"
        "$host" check-release "$2" "$3" "$4" "$5" "$bin" "$FITTER/dispatch.sh" >/dev/null
        reviewer=$(jq -er .reviewer "$4")
        jq -n --arg reviewer "$reviewer" --arg reg "$rp" --arg addendum "$8" \
          --argjson go "$(as_json_pin "$2")" --argjson fit "$(as_json_pin "$4")" \
          --argjson seq "$(as_json_pin "$SEQ_RUN/members.sha256")" \
          --argjson grad "$(as_json_pin "$6/members.sha256")" \
          --argjson readout "$(as_json_pin "$readout/members.sha256")" '
          {schema:"uor-r4.73-real-kv-chain-review/1",issue:73,disposition:"PROPOSED-NOT-AUTHORIZED",
           reviewer:$reviewer,registration_members_sha256:$reg,addendum_members_sha256:$addendum,
           train_go:$go,train_fit:$fit,sequential_members:$seq,gradient_members:$grad,readout_members:$readout}'
        ;;
    *) exit 2;;
esac
