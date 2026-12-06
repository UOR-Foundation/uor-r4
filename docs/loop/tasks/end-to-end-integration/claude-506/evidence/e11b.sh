#!/usr/bin/env bash
# claude-506 follow-on on Wick: (1) seed-2 confirm of the seed-1 winner lr 32768 at batch 256;
# (2) coordinator 23:51Z check at dim 1024, 6 layers, PKM sub-keys 64 (no attention layers):
# E10 identity vs the pre-E10 c488 binary at batch 64, and E11 identity + tok/s at batch 256.
set -uo pipefail
C=$HOME/work/claude/c506; S=$C/run.status
until grep -q "^seed1 done" $S; do sleep 20; done
BASE=$(cat $HOME/work/claude/e2/gprof/argv.txt)
cp /home/callard/work/claude/c488/target-cuda/release/butterfly-v4 $C/binPRE; echo "binPRE $(sha256sum $C/binPRE | cut -c1-16)" >> $S
q() { nvidia-smi --query-gpu=clocks.sm,temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader; nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader; cat /proc/loadavg; }
run() { # name arm batch lr tokens warmup seed shape
  local N=$1 A=$2 BS=$3 LR=$4 TK=$5 WU=$6 SEED=$7 SH=$8 O=$C/runs/$1; mkdir -p $O/snap
  local ARGS=$(echo "$BASE" | sed -e "s#--batch 64#--batch $BS#" -e "s#--seed 20261128#--seed $SEED#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $TK#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#" -e "s#--lr-q8 8192#--lr-q8 $LR#")
  if [ "$SH" = big ]; then ARGS=$(echo "$ARGS" | sed -e "s#--dim 512#--dim 1024#" -e "s#--layers 10#--layers 6#" -e "s#--pkm-sub-keys 32#--pkm-sub-keys 64#" -e "s#--attn-layers [^ ]*##" -e "s#--exit-head [^ ]*##" -e "s#--kv-trunk-grad##"); fi
  [ "$WU" != - ] && ARGS="$ARGS --warmup-tokens $WU"
  while [ -n "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)" ]; do echo "$N waiting: GPU busy $(date -u +%FT%TZ)" >> $S; sleep 30; done
  echo "$ARGS" > $O/argv.txt
  { echo "before:"; q; } > $O/gpu.txt
  ( cd $O && time $C/bin$A $ARGS ) > $O/plain.log 2>&1; local rc=$?
  { echo "after:"; q; } >> $O/gpu.txt
  echo "$N arm=$A batch=$BS lr=$LR tok=$TK wu=$WU seed=$SEED shape=$SH rc=$rc $(grep -o 'stage 1 DONE in [0-9]*s' $O/plain.log | tail -1 | tr ' ' _) $(grep -o 'win_last=[0-9]*' $O/plain.log | tail -1) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) model=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) steps=$(grep '^step' $O/steps.log 2>/dev/null | sha256sum | cut -c1-16) $(date -u +%FT%TZ)" >> $S
}
run LB256lr32768s2 B 256 32768 13107200 6553600 20261129 std
echo "seed2 done $(date -u +%FT%TZ)" >> $S
run bigPRE64 PRE 64 8192 1310720 - 20261128 big
run bigA64 A 64 8192 1310720 - 20261128 big
run bigA256 A 256 8192 1310720 - 20261128 big
run bigB256 B 256 8192 1310720 - 20261128 big
echo "big done $(date -u +%FT%TZ)" >> $S
