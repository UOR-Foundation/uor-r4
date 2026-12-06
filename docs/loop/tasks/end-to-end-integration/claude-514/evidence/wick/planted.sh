#!/usr/bin/env bash
# claude-513 planted defects: each must change the step log of the batch-8 identity run.
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_89
C=$HOME/work/claude/c512b; S=$C/status.planted; K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4
export TMPDIR=$C/tmp; P=$C/planted; mkdir -p $P; echo "start $(date -u +%FT%TZ)" > $S
BASE=$(cat $HOME/work/claude/c508/argv-base.txt)
F=$K/src/butterfly_kernels_v4.cu
build() { # name sed-expr
  rm -rf $P/src-$1; cp -a $C/srcPair $P/src-$1
  sed -i -e "$2" $P/src-$1/$F
  if cmp -s $P/src-$1/$F $C/srcPair/$F; then echo "$1 SED-NOOP" >> $S; return 1; fi
  ( cd $P/src-$1/$K && CARGO_TARGET_DIR=$P/target-$1 cargo build --release --features cuda --bin butterfly-v4 ) > $P/build-$1.log 2>&1 || { echo "$1 BUILD-FAIL" >> $S; return 1; }
  cp $P/target-$1/release/butterfly-v4 $P/bin-$1
}
run() {
  O=$P/run-$1; rm -rf $O; mkdir -p $O/snap
  A=$(echo "$BASE" | sed -e "s#--batch 64#--batch 8#" -e "s#--pretrain-tokens 3276800#--pretrain-tokens 65536#" -e "s#--stage-ckpt-dir [^ ]*#--stage-ckpt-dir $O/snap#" -e "s#--out-ckpt [^ ]*#--out-ckpt $O/model.uorbfy04#" -e "s#--out-report [^ ]*#--out-report $O/report.json#" -e "s#--step-log [^ ]*#--step-log $O/steps.log#")
  ( cd $O && CUDA_VISIBLE_DEVICES=0 timeout 600 $P/bin-$1 $A ) > $O/plain.log 2>&1; rc=$?
  if cmp -s $O/steps.log $C/ident/i512b8-base/steps.log; then V=STEPLOG-EQUAL-DEFECT-NOT-CAUGHT; else V=STEPLOG-DIFFERS-caught; fi
  echo "$1 rc=$rc $V first-diff: $(cmp $O/steps.log $C/ident/i512b8-base/steps.log 2>&1 | head -1) $(date -u +%FT%TZ)" >> $S
}
build nowait 's#while (pair_ld_acquire(flag) < need) {#while (false \&\& pair_ld_acquire(flag) < need) {#' && run nowait
build slotprev 's#s_x\[d\] = __ldcg(&hand_f\[(size_t)t \* dim + d\]);#s_x[d] = __ldcg(\&hand_f[(size_t)(t > 0U ? t - 1U : 0U) * dim + d]);#' && run slotprev
build nobosfilter 's#for (uint32_t l = l_lo; l < l_hi; ++l) {\n                int32_t\* carry_l#XX#; /kv_ms.reset_votes = true;/{n;s#l = l_lo; l < l_hi#l = 0U; l < layers#}' && run nobosfilter
echo "done $(date -u +%FT%TZ)" >> $S
