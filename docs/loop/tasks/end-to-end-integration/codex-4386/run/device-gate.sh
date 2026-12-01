#!/usr/bin/env bash
# Source this file from the bound launcher. Tests provide a stand-in nvidia-smi.
valid_uuid() {
    [[ $1 =~ ^GPU-[[:xdigit:]]{8}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{12}$ ]]
}

device_gate() {
    local smi=$1 uuid=$2 record processes
    valid_uuid "$uuid" || return 64
    record=$("$smi" -i "$uuid" --query-gpu=name,uuid,compute_cap,memory.used,driver_version --format=csv,noheader,nounits) || return 89
    awk -F, -v id="$uuid" '
        { for (i=1;i<=NF;i++) gsub(/^[[:space:]]+|[[:space:]]+$/,"",$i)
          if (NF!=5 || $1!="NVIDIA GeForce RTX 4090" || $2!=id || $3!="8.9" ||
              $4 !~ /^[0-9]+$/ || $4+0>32 || $5 !~ /^[0-9]+\.[0-9.]+$/) exit 1 }
        END { if (NR!=1) exit 1 }
    ' <<<"$record" || return 65
    processes=$("$smi" -i "$uuid" --query-compute-apps=pid --format=csv,noheader,nounits) || return 89
    [[ -z $processes ]] || return 75
    printf '%s\n' "$record"
}
