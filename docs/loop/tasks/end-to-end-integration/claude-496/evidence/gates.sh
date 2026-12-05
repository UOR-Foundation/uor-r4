#!/usr/bin/env bash
# claude-496 E2 gates 1, 3, 4 on Wick (CPU only; the GPU is not touched).
set -uo pipefail
E=$HOME/work/claude/e2; N=$E/notes
export TMPDIR=$E/tmp PATH=$HOME/.cargo/bin:$PATH
CK=$HOME/work/claude/c488/run-A300/snap/stage4.uorbfy04
PR=$HOME/work/claude/c485/o4/prompts.json
KIT=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/Cargo.toml
# builds: main baseline (a3d56802 archive, default release profile, empty RUSTFLAGS) and the E2 head
( cd $HOME/work/claude/e-profile/src && RUSTFLAGS= CARGO_TARGET_DIR=$E/target-main nice -n 10 cargo build -j 8 --release --manifest-path $KIT ) > $N/build-main.log 2>&1
( cd $E/src && RUSTFLAGS= CARGO_TARGET_DIR=$E/target-dispatch nice -n 10 cargo build -j 8 --release --manifest-path $KIT ) > $N/build-dispatch2.log 2>&1
M=$E/target-main/release/butterfly-v4; D=$E/target-dispatch/release/butterfly-v4
sha256sum $M $D $CK $PR > $N/shas.txt
# gate 4: tests
( cd $E/src && UOR_R4_SIMD_REQUIRE=v3,v4 CARGO_TARGET_DIR=$E/target-test nice -n 10 cargo test -j 8 --release -p uor-r4-native-vector --features butterfly-research -- --nocapture simd_level_tests ) > $N/test-simd.log 2>&1; echo "simd test exit $?" >> $N/test-simd.log
( cd $E/src && CARGO_TARGET_DIR=$E/target-test nice -n 10 cargo test -j 8 --release -p uor-r4-native-vector --features butterfly-research ) > $N/test-all.log 2>&1; echo "all tests exit $?" >> $N/test-all.log
# gate 1: digests
taskset -c 12 $M replay-digest --ckpt $CK --prompts $PR --out $N/digest-main.json --engine cpu > $N/digest-main.log 2>&1
for L in baseline v3 v4; do UOR_R4_SIMD=$L taskset -c 12 $D replay-digest --ckpt $CK --prompts $PR --out $N/digest-$L.json --engine cpu > $N/digest-$L.log 2>&1; done
taskset -c 12 $D replay-digest --ckpt $CK --prompts $PR --out $N/digest-auto.json --engine cpu > $N/digest-auto.log 2>&1
# gate 3: 5 A/B pairs, core 12
for i in 1 2 3 4 5; do
  for arm in main auto; do
    B=$M; [ $arm = auto ] && B=$D
    l=$(taskset -c 12 $B bench-cpu --ckpt $CK --context 512 --gen 128 --runs 5 --out $N/bench-$arm-$i.json 2>&1 | tail -n 1)
    t=$(sensors 2>/dev/null | grep -i tctl | tr -s " " | cut -d" " -f2)
    mhz=$(grep MHz /proc/cpuinfo | sed -n 13p | tr -s " " | cut -d" " -f4)
    echo "pair $i $arm | $l | Tctl $t | cpu12 MHz after $mhz | load $(cut -d" " -f1-3 /proc/loadavg)" >> $N/speed-ab.log
  done
done
echo done > $N/gates.done
