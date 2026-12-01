#!/usr/bin/env bash
# Compute exact history-preserving batch count; no token or label payload opened.
set -euo pipefail
ledger=/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-matched-count-exposure/ledger/schedule.u64le
printf '%s  %s\n' 7959be41997caa92493f7b8da85a435a8fad72770eb8a3211f6f8db2c2bda392 "$ledger" | sha256sum --strict --status -c -
od -An -v -tu8 -w32 "$ledger" | awk '
    NF!=4 || $1!=int((NR-1)/128) || $2!=(NR-1)%128 || $4<2 || $4>257 {bad=1; exit}
    {if (rows+$4>32768){bins++;rows=0};rows+=$4;total+=$4;votes+=$4-1}
    END{if(bad || NR!=426590 || votes!=100045687)exit 1;print "parent_shards="bins+1,"parent_rows="total,"parent_targets="votes}
'
