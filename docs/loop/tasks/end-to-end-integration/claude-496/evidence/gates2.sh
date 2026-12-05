#!/usr/bin/env bash
# claude-496: full crate tests (gate 4) and the negative gate (gate 5) on Wick CPU.
set -uo pipefail
E=$HOME/work/claude/e2; N=$E/notes
export TMPDIR=$E/tmp PATH=$HOME/.cargo/bin:$PATH
CK=$HOME/work/claude/c488/run-A300/snap/stage4.uorbfy04; PR=$HOME/work/claude/c485/o4/prompts.json
KIT=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/Cargo.toml
cd $E/src-full
CARGO_TARGET_DIR=$E/target-test nice -n 10 cargo test -j 8 --release -p uor-r4-native-vector --features butterfly-research > $N/test-all.log 2>&1; echo "all tests exit $?" >> $N/test-all.log
patch -p1 < $E/sabotage.patch > $N/neg.log 2>&1
UOR_R4_SIMD_REQUIRE=v3,v4 CARGO_TARGET_DIR=$E/target-test nice -n 10 cargo test -j 8 --release -p uor-r4-native-vector --features butterfly-research -- simd_level_tests > $N/neg-test.log 2>&1; echo "sabotaged simd test exit $?" >> $N/neg-test.log
RUSTFLAGS= CARGO_TARGET_DIR=$E/target-sabotage nice -n 10 cargo build -j 8 --release --manifest-path $KIT > $N/neg-build.log 2>&1
for L in v4 baseline; do UOR_R4_SIMD=$L taskset -c 12 $E/target-sabotage/release/butterfly-v4 replay-digest --ckpt $CK --prompts $PR --out $N/neg-digest-$L.json --engine cpu > $N/neg-digest-$L.log 2>&1; done
patch -R -p1 < $E/sabotage.patch >> $N/neg.log 2>&1; echo "restore exit $?" >> $N/neg.log
grep -c SABOTAGE crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs >> $N/neg.log
echo done > $N/gates2.done
