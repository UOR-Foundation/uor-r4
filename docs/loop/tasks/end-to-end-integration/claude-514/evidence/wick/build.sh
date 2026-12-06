#!/usr/bin/env bash
# claude-512 E14 build: baseline (main's kernel) and pair (E14 kernel) binaries from the same source tree.
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_89
C=$HOME/work/claude/c512b; S=$C/status; K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4
export TMPDIR=$C/tmp; mkdir -p $C/tmp $C/runs
echo "start $(date -u +%FT%TZ) nvcc=$(nvcc --version | tail -1)" > $S
rm -rf $C/srcBase $C/srcPair
cp -a $HOME/work/claude/c508/srcA $C/srcBase
cp -a $HOME/work/claude/c508/srcA $C/srcPair
cp $C/butterfly_kernels_v4.cu $C/srcPair/$K/src/butterfly_kernels_v4.cu
cp $C/cuda_backend.rs $C/srcPair/$K/src/cuda_backend.rs
( cd $C/srcBase/$K && CARGO_TARGET_DIR=$C/targetBase cargo build --release --features cuda --bin butterfly-v4 ) > $C/buildBase.log 2>&1 &
PB=$!
( cd $C/srcPair/$K && CARGO_TARGET_DIR=$C/targetPair cargo build --release --features cuda --bin butterfly-v4 ) > $C/buildPair.log 2>&1
echo "pair build exit $? $(date -u +%FT%TZ)" >> $S
wait $PB; echo "base build exit $? $(date -u +%FT%TZ)" >> $S
cp $C/targetBase/release/butterfly-v4 $C/binBase; cp $C/targetPair/release/butterfly-v4 $C/binPair
sha256sum $C/binBase $C/binPair >> $S
echo "done $(date -u +%FT%TZ)" >> $S
