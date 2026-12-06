#!/usr/bin/env bash
# claude-518 G1 extra configs (claude-514's i512b8 and isftb8): main's kernel (binPair, pair on) vs the new kernel with the pair on and off.
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH
C=$HOME/work/claude/c515w; S=$C/status.ident518; R=$C/ident518; mkdir -p $R
BASE=$(cat $HOME/work/claude/c508/argv-base.txt)
echo "start $(date -u +%FT%TZ)" > $S
mkargs() { BS=$1; PT=$2; SF=$3; O=$4
  echo "$BASE" | sed -e "s#--batch 64#--batch $BS#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $PT#" -e "s#--sft-tokens 0#--sft-tokens $SF#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#"; }
run() { CFG=$1; ARM=$2; BIN=$3; ENVV=$4; O=$R/$CFG-$ARM; rm -rf $O; mkdir -p $O/snap
  ARGS=$(mkargs $BS $PT $SF $O); echo "$ARGS" > $O/argv.txt
  ( cd $O && env $ENVV CUDA_VISIBLE_DEVICES=0 timeout 900 $BIN $ARGS ) > $O/plain.log 2>&1; rc=$?
  grep -h 'DONE in' $O/plain.log | sed -e 's/DONE in [0-9]*s/DONE/' > $O/eval.txt
  M=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -d' ' -f1)
  echo "$CFG-$ARM rc=$rc sha=${M:0:16} steplog=$(sha256sum $O/steps.log 2>/dev/null | cut -c1-16) $(date -u +%FT%TZ)" >> $S; }
cfg() { CFG=$1; BS=$2; PT=$3; SF=$4
  run $CFG main-pair $C/binPair "UOR_X=1"
  run $CFG new-pair  $C/bin-new-89 "UOR_X=1"
  run $CFG new-off   $C/bin-new-89 "UOR_BFY_PAIR=0"
  EQ=ok
  for A in new-pair new-off; do
    cmp -s $R/$CFG-main-pair/steps.log $R/$CFG-$A/steps.log || EQ="STEPLOG-DIFF($A)"
    cmp -s $R/$CFG-main-pair/model.uorbfy04 $R/$CFG-$A/model.uorbfy04 || EQ="$EQ MODEL-DIFF($A)"
    cmp -s $R/$CFG-main-pair/eval.txt $R/$CFG-$A/eval.txt || EQ="$EQ EVAL-DIFF($A)"
  done
  [ -s $R/$CFG-main-pair/steps.log ] || EQ="$EQ EMPTY-STEPLOG"
  echo "RESULT $CFG $EQ steps=$(wc -l < $R/$CFG-main-pair/steps.log)" >> $S; }
cfg i512b8 8 65536 0
cfg isftb8 8 32768 65536
echo "done $(date -u +%FT%TZ)" >> $S
