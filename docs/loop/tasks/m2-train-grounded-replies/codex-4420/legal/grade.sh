#!/usr/bin/env bash
set -euo pipefail
umask 077
r=/mnt/plexpool/uor-r4-corpus/runs
cd "$(dirname "$0")"
test "$(hostname -s)" = wick
test ! -e members.sha256
test ! -e summary.json
stage=$(realpath "$1")
a=$r/codex-4420-full-prior-O9OLfuGj
b=$r/codex-4420-legal-results.MC6J30G9
fit=$r/codex-4418-writer-run-pod63229579-v6
packet=$r/codex-4418-ordinary-packet.6jxiCAfj
v=$r/private-4418-source-writer-device-v6.b5dEyES9/objects/lexical-bfs.bin
tok=$r/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json
verify() { (cd "$1"; printf '%s  members.sha256\n' "$2" | sha256sum --strict --status -c -; sha256sum --strict --status -c members.sha256); }
verify "$stage" 68a9c46989cdc2b90c0ac9bc5c333014e468b62a8f05c3d16423253069850bd6
verify "$a" 769913cadf7460194a7e1859d3f289605571ccfed2ec7eb8a8c10ac978afb4c3
verify "$b" 1cecca6aef067a44ad20928de4433300b73d470c8909acecca33416d6702ae4b
verify "$fit" e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07
verify "$packet" c58905ca55b6ea79c0b8a65a408de7e345b47873cc869df4b74dba68236fde7c
printf '%s  %s\n' a25ab88a801890618d5e61c892ff8aaf778606ef4f7f43cd288a70d65243fc51 "$v" a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tok" | sha256sum --strict --status -c -
d=$r/codex-4418-grading.nQsiDx9x/target/release/deps
rustc --edition 2021 -O -L dependency="$d" --extern sha2="$(ls "$d"/libsha2-*.rlib)" --extern serde_json="$(ls "$d"/libserde_json-*.rlib)" --extern hex="$(ls "$d"/libhex-*.rlib)" --extern uor_r4_tokenizer="$(ls "$d"/libuor_r4_tokenizer-*.rlib)" grade.rs -o grade
/usr/bin/time -f '%e s wall' -o grade.time ./grade "$a" "$b" "$stage" "$fit" "$packet/fit.truth.jsonl" "$v" "$tok" summary.json
sha256sum grade grade.rs grade.sh grade.time summary.json > members.sha256
sha256sum --strict --status -c members.sha256
sha256sum members.sha256 summary.json
