#!/usr/bin/env bash
# Sourced after the caller enables strict shell mode.
runs=/mnt/plexpool/uor-r4-corpus/runs
original="$runs/20261127-codex-grounded-interval"
measured="$original/gpu-v1/measured"
cuda_sha=de7b4283470b0de63911cd5f0e4eb507952f4b3c69f7584133a50ae36fdfd044
image_sha=968c8588233cf54abc474e2769758806b6da9e5b87ac402a05364247befe992a

check_sha() {
    printf '%s  %s\n' "$1" "$2" | sha256sum --strict --status -c -
}

sha() {
    sha256sum "$1" | cut -d ' ' -f 1
}

verify() {
    (cd "$1" && sha256sum --strict --status -c members.sha256)
}

dual_feature_wire() {
    # The sealed 4337 wire requires geometry and count records for every case.
    # The copied records are shape adapters only. Only geometry is fitted.
    jq -ce '
        if .arm == "geometry" and (.case_id | type == "string" and length > 0) then
            ., (.arm = "count")
        else error("expected one geometry row per case") end
    ' "$1"
}

seal() {
    find . -type f ! -name members.sha256 -print0 |
        LC_ALL=C sort -z | xargs -0 sha256sum > members.sha256
    verify .
}
