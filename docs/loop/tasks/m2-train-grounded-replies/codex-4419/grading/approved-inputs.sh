#!/usr/bin/env bash
# Require receipt bytes and device image identities approved for the 4419 run.
set -euo pipefail
umask 077

pin() {
    printf '%s  %s\n' "$1" "$2" | sha256sum -c --strict --status -
}
if [[ $# == 1 && $1 == --finite ]]; then
    printf 'approved bytes\n' > approved.fixture
    printf 'unapproved bytes\n' > swapped.fixture
    approved=$(sha256sum approved.fixture | cut -d' ' -f1)
    pin "$approved" approved.fixture
    if pin "$approved" swapped.fixture; then
        exit 1
    fi
    printf '%s\n' 'approved input accepted and swapped actual input refused'
    exit 0
fi
[[ $# == 2 ]]
device=$1
ordinary=$2
runs=/mnt/plexpool/uor-r4-corpus/runs
source_stage=$runs/private-4419-cross-device.4wT218nx
binary=uor-source-writer-cross-device
device_go=7ff34e277045382ff87600d9e5e272f0581750d0ece00ad50edc8a8d13e1ebd1
device_fit=04561975ac85a4c86787357e8e89ac031700ee09802ccf53aa76c281628eec54
source_sha=368bca075bb55e28f582ed3b08af87060b1b40ba6a9128806892e531ef408472
binary_sha=660da53c4799dbc2f7abb6158687aca14fd37770572c47f3182f11f27f909d44
p4_cubin=7b12da42688cdd704ca042d1a0d928683ca21178eca124e011b2f58afeffaa74
writer_cubin=63cb9db2e9dbd65a030412945b0eee6303cc1aa27acda280516bd11e3a460536
source_cubin=813bf25bd0b453a4e7e7525130b3b99c1192cd444dbc949fdec65bbc8825aef2
client=$runs/private-4418-source-writer-client.Bn3bYQhg/release-target/release/uor-chat
{
    printf '%s  %s\n' "$device_go" "$device/GO.json" "$device_fit" "$device/FIT.json"
    printf '%s  %s\n' \
        26f063d00609bee7f3d842f9e7c62ee1da2429062df2e336e85fa9061b4cd7b4 "$ordinary/GO.json" \
        587c6869c7542f0d121af2c49ef1b35e013e6d268670236a54e70cb24d579d69 "$ordinary/FIT.json" \
        d8457e54838e57b1403ee33f30d1c3a0867b107d392238e7ebb9cccf61032edf "$ordinary/scope.json" \
        fd8433b1b12d0b91ea95d740fd1c67c470dd97eee754bc1e0a0de3fc6de2649c "$client"
    printf '%s  %s\n' "$source_sha" "$source_stage/members.sha256" "$binary_sha" "$source_stage/$binary"
    printf '%s  %s\n' \
        "$p4_cubin" "$source_stage/objects/p4.sm_89.cubin" \
        "$writer_cubin" "$source_stage/objects/source-writer.sm_89.cubin" \
        "$source_cubin" "$source_stage/objects/source_entry.sm_89.cubin" \
        0347248a0e4dde7daad1fc50334b96fc33129ca3da62cccabc4b1664ae09c5b2 "$source_stage/objects/lexical.sm_89.cubin"
} > approved-inputs.sha256
sha256sum -c --strict --status approved-inputs.sha256
if pin "$device_go" "$ordinary/GO.json"; then
    exit 1
fi
printf '%s\n' 'actual ordinary GO refused in place of the approved physical GO' > approved-role-swap-test.log
(cd "$source_stage" && sha256sum -c --strict --status members.sha256)
jq -e --slurpfile go "$device/GO.json" --arg p4 "$p4_cubin" --arg lexical "$writer_cubin" --arg source "$source_cubin" '
    .uuid==$go[0].gpu_uuid_hex and .sm==[8,9] and
    .binary==$go[0].binary and .stage_members==$go[0].stage_members and
    .cubins=={p4:$p4,lexical:$lexical,source:$source}
' "$device/replay.json" >/dev/null
