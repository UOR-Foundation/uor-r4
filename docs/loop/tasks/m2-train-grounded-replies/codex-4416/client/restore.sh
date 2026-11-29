#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)
prior=$repo/docs/loop/tasks/written-state-count-model/codex-4415/client
stage=$(mktemp -d "${TMPDIR:-/tmp}/uor-4416-restore.XXXXXXXX")
TMPDIR=$stage bash "$prior/restore.sh"
shopt -s nullglob
restored=("$stage"/uor-4415-client.*)
[[ ${#restored[@]} == 1 && -d "${restored[0]}" ]]
cd "${restored[0]}"
git apply "$here/p4-source-entry.patch"
shasum -a 256 --check --quiet "$here/source-closure.sha256"
printf '4416 restored source: %s\n' "$PWD"
