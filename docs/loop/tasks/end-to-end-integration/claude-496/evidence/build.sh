#!/usr/bin/env bash
# claude-496 E2: release builds of the claude-485 kit at the E2 commit. $1 = name, $2 = RUSTFLAGS
set -euo pipefail
E=$HOME/work/claude/e2
export TMPDIR=$E/tmp PATH=$HOME/.cargo/bin:$PATH
export RUSTFLAGS="$2"
cd $E/src
CARGO_TARGET_DIR=$E/target-$1 nice -n 10 cargo build -j 8 --release --manifest-path docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/Cargo.toml
sha256sum $E/target-$1/release/butterfly-v4
