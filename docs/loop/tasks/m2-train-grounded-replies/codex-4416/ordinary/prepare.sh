#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 2 ]] || exit 2
fit=$(realpath "$1"); fit_sha=$2
(cd "$fit" && printf '%s  members.sha256\n' "$fit_sha" | sha256sum --strict --status -c - && sha256sum --strict --status -c members.sha256)
root=/mnt/plexpool/uor-r4-corpus/runs
release=$(mktemp -d "$root/codex-4416-ordinary-release.XXXXXXXX")
here=$(cd "$(dirname "$0")" && pwd)
pin(){ local p; p=$(realpath "$1"); jq -nc --arg p "$p" --arg h "$(sha256sum "$p" | cut -d ' ' -f1)" '{path:$p,sha256:$h}'; }
heads='{}'
for arm in zero aligned-441600 exchanged-441600 aligned-441601 exchanged-441601; do
  heads=$(jq -c --arg a "$arm" --argjson p "$(pin "$fit/$arm.uorps")" '.+{($a):$p}' <<<"$heads")
done
jq -n --argjson script "$(pin "$here/capture.sh")" --argjson client "$(pin "$root/private-4416-source-operator.5XKluO5W/release-target/release/uor-chat")" --argjson artifact "$(pin "$root/20261126-antigravity-p4-qual-r2/artifacts/p4.d11")" --argjson tokenizer "$(pin "$root/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json")" --argjson blind "$(pin "$root/codex-4416-ordinary-packet.aGuvvpLR/blind.jsonl")" --argjson heads "$heads" --arg out "$root/codex-4416-cold-${release##*.}" '{script:$script,client:$client,artifact:$artifact,tokenizer:$tokenizer,blind:$blind,heads:$heads,cap:32,concurrency:2,out:$out}' > "$release/proposed.json"
sha256sum "$release/proposed.json"
