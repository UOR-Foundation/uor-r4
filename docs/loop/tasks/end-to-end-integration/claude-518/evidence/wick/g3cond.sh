#!/usr/bin/env bash
# claude-518 G3 conditional defects at d512 l10 batch 64 (655,360 tokens), pair off. Reference sha b54e0ce51e0c9627.
set -uo pipefail
C=$HOME/work/claude/c515w; S=$C/status.g3cond; R=$C/g3cond; mkdir -p $R
BASE=$(cat $HOME/work/claude/c508/argv-base.txt)
echo "start $(date -u +%FT%TZ)" > $S
for D in defC defD; do
  O=$R/$D; rm -rf $O; mkdir -p $O/snap
  ARGS=$(echo "$BASE" | sed -e "s#--pretrain-tokens 3276800#--pretrain-tokens 655360#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  echo "$ARGS" > $O/argv.txt
  ( cd $O && env UOR_BFY_PAIR=0 CUDA_VISIBLE_DEVICES=0 timeout 900 $C/bin-$D-89 $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "G3-$D rc=$rc sha=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) steplog=$(sha256sum $O/steps.log 2>/dev/null | cut -c1-16) $(date -u +%FT%TZ)" >> $S
done
echo "g3done $(date -u +%FT%TZ)" >> $S
