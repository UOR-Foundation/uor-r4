#!/usr/bin/env bash
# claude-518: a shape where top-k must take non-positive entries (--pkm-sub-keys 2), so the skip rule and clamp chain are exercised.
set -uo pipefail
C=$HOME/work/claude/c515w; S=$C/status.sk2; R=$C/sk2; mkdir -p $R
BASE=$(cat $HOME/work/claude/c508/argv-base.txt)
echo "start $(date -u +%FT%TZ)" > $S
for D in main:binPair new:bin-new-89 defC:bin-defC-89 defD:bin-defD-89; do
  N=${D%%:*}; B=${D##*:}; O=$R/$N; rm -rf $O; mkdir -p $O/snap
  ARGS=$(echo "$BASE" | sed -e "s#--pkm-sub-keys 32#--pkm-sub-keys 2#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens 327680#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  echo "$ARGS" > $O/argv.txt
  ( cd $O && env UOR_BFY_PAIR=0 CUDA_VISIBLE_DEVICES=0 timeout 900 $C/$B $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "SK2-$N rc=$rc sha=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) steplog=$(sha256sum $O/steps.log 2>/dev/null | cut -c1-16) $(tail -c 200 $O/plain.log | tr '\n' ' ' | cut -c1-120) $(date -u +%FT%TZ)" >> $S
done
echo "sk2done $(date -u +%FT%TZ)" >> $S
