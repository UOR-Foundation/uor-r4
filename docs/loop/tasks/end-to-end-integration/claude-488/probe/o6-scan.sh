#!/usr/bin/env bash
# [claude] claude-488 instrument gate 1(b): O6 on the cubin the rebuilt training binary embeds (build.rs: nvcc -cubin
# -arch=sm_89 -O3), plus PTX from the same source and flags. Same scan as claude-485 (`ptx-scan`).
set -Eeuo pipefail
C=$HOME/work/claude/c488; O=$C/gate/o6; mkdir -p "$O"
export PATH=/usr/local/cuda/bin:$PATH TMPDIR=$C/tmp
K=$C/src/docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/src/butterfly_kernels_v4.cu
CUBIN=$(find $C/target-cuda/release/build -name 'butterfly_kernels_v4.sm_89.cubin' | head -1)
nvcc -ptx -arch=sm_89 -O3 -x cu "$K" -o "$O/kernel.sm_89.ptx"
cuobjdump -sass "$CUBIN" > "$O/kernel.sm_89.sass"
cuobjdump -res-usage "$CUBIN" > "$O/kernel.sm_89.res"
sha256sum "$K" "$CUBIN" "$O"/kernel.sm_89.* > "$O/inputs.sha256"
$C/target-cuda/release/butterfly-v4 ptx-scan --ptx "$O/kernel.sm_89.ptx" --sass "$O/kernel.sm_89.sass" \
  --res "$O/kernel.sm_89.res" --out "$O/o6.json" \
  --kernels bfy_v4_batch_fwd_bwd_kernel,bfy_v4_adamw_update_kernel,bfy_v4_eval_records_kernel
