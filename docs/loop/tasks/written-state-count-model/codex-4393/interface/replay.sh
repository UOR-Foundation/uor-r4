#!/usr/bin/env bash
set -euo pipefail
if [[ $# != 2 ]]; then echo 'usage: replay.sh STOCK_FEATURES_JSONL TRAIN_GRADE_JSON' >&2; exit 2; fi
feature=$(realpath "$1")
grade=$(realpath "$2")
unit=$(cd "$(dirname "$0")" && pwd)
printf '%s  %s\n' b61b368e1d7bc8dd546c4fd351066baa6a36daab09bd1c23435f4fb6b0fbd967 "$feature" \
  4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8 "$grade" | sha256sum --strict -c -
for study in reach rivals; do
  jq -neS --slurpfile grade "$grade" -f "$unit/$study.jq" "$feature" | cmp - "$unit/$study.json"
done
