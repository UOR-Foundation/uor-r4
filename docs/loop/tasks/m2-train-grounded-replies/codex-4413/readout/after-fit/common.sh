#!/usr/bin/env bash
WICK_RUNS=/mnt/plexpool/uor-r4-corpus/runs
READOUT="$WICK_RUNS/private-kv-linear-five-arm-v2.oXAmoa8Z"
READOUT_MEMBERS=1dae1e78e482f0eaeff52e0d962711f6d71ab3391d63addbed9f44adbc71fdef
FIT_SOURCE="$WICK_RUNS/private-real-kv-fitter-v2.1.FSQonpvR"
FIT_MEMBERS=a2713d5b00fea64365e4367ee39ebc6c3dfc1a878c3a377cf759fff78771dccc
GRADER_STAGE="$WICK_RUNS/private-73-single-source-grade.aeaTXPqV"
GRADER_MEMBERS=101a60edafb3fcf103a1b223b099c514d8718ad02eb9990d3bf7a1bfdffaf151
TOKENIZER="$WICK_RUNS/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json"
TOKENIZER_SHA=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
PARENT_SHA=0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b
FITTED_ARMS=(stock-unmasked zero-redirection omit-asked omit-rival)

fail(){ printf '%s\n' "$*" >&2; return 1; }
hash(){ local sha; sha=$(sha256sum -- "$1") || return; printf '%s\n' "${sha%% *}"; }
pin(){
    local path=$1 digest=$2
    [[ $digest =~ ^[0-9a-f]{64}$ && -f "$path" && "$path" == "$(realpath -- "$path")" ]] &&
        [[ "$(hash "$path")" == "$digest" ]] || fail "file identity failed: $path"
}
verify_stage(){ pin "$1/members.sha256" "$2" && (cd "$1" && sha256sum --strict --quiet -c members.sha256); }
direct_child(){ [[ "$(dirname -- "$1")" == "$WICK_RUNS" && "$(realpath -m -- "$1")" == "$1" ]]; }
file_pin(){
    jq -cn --arg path "$1" --arg sha "$2" '{path:$path,sha256:$sha}'
}

fit_names(){
    printf '%s\n' exit-code authorization.go.json authorization.fit.json cross-arm.json
    local arm
    for arm in "${FITTED_ARMS[@]}"; do
        printf '%s\n' "$arm/summary.json" "$arm/steps.jsonl" "$arm/checkpoint.bin"
    done
}

# This manifest may be retained outside the already completed run. Paths in it
# are rooted in FIT_RUN. Only canonical, unique regular members are accepted.
verify_fit_receipt(){
    local run="$1" manifest="$2" expected="$3"
    local line digest rel
    local -A seen=()
    pin "$manifest" "$expected" || return
    while IFS= read -r line || [[ -n "$line" ]]; do
        [[ "$line" =~ ^([0-9a-f]{64})[[:space:]][[:space:]]((\./)?[[:alnum:]_.-]+(/[[:alnum:]_.-]+)*)$ ]] ||
            { fail 'malformed fit receipt member'; return 1; }
        digest=${BASH_REMATCH[1]}; rel=${BASH_REMATCH[2]#./}
        [[ "/$rel/" != *'/../'* && "/$rel/" != *'/./'* && -z "${seen[$rel]+present}" ]] ||
            { fail 'unsafe or duplicate fit receipt member'; return 1; }
        pin "$run/$rel" "$digest" || return
        seen[$rel]=1
    done < "$manifest"
    while IFS= read -r rel; do
        [[ -n "${seen[$rel]+present}" ]] || { fail "missing fit receipt member: $rel"; return 1; }
    done < <(fit_names)
}
