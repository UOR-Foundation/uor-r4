#!/usr/bin/env bash
set -uo pipefail
C=/workspace/c518; IN=$C/in; S=$C/statusg5; R=$C/runsg5; mkdir -p $R
chmod +x $C/bin-prof2n-89
BASE=$(sed -e "s#/mnt/plexpool#$IN/mnt/plexpool#g" -e "s#/home/callard/work/claude/c453#$IN/home/callard/work/claude/c453#g" $C/argv-base.txt)
big() { echo "$BASE" | sed -e "s#--dim 512#--dim 1024#" -e "s#--layers 10#--layers 6#" -e "s#--pkm-sub-keys 32#--pkm-sub-keys $1#" -e "s#--attn-layers [^ ]*##" -e "s#--exit-head [^ ]*##" -e "s#--kv-trunk-grad##"; }
for sh in d512 sk64; do
  O=$R/$sh; rm -rf $O; mkdir -p $O/snap
  case $sh in d512) A=$BASE;; sk64) A=$(big 64);; esac
  ARGS=$(echo "$A" | sed -e "s#--pretrain-tokens 3276800#--pretrain-tokens 655360#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  ( cd $O && env UOR_BFY_PAIR=0 timeout 900 $C/bin-prof2n-89 $ARGS ) > $O/plain.log 2>&1; rc=$?
  echo "G5-$sh rc=$rc sha=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -c1-16) $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
done
echo "g5done $(date -u +%FT%TZ)" >> $S
