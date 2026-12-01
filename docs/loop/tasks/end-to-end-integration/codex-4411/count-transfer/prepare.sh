#!/usr/bin/env bash
set -euo pipefail
shopt -s inherit_errexit
umask 077
export LC_ALL=C
here=$(dirname "$(realpath "$0")")
source "$here/lib.sh"
[[ $(hostname -s) == wick && $# == 4 ]] ||
    fail 'usage on Wick: prepare.sh NATIVE_TRANSFER_RUN SEALED_COUNT_TRAIN NEW_RELEASE NEW_OUTPUT'
native=$(realpath -m -- "$1")
count=$(realpath -m -- "$2")
release=$(realpath -m -- "$3")
out=$(realpath -m -- "$4")
fresh "$release" release
fresh "$out" run
[[ $(dirname "$release") == "$(dirname "$out")" ]]
pins=$(inputs "$native" "$count")
mkdir "$release"
cp "$here"/{dispatch.sh,lib.sh,parity.jq,SHEET.md} "$release/"
jq -n --argjson inputs "$pins" --arg run "$out" --arg uuid "$gpu" \
    --arg dispatch "$(sha "$release/dispatch.sh")" --arg lib "$(sha "$release/lib.sh")" \
    --arg parity "$(sha "$release/parity.jq")" --arg sheet "$(sha "$release/SHEET.md")" '
    {schema:"uor-r4.4411-count-transfer-go/1",cohort:"transfer",rows:200,groups:50,cap:32,gpu_uuid:$uuid,
     run_root:$run,inputs:$inputs,source:{dispatch:$dispatch,lib:$lib,parity:$parity,sheet:$sheet}}' \
    > "$release/GO.json"
sha256sum "$release/GO.json"
