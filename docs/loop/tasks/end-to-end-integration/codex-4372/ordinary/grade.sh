#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
release=$(realpath -- "${1:?release packet}")
train=$(realpath -- "${2:?matched endpoint archive}")
cuda=$(realpath -- "${3:?completed physical capture directory}")
cases=$(realpath -- "${4:?frozen cases}")
capture=$(realpath -- "${5:?completed ordinary capture directory}")
build=$(realpath -- "${6:?offline preparer build directory}")
out=$(realpath -m -- "${7:?new grade directory}")
mkdir -- "$out"
(cd -- "$release" && sha256sum -c inputs.sha256) > "$out/inputs.verify"
(cd -- "$cuda" && test -f COMPLETE && sha256sum -c members.sha256) > "$out/physical.verify"
(cd -- "$cases" && sha256sum -c members.sha256) > "$out/cases.verify"
(cd -- "$capture" && test "$(cat status)" = 0 && sha256sum -c "$capture.members.sha256") > "$out/ordinary.verify"
mkdir -p -- "$build/src/bin"
cp "$here/grade.rs" "$build/src/bin/grade.rs"
cargo=${CARGO:-$HOME/.cargo/bin/cargo}
"$cargo" test --locked --offline --manifest-path "$build/Cargo.toml" --bin grade > "$out/finite.log" 2>&1
"$cargo" build --locked --offline --manifest-path "$build/Cargo.toml" --bin grade > "$out/build.log" 2>&1
sha256sum "$here/grade.rs" "$build/target/debug/grade" "$cuda/members.sha256" "$cases/members.sha256" "$capture.members.sha256" > "$out/grade-inputs.sha256"
status=0
"$build/target/debug/grade" "$cases" "$capture" "$train" "$cuda" "$release/inputs/tokenizer.json" "$out/summary.json" > "$out/rows.jsonl" 2> "$out/stderr" || status=$?
echo "$status" > "$out/status"
(cd -- "$out" && find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum) > "$out/members.sha256"
(cd -- "$out" && sha256sum -c members.sha256 >/dev/null)
exit "$status"
