#!/usr/bin/env bash
# claude-508 E13 build: C=workdir (holds src508.tgz). Arms: A = PR 4559 head c0a4a79; B = A + __launch_bounds__(256,2).
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_89
C=${C:?}; S=$C/build.status; K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4
export TMPDIR=$C/tmp; mkdir -p $C/tmp $C/srcA
echo "start $(date -u +%FT%TZ) nvcc=$(nvcc --version | tail -1) src=$(sha256sum $C/src508.tgz | cut -c1-16)" > $S
tar xzf $C/src508.tgz -C $C/srcA
rm -rf $C/srcB; cp -a $C/srcA $C/srcB
F=$C/srcB/$K/src/butterfly_kernels_v4.cu
sed -i 's/^extern "C" __global__ void bfy_v4_batch_fwd_bwd_kernel(/extern "C" __global__ void __launch_bounds__(256, 2) bfy_v4_batch_fwd_bwd_kernel(/' $F
echo "B attr lines: $(grep -c '__launch_bounds__(256, 2) bfy_v4_batch_fwd_bwd_kernel' $F)" >> $S
for a in A B; do
  ( cd $C/src$a/$K && CARGO_TARGET_DIR=$C/target$a cargo build --release --features cuda --bin butterfly-v4 ) > $C/build$a.log 2>&1
  echo "build$a exit $? $(date -u +%FT%TZ)" >> $S; cp $C/target$a/release/butterfly-v4 $C/bin$a && sha256sum $C/bin$a >> $S
done
