#!/usr/bin/env bash
# [claude] claude-488 instrument gate 1(c): the claude-485 parity tests (O1-O3, O5) at 9cc91e069 on Wick.
set -Eeuo pipefail
C=$HOME/work/claude/c488; export PATH=/usr/local/cuda/bin:$HOME/.cargo/bin:$PATH TMPDIR=$C/tmp; cd $C/src
CARGO_TARGET_DIR=$C/target-test cargo test -j 4 --release -p uor-r4-native-vector -- butterfly 2>&1 | tail -40
CARGO_TARGET_DIR=$C/target-cuda cargo test -j 4 --release --features cuda --manifest-path docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/Cargo.toml 2>&1 | tail -40
