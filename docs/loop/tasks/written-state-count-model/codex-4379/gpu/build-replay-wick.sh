#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick ]]
cd -- "$(dirname -- "$(realpath -- "$0")")"
test ! -e replay
/usr/local/cuda/bin/nvcc -std=c++17 -O2 -gencode arch=compute_89,code=sm_89 -o replay replay.cu
sha256sum replay.cu build-replay-wick.sh run-replay-wick.sh wick-lease.sh replay > replay-build.sha256
