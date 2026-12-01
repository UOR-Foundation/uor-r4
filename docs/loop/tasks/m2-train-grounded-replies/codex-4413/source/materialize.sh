#!/usr/bin/env bash
set -euo pipefail
[[ $# == 1 && ! -e "$1" ]] || { echo 'supply a new output directory' >&2; exit 2; }
here=$(cd -- "$(dirname -- "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
base=$(cat "$here/base-commit")
mkdir -- "$1"
out=$(cd -- "$1" && pwd)
while IFS=$'\t' read -r name mode origin; do
    mkdir -p -- "$(dirname -- "$out/$name")"
    if [[ $origin == '-' ]]; then
        cp -- "$here/new/$name" "$out/$name"
    else
        git -C "$root" show "$base:$origin" > "$out/$name"
    fi
    chmod "$mode" "$out/$name"
done < "$here/sources.tsv"
(cd "$out"; shasum -a 256 -c bundle-members.sha256)
