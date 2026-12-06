#!/usr/bin/env bash
# e-profile: CPU release build of claude-485 kit at origin/main a3d56802e, with line tables + frame pointers for perf.
set -euo pipefail
E=$HOME/work/claude/e-profile
export TMPDIR=$E/tmp PATH=$HOME/.cargo/bin:$PATH
export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
export RUSTFLAGS="-C force-frame-pointers=yes"
cd $E/src
CARGO_TARGET_DIR=$E/target-cpu nice -n 10 cargo build -j 8 --release --manifest-path docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/Cargo.toml
