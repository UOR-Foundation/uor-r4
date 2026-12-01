#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)
prior=$repo/docs/loop/tasks/m2-train-grounded-replies/codex-4416/client
shared=2b4a6bb5f8cac2048257674989c0a29543ceec4f
stage=$(mktemp -d "${TMPDIR:-/tmp}/uor-4418-restore.XXXXXXXX")
TMPDIR=$stage bash "$prior/restore.sh"
shopt -s nullglob
restored=("$stage"/uor-4416-restore.*/uor-4415-client.*)
[[ ${#restored[@]} == 1 && -d "${restored[0]}" ]]
operator=()
while read -r digest path; do
    operator+=("$path")
done < "$here/shared-operator.sha256"
cd "${restored[0]}"
git apply --check "$here/p4-source-writer.patch"
git apply "$here/p4-source-writer.patch"
if git -C "$repo" cat-file -e "$shared^{commit}" 2>/dev/null; then
    git -C "$repo" archive "$shared" "${operator[@]}" | tar -x
else
    (
        cd "$repo"
        shasum -a 256 --check --quiet "$here/shared-operator.sha256"
    )
    for path in "${operator[@]}"; do
        cp "$repo/$path" "$path"
    done
fi
shasum -a 256 --check --quiet "$here/shared-operator.sha256"
shasum -a 256 --check --quiet "$here/source-closure.sha256"
printf '4418 restored source: %s\n' "$PWD"
