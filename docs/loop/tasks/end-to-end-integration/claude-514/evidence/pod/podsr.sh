#!/usr/bin/env bash
# claude-513 E14-S/H/R on a rented pod. Usage: podsr.sh PHASE DEV   (PHASE = SH or R)
set -uo pipefail
C=/workspace/c513; IN=$C/in; PHASE=${1:?}; DEV=${2:?}
S=$C/status.$PHASE; R=$C/sr$PHASE; mkdir -p $R; B=$C/c512b
BASE=$(sed -e "s#/mnt/plexpool#$IN/mnt/plexpool#g" -e "s#/home/callard/work/claude/c453#$IN/home/callard/work/claude/c453#g" $C/c508/argv-base.txt)
echo "start $PHASE dev=$DEV $(date -u +%FT%TZ)" > $S
mkargs() { echo "$BASE" | sed -e "s#--batch 64#--batch $1#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $2#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $3/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $3/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $3/report.json#" -e "s#--step-log [^ ]*#--step-log $3/steps.log#"; }
start() { # name bs tokens bin envv
  O=$R/$1; rm -rf $O; mkdir -p $O/snap; ARGS=$(mkargs $2 $3 $O); echo "$ARGS" > $O/argv.txt
  nvidia-smi -i $DEV --query-gpu=clocks.sm,temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader > $O/gpu-before.txt
  nvidia-smi -i $DEV --query-compute-apps=pid --format=csv,noheader >> $O/gpu-before.txt
  ( cd $O && env $5 CUDA_VISIBLE_DEVICES=$DEV timeout 600 $4 $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "$1 rc=$rc sha=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) steplog=$(sha256sum $O/steps.log 2>/dev/null | cut -c1-16) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
}
if [ "$PHASE" = SH ]; then
  for i in 1 2 3; do
    start S-off-$i 64 655360 $B/binPair "UOR_BFY_PAIR=0"
    start S-pair-$i 64 655360 $B/binPair "UOR_X=1"
  done
  echo "S-done $(date -u +%FT%TZ)" >> $S
  for i in 1 2; do
    start H-base-$i 256 1310720 $B/binBase "UOR_X=1"
    start H-pair-$i 256 1310720 $B/binPair "UOR_X=1"
  done
  echo "H-done $(date -u +%FT%TZ)" >> $S
else
  start R-ref 64 163840 $B/binBase "UOR_X=1"
  for i in $(seq 1 15); do start R-solo-$i 64 163840 $B/binPair "UOR_X=1"; done
  for i in 1 2 3 4 5; do
    ( start R-second-$i 64 163840 $B/binPair "UOR_X=1" ) &
    sleep 5
    start R-conc-$i 64 163840 $B/binPair "UOR_X=1"
    wait
  done
  echo "R-done $(date -u +%FT%TZ)" >> $S
fi
