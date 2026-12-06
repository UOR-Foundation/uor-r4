#!/usr/bin/env bash
# claude-506 E11 on Wick's RTX 4090. Arms: A = head (E10 + --warmup-tokens), B = A + __launch_bounds__(256,2).
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_89
C=$HOME/work/claude/c506; S=$C/run.status; K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4
export CARGO_TARGET_DIR=$C/target TMPDIR=$C/tmp; mkdir -p $C/tmp
echo "start $(date -u +%FT%TZ) nvcc=$(nvcc --version | tail -1)" > $S
rm -rf $C/srcB; cp -a $C/srcA $C/srcB
F=$C/srcB/$K/src/butterfly_kernels_v4.cu
sed -i 's/^extern "C" __global__ void bfy_v4_batch_fwd_bwd_kernel(/extern "C" __global__ void __launch_bounds__(256, 2) bfy_v4_batch_fwd_bwd_kernel(/' $F
echo "B attr lines: $(grep -c '__launch_bounds__(256, 2) bfy_v4_batch_fwd_bwd_kernel' $F)" >> $S
b() { ( cd $C/src$1/$K && CARGO_TARGET_DIR=$C/target$1 cargo build --release --features cuda --bin butterfly-v4 ) > $C/build$1.log 2>&1
  echo "build$1 exit $? $(date -u +%FT%TZ)" >> $S; cp $C/target$1/release/butterfly-v4 $C/bin$1 && sha256sum $C/bin$1 >> $S; }
b A; b B
for A in A B; do grep -q "build$A exit 0" $S || { echo "BUILD $A FAILED" >> $S; exit 1; }; done
BASE=$(cat $HOME/work/claude/e2/gprof/argv.txt)
q() { nvidia-smi --query-gpu=clocks.sm,temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader; nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader; cat /proc/loadavg; }
run() { # name arm batch lr tokens warmup seed
  local N=$1 A=$2 BS=$3 LR=$4 TK=$5 WU=$6 SEED=$7 O=$C/runs/$1; mkdir -p $O/snap
  local ARGS=$(echo "$BASE" | sed -e "s#--batch 64#--batch $BS#" -e "s#--seed 20261128#--seed $SEED#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $TK#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#" -e "s#--lr-q8 8192#--lr-q8 $LR#")
  [ "$WU" != - ] && ARGS="$ARGS --warmup-tokens $WU"
  while [ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]; do echo "$N waiting: GPU busy $(date -u +%FT%TZ)" >> $S; sleep 60; done
  echo "$ARGS" > $O/argv.txt
  { echo "before:"; q; } > $O/gpu.txt
  ( cd $O && time $C/bin$A $ARGS ) > $O/plain.log 2>&1; local rc=$?
  { echo "after:"; q; } >> $O/gpu.txt
  local secs=$(grep -o "stage 1 DONE in [0-9]*s" $O/plain.log | grep -o "[0-9]*s" | tr -d s)
  echo "$N arm=$A batch=$BS lr=$LR tok=$TK wu=$WU seed=$SEED rc=$rc done_s=$secs $(grep -o 'win_last=[0-9]*' $O/plain.log | tail -1) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(grep -o 'lr_q8=[0-9]*' $O/plain.log | sort -u | tr '\n' ' ') model=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) $(date -u +%FT%TZ)" >> $S
}
L=13107200; W=6553600
run idA256 A 256 8192 3276800 - 20261128
run idB256 B 256 8192 3276800 - 20261128
run LA64s1 A 64 8192 $L $W 20261128
for LR in 8192 16384 32768; do run LB256lr${LR}s1 B 256 $LR $L $W 20261128; done
run LA64s2 A 64 8192 $L $W 20261129
echo "seed1 done $(date -u +%FT%TZ)" >> $S
