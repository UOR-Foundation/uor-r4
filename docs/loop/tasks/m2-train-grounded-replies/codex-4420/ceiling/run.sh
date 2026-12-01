#!/usr/bin/env bash
set -euo pipefail
umask 077

if [[ $# != 3 ]]; then
  echo "usage: run.sh PRIVATE_STAGE PRIOR_DIRECTORY EXPECTED_PRIOR_MANIFEST_SHA256" >&2
  exit 2
fi
stage=$(realpath "$1")
priors=$(realpath "$2")
prior_pin=$3
task=$(cd "$(dirname "$0")" && pwd)
root=/mnt/plexpool/uor-r4-corpus/runs
fit="$root/codex-4418-writer-run-pod63229579-v6"
archive="$root/private-4419-transport-bound.sdsYnLCM"
bfs="$root/private-4418-source-writer-device-v6.b5dEyES9/objects/lexical-bfs.bin"
tokenizer="$root/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json"

cd "$stage"
test ! -e members.sha256
printf '%s  %s\n' \
  "$prior_pin" "$priors/members.sha256" \
  'e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07' "$fit/members.sha256" \
  '2a4b943065f7e86a8e88329abd384620dc2f22343f01790f67b3849dd95200d0' "$archive/members.sha256" \
  'a25ab88a801890618d5e61c892ff8aaf778606ef4f7f43cd288a70d65243fc51' "$bfs" \
  'a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377' "$tokenizer" \
  | sha256sum --check --strict > authentication.log
for directory in "$priors" "$fit" "$archive"; do
  (cd "$directory" && sha256sum --check --strict members.sha256) >> authentication.log
done

export CARGO_TARGET_DIR="$stage/target"
cargo test --locked --manifest-path "$task/Cargo.toml" > tests.log 2>&1
cargo build --release --locked --manifest-path "$task/Cargo.toml" > build.log 2>&1
/usr/bin/time -f '%e seconds, %M KiB peak RSS' -o arithmetic.time \
  "$CARGO_TARGET_DIR/release/p4-visible-ceiling" "$priors" "$fit" "$archive" "$tokenizer" "$bfs" > frontier.jsonl
jq -s -f "$task/aggregate.jq" frontier.jsonl > aggregate.json
sha256sum authentication.log tests.log build.log arithmetic.time frontier.jsonl aggregate.json \
  "$task/"{run.sh,aggregate.jq,Cargo.toml,Cargo.lock,src/main.rs,src/search.rs} > members.sha256
sha256sum --check --strict members.sha256
sha256sum members.sha256
