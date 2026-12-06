#!/usr/bin/env bash
# qwin.sh STEPS_LOG K : supervised-token-weighted mean loss_q15 over the last K step lines.
grep '^step ' "$1" | tail -n "$2" | awk '{l+=$4*$6; s+=$6} END {printf "%d %d %d\n", l/s, s, NR}'
