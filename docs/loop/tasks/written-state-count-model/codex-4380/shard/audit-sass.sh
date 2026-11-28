#!/usr/bin/env bash
set -euo pipefail
[[ $# -ge 1 && $# -le 2 ]]
here=$(dirname -- "$(realpath -- "$0")")
/usr/local/cuda/bin/cuobjdump --dump-sass "$1" | awk -v kind="${2:-shard}" -f "$here/integer-sass.awk"
