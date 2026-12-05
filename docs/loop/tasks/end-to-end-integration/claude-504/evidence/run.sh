#!/usr/bin/env bash
# claude-504 E10 runs (ORDER b5446fa8e). GPU 0: A/B pairs. GPU 1: gate 1, arms C and R.
set -uo pipefail
C=/workspace/c504; S=$C/run.status; I=/workspace/c499/in
until grep -q "^done" $C/build.status 2>/dev/null; do sleep 15; done
for A in A B C R; do grep -q "build$A exit 0" $C/build.status || { echo "BUILD $A FAILED" >> $S; exit 1; }; done
until [ -f $C/inputs.ok ]; do sleep 15; done
echo "start $(date -u +%FT%TZ)" >> $S
BASE=$(cat /workspace/c499/out/argv.txt)
q() { nvidia-smi --query-gpu=index,clocks.sm,clocks.mem,temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader; nvidia-smi --query-compute-apps=gpu_uuid,pid,used_memory --format=csv,noheader; }
run() { # name arm batch seed gpu
  local N=$1 A=$2 BS=$3 SEED=$4 G=$5 O=$C/runs/$1; mkdir -p $O/snap
  local ARGS=$(echo "$BASE" | sed -e "s#--batch 64#--batch $BS#" -e "s#--seed 20261128#--seed $SEED#" -e "s#/workspace/c499/out#$O#g")
  { echo "before:"; q; } > $O/gpu.txt
  ( time CUDA_VISIBLE_DEVICES=$G $C/bin$A $ARGS ) > $O/plain.log 2>&1; local rc=$?
  { echo "after:"; q; } >> $O/gpu.txt
  local secs=$(grep -o "stage 1 DONE in [0-9]*s" $O/plain.log | grep -o "[0-9]*s" | tr -d s)
  echo "$N arm=$A gpu=$G batch=$BS seed=$SEED rc=$rc done_s=$secs $(grep -o 'win_last=[0-9]*' $O/plain.log | tail -1) model=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(grep -o 'givens_table_stale=[0-9]*' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
}
( mkdir -p $C/runs; CUDA_VISIBLE_DEVICES=1 $C/binB givens-table-check > $C/runs/gate1.log 2>&1; echo "gate1 rc=$? $(cat $C/runs/gate1.log | tail -1)" >> $S
  run negC C 64 20261128 1; run rangeR R 64 20261128 1; echo "gpu1 done $(date -u +%FT%TZ)" >> $S ) &
for p in 1 2 3; do run p${p}A A 64 20261128 0; run p${p}B B 64 20261128 0; done
run b128A A 128 20261128 0; run b128B B 128 20261128 0
wait; echo "done $(date -u +%FT%TZ)" >> $S
