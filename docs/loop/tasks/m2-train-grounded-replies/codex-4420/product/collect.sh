#!/usr/bin/env bash
set -euo pipefail
cd /mnt/plexpool/uor-r4-corpus/runs
a=codex-4420-full-prior-O9OLfuGj
b=codex-4420-legal-results.MC6J30G9
stage=private-4420-legal.5G5j9v6K
fit=codex-4418-writer-run-pod63229579-v6
truth=private-4419-transport-bound.sdsYnLCM
bfs=private-4418-source-writer-device-v6.b5dEyES9/objects/lexical-bfs.bin
tokenizer=20261128-codex-lexical-transfer/portable/inputs/tokenizer.json
verify() {
  (cd "$1"; printf '%s  members.sha256\n' "$2" | sha256sum --strict -c -; sha256sum --strict -c members.sha256) >&2
}
verify "$a" 769913cadf7460194a7e1859d3f289605571ccfed2ec7eb8a8c10ac978afb4c3
verify "$b" 1cecca6aef067a44ad20928de4433300b73d470c8909acecca33416d6702ae4b
cmp "$b/stage-members.sha256" "$stage/members.sha256"
verify "$stage" 68a9c46989cdc2b90c0ac9bc5c333014e468b62a8f05c3d16423253069850bd6
verify "$fit" e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07
verify "$truth" 2a4b943065f7e86a8e88329abd384620dc2f22343f01790f67b3849dd95200d0
printf '%s  %s\n' \
  a25ab88a801890618d5e61c892ff8aaf778606ef4f7f43cd288a70d65243fc51 "$bfs" \
  a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" \
  | sha256sum --strict -c - >&2
tar cf - "$a"/{rows.jsonl,roots.bin,prior-q48-le.bin} "$b"/{carry.u16le,settings.tsv} \
  "$stage/probe-rows.jsonl" "$fit"/{441600-masked,441601-masked}.uorpw \
  "$truth"/{truth,441600-masked,441601-masked}.tsv "$bfs" "$tokenizer"
