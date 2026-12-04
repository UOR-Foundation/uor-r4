#!/usr/bin/env bash
# [claude] claude-488 on Wick: build claude-479's probe479 into a COPY of the claude-485 kit tree (main 9cc91e069).
# The training binary is built from the unpatched tree (c488/src); this copy (c488/psrc) gets probe479.rs as one
# module and one subcommand, nothing else. CPU only, two jobs (Wick is shared).
# usage: build-probe.sh  (run from anywhere on Wick)
set -Eeuo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
C=$HOME/work/claude/c488
[[ "$(cat $C/src.commit)" == 9cc91e0697b37b8150a04d86a002c98eddd4b36a ]] || { echo "TREE IS NOT 9cc91e069" >&2; exit 10; }
K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/src
if [[ ! -d $C/psrc ]]; then
  cp -a "$C/src" "$C/psrc"
  grep -qx 'mod fresh256;' "$C/psrc/$K/main.rs" \
    && grep -q '"fresh256-replay" => fresh256::cmd_fresh256_replay(&args\[2..\]),' "$C/psrc/$K/main.rs" \
    || { echo "THE KIT main.rs IS NOT THE EXPECTED SHAPE" >&2; exit 10; }
  sed -i 's/^mod fresh256;$/mod fresh256;\nmod probe479;/' "$C/psrc/$K/main.rs"
  sed -i 's/^\(\s*\)"fresh256-replay" => fresh256::cmd_fresh256_replay(&args\[2..\]),$/&\n\1"probe479" => probe479::cmd_probe479(\&args[2..]),/' "$C/psrc/$K/main.rs"
fi
[[ $(grep -c probe479 "$C/psrc/$K/main.rs") == 2 ]] || { echo "THE KIT main.rs IS NOT PATCHED ONCE" >&2; exit 10; }
# psrc must equal src except the two probe files (a reused copy cannot drift).
d=$(diff -rq "$C/src" "$C/psrc" | grep -v -e "$K/main.rs" -e "$K/probe479.rs" || true)
[[ -z "$d" ]] || { echo "psrc DIFFERS FROM src: $d" >&2; exit 10; }
cp "$HERE/probe479.rs" "$C/psrc/$K/probe479.rs"
export PATH=$HOME/.cargo/bin:$PATH TMPDIR=$C/tmp
( cd "$C/psrc" && CARGO_TARGET_DIR=$C/target-probe cargo build -j 2 --release \
    --manifest-path docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4/Cargo.toml )
sha256sum "$C/target-probe/release/butterfly-v4"
