#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd -- "$(dirname -- "$0")" && pwd)
release=${1:?release packet}
train=${2:?matched endpoint archive}
out=${3:?new fixture output}
work=${4:?new offline build source directory}
mkdir -- "$work"
cp -R "$release"/Cargo.toml "$release"/Cargo.lock "$release"/uor-r4-tokenizer "$work/"
mkdir -- "$work/src"
cp "$here/prepare.rs" "$work/src/main.rs"
(cd -- "$release" && sha256sum -c members.sha256 >/dev/null)
zero_members=2023445ebfea211ab62038b49dcd0b516e2e44de23ab86790a71ac18aab62eeb
paired_members=6194ea59b9fb5f78d72ff99b90eccefb84513e48ca3400ae0c4bf0420ef9a47a
for endpoint in zero paired; do
  pin=zero_members
  if [[ $endpoint == paired ]]; then pin=paired_members; fi
  (cd -- "$train/$endpoint/cold" &&
    printf '%s  members.sha256\n' "${!pin}" | sha256sum --check - &&
    sha256sum -c members.sha256 >/dev/null)
done
"${CARGO:-$HOME/.cargo/bin/cargo}" build --locked --offline --manifest-path "$work/Cargo.toml"
"$work/target/debug/source-boundary-audit" "$release" "$train" "$out"
(cd -- "$out" && find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum) > "$out/members.sha256"
(cd -- "$out" && sha256sum -c members.sha256 >/dev/null)
