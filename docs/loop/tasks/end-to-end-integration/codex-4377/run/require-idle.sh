#!/usr/bin/env bash
set -euo pipefail

if ! pids=$(nvidia-smi --query-compute-apps=pid --format=csv,noheader); then
    echo "Wick GPU process query failed" >&2
    exit 1
fi
if [[ -n "$pids" ]]; then
    echo "Wick GPU already has active compute processes" >&2
    exit 1
fi
