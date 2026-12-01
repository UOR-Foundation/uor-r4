#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
packet=$(realpath -- "${1:?verified #4372 custody packet}")
output=$(realpath -m -- "${2:?new panel output}")
build=$(realpath -m -- "${3:?new offline prep build}")

(
  cd -- "$packet"
  printf '%s  PACKET.sha256\n' eaa0a3420bd9ea85a9ba3da06a864fa161b294ad5322ebc26af114505f60f06e |
    sha256sum --check
  sha256sum --check PACKET.sha256 >/dev/null
)
mkdir -- "$build"
cp -R -- "$packet"/ordinary/build-v5/{Cargo.toml,Cargo.lock} "$packet/uor-r4-tokenizer" "$build/"
mkdir -- "$build/src"
cp -- "$here/prepare.rs" "$build/src/main.rs"
"${CARGO:-$HOME/.cargo/bin/cargo}" build --offline --locked --manifest-path "$build/Cargo.toml"
"$build/target/debug/source-boundary-audit" "$packet/inputs/tokenizer.json" "$output"
(
  cd -- "$output"
  find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256
  sha256sum --check members.sha256 >/dev/null
  sha256sum members.sha256 pairs.jsonl cases.jsonl
)
