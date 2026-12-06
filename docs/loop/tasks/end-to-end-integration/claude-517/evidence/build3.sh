#!/usr/bin/env bash
# usage: build2.sh NAME  (expects $C/NAME.cu); builds $C/bin-NAME
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_${ARCH:-89}
C=$HOME/work/claude/c515w; K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4; N=$1
export TMPDIR=$C/tmp
W=$C/src-$N; rm -rf $W; cp -a $HOME/work/claude/c508/srcA $W
cp $C/$N.cu $W/$K/src/butterfly_kernels_v4.cu; cp $C/cuda_backend.rs $W/$K/src/
cd $W/$K && CARGO_TARGET_DIR=$C/target-$N-${ARCH:-89} cargo build --release --features cuda --bin butterfly-v4 > $C/build-$N.log 2>&1; echo "exit $?" > $C/build-$N.status
cp $C/target-$N-${ARCH:-89}/release/butterfly-v4 $C/bin-$N-${ARCH:-89}; sha256sum $C/bin-$N-${ARCH:-89} >> $C/build-$N.status
