#!/usr/bin/env bash
# claude-515: d1024 l6 sk64 pair speed (3 interleaved pairs) and the batch scan (65, 128, 170) pair vs off, one 4090 or 5090.
set -uo pipefail
C=/workspace/c515; IN=$C/in; DEV=${DEV:-0}; TAG=${TAG:-4090}; S=$C/statusprof.$TAG; R=$C/runsprof-$TAG; mkdir -p $R
BIN=$C/bin-prof
BASE=$(sed -e "s#/mnt/plexpool#$IN/mnt/plexpool#g" -e "s#/home/callard/work/claude/c453#$IN/home/callard/work/claude/c453#g" $C/argv-base.txt)
BIG=$(echo "$BASE" | sed -e "s#--dim 512#--dim 1024#" -e "s#--layers 10#--layers 6#" -e "s#--pkm-sub-keys 32#--pkm-sub-keys 64#" -e "s#--attn-layers [^ ]*##" -e "s#--exit-head [^ ]*##" -e "s#--kv-trunk-grad##")
echo "start $TAG $(date -u +%FT%TZ) $(nvidia-smi -i $DEV --query-gpu=name,clocks.max.sm --format=csv,noheader)" > $S
start() { # name shape batch tokens envv
  O=$R/$1; rm -rf $O; mkdir -p $O/snap
  if [ "$2" = big ]; then A=$BIG; else A=$BASE; fi
  ARGS=$(echo "$A" | sed -e "s#--batch 64#--batch $3#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $4#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  echo "$ARGS" > $O/argv.txt
  nvidia-smi -i $DEV --query-gpu=clocks.sm,temperature.gpu,power.draw,utilization.gpu,memory.used --format=csv,noheader > $O/gpu-before.txt
  nvidia-smi -i $DEV --query-compute-apps=pid --format=csv,noheader >> $O/gpu-before.txt
  ( cd $O && env $5 CUDA_VISIBLE_DEVICES=$DEV timeout 900 $BIN $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "$1 rc=$rc sha=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) steplog=$(sha256sum $O/steps.log 2>/dev/null | cut -c1-16) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
}
start() { # name shape batch tokens envv bin
  O=$R/$1; rm -rf $O; mkdir -p $O/snap
  if [ "$2" = big ]; then A=$BIG; else A=$BASE; fi
  ARGS=$(echo "$A" | sed -e "s#--batch 64#--batch $3#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $4#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  ( cd $O && env $5 CUDA_VISIBLE_DEVICES=$DEV timeout 900 $6 $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "$1 rc=$rc $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(grep '^PROF' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
}
for i in 1 2; do
  start P512-prof-$i d512 64 655360 "UOR_BFY_PAIR=0" $C/bin-prof
  start P512-na-$i d512 64 655360 "UOR_BFY_PAIR=0" $C/bin-profna
done
start P512-main d512 64 655360 "UOR_BFY_PAIR=0" $C/binPair
start P1024-prof big 64 655360 "UOR_BFY_PAIR=0" $C/bin-prof
start P1024-na big 64 655360 "UOR_BFY_PAIR=0" $C/bin-profna
start P1024-main big 64 655360 "UOR_BFY_PAIR=0" $C/binPair
echo "prof-done $(date -u +%FT%TZ)" >> $S
