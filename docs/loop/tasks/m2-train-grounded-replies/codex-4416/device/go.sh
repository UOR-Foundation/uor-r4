#!/usr/bin/env bash
# Create a phase-specific GO. Independent reviewer separately binds this exact issued file.
set -euo pipefail
umask 077
[[ $# -ge 3 && $# -le 5 ]] || exit 2
phase=$1; stage=$(realpath "$2"); members_hash=$3
root=/mnt/plexpool/uor-r4-corpus/runs
packet=$root/private-4416-p4-source-entry-packet.eYbbtkkn
pin() { local path; path=$(realpath "$1"); jq -nc --arg p "$path" --arg h "$(sha256sum "$path"|cut -d ' ' -f1)" '{path:$p,sha256:$h}'; }
(cd "$stage" && printf '%s  members.sha256\n' "$members_hash" | sha256sum --status --strict -c - && sha256sum --strict --status -c members.sha256)
case "$phase" in
  finite) [[ $# == 3 ]]; scope=synthetic-native-source-entry-only; sheet=FINITE;;
  train) [[ $# == 4 ]]; scope=opened-4338-article-disjoint-train-only; sheet=TRAIN;;
  cold) [[ $# == 5 ]]; scope=opened-4338-and-historical-controls-source-cold-read-only; sheet=TRAIN;;
  *) exit 2;;
esac
inputs='{}'; finite=null
add() { inputs=$(jq -c --arg k "$1" --argjson p "$(pin "$2")" '.+{($k):$p}' <<<"$inputs"); }
if [[ $phase != finite ]]; then
  finite=$(pin "$4/members.sha256")
  add artifact "$root/20261126-antigravity-p4-qual-r2/artifacts/p4.d11"
  add tokenizer "$root/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json"
  add packet_members "$packet/PACKET.sha256"
  add fit_blind "$packet/packet/fit.input.jsonl"
  if [[ $phase == train ]]; then
    add fit_truth "$packet/packet/fit.truth.jsonl"
  else
    add internal_blind "$packet/packet/internal-eval.input.jsonl"
    add controls_blind "$packet/packet/protected-controls.input.jsonl"
    add fit_members "$5/members.sha256"
  fi
fi
release=$(mktemp -d "$root/codex-4416-$phase-release.XXXXXXXX")
suffix=${release##*.}
out=$root/codex-4416-source-entry-$phase-run-$suffix
jq -n --arg scope "$scope" --argjson order "$(pin "$stage/$sheet-ORDER.md")" --argjson sheet "$(pin "$stage/$sheet-SHEET.md")" --argjson members "$(pin "$stage/members.sha256")" --arg image "$(sha256sum "$stage/objects/source_entry.sm_89.cubin"|cut -d ' ' -f1)" --argjson inputs "$inputs" --argjson finite "$finite" --arg out "$out" '{schema:"uor-r4.4416-source-entry-go/1",scope:$scope,decision:"GO",author:"codex-gpu_link_4416",issued_by:"codex-top-session",order:$order,sheet:$sheet,members:$members,cubin_sha256:$image,gpu_uuid_hex:"7c813ad02151bb1d5efba3340b9a6a41",inputs:$inputs,finite_pass:$finite,output:$out}' > "$release/GO.json"
sha256sum "$release/GO.json"
