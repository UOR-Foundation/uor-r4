#!/usr/bin/env bash
# claude-503 E9: pre-registered A/B (ORDER 1cb764342). Waits for both builds.
set -uo pipefail
C=/workspace/c503; S=$C/run.status; I=/workspace/c499/in
until grep -q "^done" $C/build.status 2>/dev/null; do sleep 15; done
grep -q "buildA exit 0" $C/build.status && grep -q "buildB exit 0" $C/build.status || { echo "BUILD FAILED" > $S; exit 1; }
echo "start $(date -u +%FT%TZ)" > $S
BASE=$(cat /workspace/c499/out/argv.txt)
q() { nvidia-smi --query-gpu=clocks.sm,clocks.mem,temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader; nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader; }
run() { # name arm batch seed
  local N=$1 A=$2 BS=$3 SEED=$4 O=$C/runs/$1; mkdir -p $O/snap
  local ARGS=$(echo "$BASE" | sed -e "s#--batch 64#--batch $BS#" -e "s#--seed 20261128#--seed $SEED#" -e "s#/workspace/c499/out#$O#g")
  { echo "before:"; q; } > $O/gpu.txt
  ( time $C/bin$A $ARGS ) > $O/plain.log 2>&1; local rc=$?
  { echo "after:"; q; } >> $O/gpu.txt
  local secs=$(grep -o "stage 1 DONE in [0-9]*s" $O/plain.log | grep -o "[0-9]*s" | tr -d s)
  local loss=$(grep -o "win_last=[0-9]*" $O/plain.log | tail -1)
  local msha=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16)
  echo "$N arm=$A batch=$BS seed=$SEED rc=$rc done_s=$secs $loss model=$msha $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
}
for p in 1 2 3; do run p${p}A A 64 20261128; run p${p}B B 64 20261128; done
run b128A A 128 20261128; run b128B B 128 20261128
run b256A A 256 20261128; run b256B B 256 20261128
run negA A 64 20261129
echo "done $(date -u +%FT%TZ)" >> $S
