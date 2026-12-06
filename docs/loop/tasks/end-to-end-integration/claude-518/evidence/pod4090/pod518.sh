#!/usr/bin/env bash
# claude-518: main kernel (binPair) vs the all-thread key-gradient update (bin-new), Wick RTX 4090.
set -uo pipefail
C=/workspace/c518; IN=$C/in; S=$C/status518; R=$C/runs518; mkdir -p $R
BASE=$(sed -e "s#/mnt/plexpool#$IN/mnt/plexpool#g" -e "s#/home/callard/work/claude/c453#$IN/home/callard/work/claude/c453#g" $C/argv-base.txt)
big() { echo "$BASE" | sed -e "s#--dim 512#--dim 1024#" -e "s#--layers 10#--layers 6#" -e "s#--pkm-sub-keys 32#--pkm-sub-keys $1#" -e "s#--attn-layers [^ ]*##" -e "s#--exit-head [^ ]*##" -e "s#--kv-trunk-grad##"; }
echo "start $(date -u +%FT%TZ) $(nvidia-smi --query-gpu=name,clocks.max.sm --format=csv,noheader)" >> $S
run() { # name shape(d512|sk64|sk16) bin envv
  O=$R/$1; rm -rf $O; mkdir -p $O/snap
  case $2 in d512) A=$BASE;; sk64) A=$(big 64);; sk16) A=$(big 16);; esac
  ARGS=$(echo "$A" | sed -e "s#--pretrain-tokens 3276800#--pretrain-tokens 655360#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  echo "$ARGS" > $O/argv.txt
  nvidia-smi --query-gpu=clocks.sm,utilization.gpu,memory.used --format=csv,noheader > $O/gpu-before.txt
  nvidia-smi --query-compute-apps=pid --format=csv,noheader >> $O/gpu-before.txt
  ( cd $O && env $4 timeout 900 $3 $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "$1 rc=$rc sha=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) steplog=$(sha256sum $O/steps.log 2>/dev/null | cut -c1-16) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
}
M=$C/binPair; N=$C/bin-new-89
for sh in d512 sk64 sk16; do
  for i in 1 2 3; do
    run $sh-off-main-$i $sh $M "UOR_BFY_PAIR=0"
    run $sh-off-new-$i $sh $N "UOR_BFY_PAIR=0"
  done
  run $sh-pair-main $sh $M "UOR_BFY_PAIR=1"
  run $sh-pair-new $sh $N "UOR_BFY_PAIR=1"
done
echo "done518 $(date -u +%FT%TZ)" >> $S
