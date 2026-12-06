#!/usr/bin/env bash
# claude-513 step 1: build the side-build kernel with per-stage clock counters, then run d512 l10 and d1024 l6 sk64 at batch 64 (10 steps each).
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_89
C=$HOME/work/claude/c512; S=$C/status; K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4
export TMPDIR=$C/tmp; mkdir -p $C/tmp $C/runs
echo "start $(date -u +%FT%TZ) nvcc=$(nvcc --version | tail -1)" > $S
rm -rf $C/src; cp -a $HOME/work/claude/c508/srcA $C/src
cp $C/butterfly_kernels_v4.cu $C/src/$K/src/butterfly_kernels_v4.cu
( cd $C/src/$K && CARGO_TARGET_DIR=$C/target cargo build --release --features cuda --bin butterfly-v4 ) > $C/build.log 2>&1
echo "build exit $? $(date -u +%FT%TZ)" >> $S
cp $C/target/release/butterfly-v4 $C/binP; sha256sum $C/binP >> $S
BASE=$(cat $HOME/work/claude/c508/argv-base.txt)
run() { # name batch tokens big
  N=$1; BS=$2; TK=$3; BIG=$4; O=$C/runs/$N; mkdir -p $O/snap
  ARGS=$(echo "$BASE" | sed -e "s#--batch 64#--batch $BS#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $TK#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  if [ "$BIG" = big ]; then ARGS=$(echo "$ARGS" | sed -e "s#--dim 512#--dim 1024#" -e "s#--layers 10#--layers 6#" -e "s#--pkm-sub-keys 32#--pkm-sub-keys 64#" -e "s#--attn-layers [^ ]*##" -e "s#--exit-head [^ ]*##" -e "s#--kv-trunk-grad##"); fi
  while [ -n "$(nvidia-smi -i 0 --query-compute-apps=pid --format=csv,noheader)" ]; do echo "$N waiting: GPU busy $(date -u +%FT%TZ)" >> $S; sleep 60; done
  echo "$ARGS" > $O/argv.txt
  ( cd $O && export CUDA_VISIBLE_DEVICES=0 && $C/binP $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "$N rc=$rc $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) prof_lines=$(grep -c '^PROF' $O/plain.log) $(date -u +%FT%TZ)" >> $S
}
run p512 64 655360 small
run p1024 64 655360 big
echo "done $(date -u +%FT%TZ)" >> $S
