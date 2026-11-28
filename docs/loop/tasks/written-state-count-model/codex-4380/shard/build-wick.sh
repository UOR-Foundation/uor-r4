#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick ]]
cd -- "$(dirname -- "$(realpath -- "$0")")"
test ! -e shard
/usr/local/cuda/bin/nvcc -std=c++17 -O2 -gencode arch=compute_89,code=sm_89 -o shard shard.cu
bash audit-sass.sh shard
sha256sum shard.cu audit-sass.sh integer-sass.awk build-wick.sh run-wick.sh shard > shard-build.sha256
