#!/usr/bin/env bash
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_89
C=/workspace/c503; S=$C/build.status; echo "start $(date -u +%FT%TZ) nvcc=$(nvcc --version | tail -1)" > $S
for A in A B; do
  D=$C/src$A/docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4
  ( cd $D && cargo build --release --features cuda --bin butterfly-v4 ) > $C/build$A.log 2>&1; echo "build$A exit $? $(date -u +%FT%TZ)" >> $S
  cp $D/target/release/butterfly-v4 $C/bin$A && sha256sum $C/bin$A >> $S
  nvcc -arch=sm_89 -O3 -cubin -Xptxas -v -x cu $D/src/butterfly_kernels_v4.cu -o $C/k$A.cubin 2>&1 | grep -A2 "entry function .bfy_v4_" > $C/ptxas$A.txt
done
echo "done $(date -u +%FT%TZ)" >> $S
