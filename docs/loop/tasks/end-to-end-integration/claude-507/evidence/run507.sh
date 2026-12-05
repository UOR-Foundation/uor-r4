#!/usr/bin/env bash
# claude-507 G4 on vast-64285608: A (main + claude-504) vs B (this unit), batch 64, 3 pairs, then B with
# claude-506's batch 256 + launch-bounds probe is NOT run here (separate unit).
set -uo pipefail
C=/workspace/c507; S=$C/run.status
until [ -f $C/inputs.ok ]; do sleep 15; done
until grep -q "^done" $C/build.status; do sleep 15; done
echo "start $(date -u +%FT%TZ)" > $S
BASE=$(sed -e "s#/mnt/plexpool#$C/in/mnt/plexpool#g" -e "s#/home/callard/work/claude/c453#$C/in/home/callard/work/claude/c453#g" $C/in/home/callard/work/claude/e2/gprof/argv.txt)
q() { nvidia-smi --query-gpu=clocks.sm,temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader; nvidia-smi --query-compute-apps=pid,used_memory --format=csv,noheader; }
run() { local N=$1 A=$2 O=$C/runs/$1; mkdir -p $O/snap
  local ARGS=$(echo "$BASE" | sed -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  echo "$ARGS" > $O/argv.txt; { echo "before:"; q; } > $O/gpu.txt
  ( cd $O && time $C/bin$A $ARGS ) > $O/plain.log 2>&1; local rc=$?
  { echo "after:"; q; } >> $O/gpu.txt
  echo "$N arm=$A rc=$rc $(grep -o 'stage 1 DONE in [0-9]*s' $O/plain.log | tail -1 | tr ' ' _) $(grep -o 'win_last=[0-9]*' $O/plain.log | tail -1) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(grep -o 'givens_table_stale=[0-9]*' $O/plain.log | tail -1) model=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) steps=$(sha256sum $O/steps.log | cut -c1-16) $(date -u +%FT%TZ)" >> $S
}
for p in 1 2 3; do run p${p}A A; run p${p}B B; done
echo "done $(date -u +%FT%TZ)" >> $S
