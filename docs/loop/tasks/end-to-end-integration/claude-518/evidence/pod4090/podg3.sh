#!/usr/bin/env bash
set -uo pipefail
C=/workspace/c518; IN=$C/in; S=$C/status518g3; R=$C/runs518g3; mkdir -p $R
until grep -q done518 $C/status518; do sleep 10; done
BASE=$(sed -e "s#/mnt/plexpool#$IN/mnt/plexpool#g" -e "s#/home/callard/work/claude/c453#$IN/home/callard/work/claude/c453#g" $C/argv-base.txt)
echo "start $(date -u +%FT%TZ)" >> $S
for v in defA defB; do
  O=$R/$v; rm -rf $O; mkdir -p $O/snap
  ARGS=$(echo "$BASE" | sed -e "s#--pretrain-tokens 3276800#--pretrain-tokens 655360#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  echo "$ARGS" > $O/argv.txt
  ( cd $O && env UOR_BFY_PAIR=0 timeout 900 $C/bin-$v-89 $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "G3-$v rc=$rc sha=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) steplog=$(sha256sum $O/steps.log 2>/dev/null | cut -c1-16) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
done
echo "g3done $(date -u +%FT%TZ)" >> $S
