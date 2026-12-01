#!/usr/bin/env bash

artifact_sha(){
    local line
    line=$(sha256sum -- "$1") || return
    printf '%s\n' "${line%% *}"
}

pinned_file(){
    local actual
    [[ -f "$1" && "$2" =~ ^[0-9a-f]{64}$ ]] || return 1
    actual=$(artifact_sha "$1") || return
    [[ "$actual" == "$2" ]]
}

verify_host(){
    local stage=$1 expected_members=$2 go=$3 go_sha=$4 fit=$5 fit_sha=$6 host=$7 expected_host
    local manifest="$stage/members.sha256"
    pinned_file "$manifest" "$expected_members" || return
    pinned_file "$go" "$go_sha" || return
    pinned_file "$fit" "$fit_sha" || return
    (cd "$stage" && sha256sum --strict --quiet -c "$manifest") || return
    [[ $(realpath -- "$host") == "$host" && -x "$host" ]] || return 1
    expected_host=$(artifact_sha "$host") || return
    grep -Fx -- "$expected_host  target/host/release/v4-real-kv-fitter" "$manifest" >/dev/null || return
    jq -e --arg path "$host" --arg hash "$expected_host" '
        .schema == "uor-r4.real-kv-go/2" and .scope == "real-wick-device"
        and .host_verifier == {path:$path,sha256:$hash}
    ' "$go" >/dev/null || return
    jq -e --arg path "$host" --arg hash "$expected_host" --arg go "$go" --arg go_sha "$go_sha" '
        .schema == "uor-r4.real-kv-fit/2" and .scope == "real-wick-device"
        and .host_verifier == {path:$path,sha256:$hash}
        and .go == {path:$go,sha256:$go_sha}
    ' "$fit" >/dev/null
}

idle_compute_pids(){
    local pids
    pids=$(nvidia-smi -i "$1" --query-compute-apps=pid --format=csv,noheader,nounits) || return
    [[ -z "$pids" ]]
}
