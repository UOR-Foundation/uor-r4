#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick ]]
cd -- "$(dirname -- "$(realpath -- "$0")")"
test ! -e emit
/usr/local/cuda/bin/nvcc -std=c++17 -O2 -gencode arch=compute_89,code=sm_89 -o emit emit.cu
sha256sum emit.cu build-wick.sh run-wick.sh wick-lease.sh emit > build.sha256
