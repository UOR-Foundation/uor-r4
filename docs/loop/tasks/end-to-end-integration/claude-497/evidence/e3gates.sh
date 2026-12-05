#!/usr/bin/env bash
# claude-497 E3 gates on Wick (CPU only; the GPU is not touched). Baseline = E2 build (target-dispatch).
set -uo pipefail
E=$HOME/work/claude/e2; N=$E/notes-e3; mkdir -p $N
export TMPDIR=$E/tmp PATH=$HOME/.cargo/bin:$PATH
CK=$HOME/work/claude/c488/run-A300/snap/stage4.uorbfy04
PR=$HOME/work/claude/c485/o4/prompts.json
KIT=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/Cargo.toml
echo "start $(date -u +%FT%TZ)" > $N/status
rm -rf $E/src-e3 && git clone -q $E/src-git $E/src-e3 && cd $E/src-e3 && git am -q $E/e3.patch && git log --oneline -2 > $N/head.txt
( RUSTFLAGS= CARGO_TARGET_DIR=$E/target-e3 nice -n 10 cargo build -j 8 --release --manifest-path $KIT ) > $N/build-e3.log 2>&1; echo "build exit $?" >> $N/status
D=$E/target-dispatch/release/butterfly-v4; P=$E/target-e3/release/butterfly-v4
sha256sum $D $P $CK $PR > $N/shas.txt
( UOR_R4_STAGE4=$CK CARGO_TARGET_DIR=$E/target-e3test nice -n 10 cargo test -j 8 --release -p uor-r4-native-vector --features butterfly-research -- --nocapture ) > $N/test-all.log 2>&1; echo "tests exit $?" >> $N/status
for L in baseline v3 v4; do UOR_R4_SIMD=$L taskset -c 12 $P replay-digest --ckpt $CK --prompts $PR --out $N/digest-$L.json --engine cpu > $N/digest-$L.log 2>&1; done
taskset -c 12 $P replay-digest --ckpt $CK --prompts $PR --out $N/digest-auto.json --engine cpu > $N/digest-auto.log 2>&1
echo "digests done" >> $N/status
for i in 1 2 3 4 5; do
  for arm in e2 e3; do
    B=$D; [ $arm = e3 ] && B=$P
    l=$(taskset -c 12 $B bench-cpu --ckpt $CK --context 512 --gen 128 --runs 5 --out $N/bench-$arm-$i.json 2>&1 | tail -n 1)
    t=$(sensors 2>/dev/null | grep -i tctl | tr -s " " | cut -d" " -f2)
    echo "pair $i $arm | $l | Tctl $t | load $(cut -d" " -f1-3 /proc/loadavg)" >> $N/speed-ab.log
  done
done
for L in baseline v3; do echo "$L $(UOR_R4_SIMD=$L taskset -c 12 $P bench-cpu --ckpt $CK --context 512 --gen 128 --runs 5 2>&1 | tail -n 1)" >> $N/forced-levels.log; done
echo "done $(date -u +%FT%TZ)" >> $N/status
