#!/usr/bin/env bash
# claude-508 E13 runner. Env: C=workdir, IN=input path prefix ("" on Wick), DEV=cuda device, Q=queue file.
# Queue lines: name arm batch lr tokens stages warmup seed
set -uo pipefail
C=${C:?}; IN=${IN:-}; DEV=${DEV:-0}; Q=${Q:?}; S=$C/run-$DEV.status
BASE=$(sed -e "s#/mnt/plexpool#$IN/mnt/plexpool#g" -e "s#/home/callard/work/claude/c453#$IN/home/callard/work/claude/c453#g" $C/argv-base.txt)
q() { nvidia-smi -i $DEV --query-gpu=clocks.sm,temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader; nvidia-smi -i $DEV --query-compute-apps=pid,used_memory --format=csv,noheader; cat /proc/loadavg; }
echo "queue $Q dev=$DEV start $(date -u +%FT%TZ)" >> $S
while read -r N A BS LR TK ST WU SEED; do
  [ -z "$N" ] && continue; O=$C/runs/$N; mkdir -p $O/snap
  ARGS=$(echo "$BASE" | sed -e "s#--batch 64#--batch $BS#" -e "s#--seed 20261128#--seed $SEED#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $TK#" -e "s#--pretrain-stages 1#--pretrain-stages $ST#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#" -e "s#--lr-q8 8192#--lr-q8 $LR#")
  ARGS="$ARGS --warmup-tokens $WU"
  for f in "--batch $BS" "--lr-q8 $LR" "--pretrain-tokens $TK" "--pretrain-stages $ST" "--seed $SEED"; do case " $ARGS " in *" $f "*) ;; *) echo "$N ARGV MISSING '$f'" >> $S; continue 2;; esac; done
  while [ -n "$(nvidia-smi -i $DEV --query-compute-apps=pid --format=csv,noheader)" ]; do echo "$N waiting: GPU $DEV busy $(date -u +%FT%TZ)" >> $S; sleep 60; done
  echo "$ARGS" > $O/argv.txt; { echo "before:"; q; } > $O/gpu.txt
  ( cd $O && export CUDA_VISIBLE_DEVICES=$DEV && time $C/bin$A $ARGS ) > $O/plain.log 2>&1; rc=$?
  { echo "after:"; q; } >> $O/gpu.txt
  echo "$N arm=$A batch=$BS lr=$LR tok=$TK st=$ST wu=$WU seed=$SEED rc=$rc $(grep -o 'stage [0-9]* DONE in [0-9]*s\] chat-v0-p2=[0-9]* top1=[0-9]*‰ E1_all=[0-9]*' $O/plain.log | tr '\n' ' ') $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) stale=$(grep -o 'givens_table_stale=[0-9]*' $O/plain.log | sort -u | tr '\n' ' ') model=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) $(date -u +%FT%TZ)" >> $S
done < $Q
echo "queue $Q done $(date -u +%FT%TZ)" >> $S
