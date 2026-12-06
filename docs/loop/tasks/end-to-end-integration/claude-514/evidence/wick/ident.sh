#!/usr/bin/env bash
# claude-512 E14-I: the step log, the model sha256 and the eval lines are equal across three arms:
#   Base = main's kernel (binBase), Pair = the E14 kernel with the pair on (binPair), Off = binPair with UOR_BFY_PAIR=0.
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH
C=$HOME/work/claude/c512b; S=$C/status.ident; R=$C/ident; mkdir -p $R
BASE=$(cat $HOME/work/claude/c508/argv-base.txt)
echo "start $(date -u +%FT%TZ)" > $S
mkargs() { # name batch pretrain sft big
  N=$1; BS=$2; PT=$3; SF=$4; BIG=$5; O=$6
  A=$(echo "$BASE" | sed -e "s#--batch 64#--batch $BS#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens $PT#" -e "s#--sft-tokens 0#--sft-tokens $SF#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  if [ "$BIG" = big ]; then A=$(echo "$A" | sed -e "s#--dim 512#--dim 1024#" -e "s#--layers 10#--layers 6#" -e "s#--pkm-sub-keys 32#--pkm-sub-keys 64#" -e "s#--attn-layers [^ ]*##" -e "s#--exit-head [^ ]*##" -e "s#--kv-trunk-grad##"); fi
  echo "$A"
}
waitgpu() { [ -n "${NOWAIT:-}" ] && return 0; while [ -n "$(nvidia-smi -i 0 --query-compute-apps=pid --format=csv,noheader)" ]; do echo "waiting: GPU busy $(date -u +%FT%TZ)" >> $S; sleep 30; done; }
run() { # cfg arm bin env
  CFG=$1; ARM=$2; BIN=$3; ENVV=$4; O=$R/$CFG-$ARM; rm -rf $O; mkdir -p $O/snap
  ARGS=$(mkargs "$CFG" $BS $PT $SF $BIG $O); echo "$ARGS" > $O/argv.txt
  waitgpu
  ( cd $O && env $ENVV CUDA_VISIBLE_DEVICES=0 timeout 900 $BIN $ARGS ) > $O/plain.log 2>&1; rc=$?
  grep -h 'DONE in' $O/plain.log | sed -e 's/DONE in [0-9]*s/DONE/' > $O/eval.txt
  M=$(sha256sum $O/model.uorbfy04 2>/dev/null | cut -d' ' -f1)
  echo "$CFG-$ARM rc=$rc sha=${M:0:16} $(grep -o 'tok/s=[0-9]*' $O/plain.log | tail -1) $(date -u +%FT%TZ)" >> $S
}
cfg() { # name BS PT SF BIG
  CFG=$1; BS=$2; PT=$3; SF=$4; BIG=$5
  run $CFG base $C/binBase "UOR_X=1"
  run $CFG pair $C/binPair "UOR_X=1"
  run $CFG off  $C/binPair "UOR_BFY_PAIR=0"
  EQ=ok
  for A in pair off; do
    cmp -s $R/$CFG-base/steps.log $R/$CFG-$A/steps.log || EQ="STEPLOG-DIFF($A)"
    cmp -s $R/$CFG-base/model.uorbfy04 $R/$CFG-$A/model.uorbfy04 || EQ="$EQ MODEL-DIFF($A)"
    cmp -s $R/$CFG-base/eval.txt $R/$CFG-$A/eval.txt || EQ="$EQ EVAL-DIFF($A)"
  done
  [ -s $R/$CFG-base/steps.log ] || EQ="$EQ EMPTY-STEPLOG"
  echo "RESULT $CFG $EQ steps=$(wc -l < $R/$CFG-base/steps.log)" >> $S
}
cfg i512b8   8   65536  0    small
cfg isftb8   8   32768  8192 small
cfg i512b64  64  655360 0    small
cfg i1024b64 64  655360 0    big
echo "done $(date -u +%FT%TZ)" >> $S
