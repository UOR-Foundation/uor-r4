#!/usr/bin/env bash
# Summarize the already verified Wick readback without altering its custody.
set -euo pipefail
export LC_ALL=C
[[ $# == 1 ]] || { echo 'usage: summarize-shard-times.sh VERIFIED_FIT_ROOT' >&2; exit 64; }
root=$(realpath -e "$1")
here=$(dirname "$(realpath "$0")")
(
    cd "$root/fit"
    cmp SEALED ../COMPLETE
    printf '%s  members.sha256\n' "$(<SEALED)" | sha256sum --strict --status -c -
    awk '$2 == "./work.tsv" {print; n++} END {if (n != 1) exit 1}' members.sha256 |
        sha256sum --strict --status -c -
)
awk -f "$here/shard-time.awk" "$root/fit/work.tsv" "$root/shards"/s*/gpu.log
