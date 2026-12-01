#!/usr/bin/env bash
set -euo pipefail
umask 077
client=$(cd "$(dirname "$0")" && pwd)
repo=$(git -C "$client" rev-parse --show-toplevel)
base=8c1a65448baa186ca25d6a88ec857e8c56f6b1c0
source_dir=$(mktemp -d "${TMPDIR:-/tmp}/uor-4415-client.XXXXXXXX")
printf 'Restore directory: %s\n' "$source_dir"
git -C "$repo" archive "$base" crates/uor-r4-{discrete,integer,native-vector,tokenizer,vision} | tar -x -C "$source_dir"
cp "$client/base-workspace.toml" "$source_dir/Cargo.toml"
cp "$client/base-workspace.lock" "$source_dir/Cargo.lock"
cd "$source_dir"
# The private closure also used the prior registered strict-client patch.
git apply "$repo/docs/loop/tasks/m2-train-grounded-replies/codex-4414/client/narrow-p4-facade.patch"
git apply "$client/frequency-client.patch"
shasum -a 256 --check --quiet "$client/full-source.sha256"
printf 'Verified 437 pinned source files.\n'
