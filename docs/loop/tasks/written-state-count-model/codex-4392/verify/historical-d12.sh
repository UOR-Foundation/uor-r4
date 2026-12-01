#!/usr/bin/env bash
set -euo pipefail

source_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
cd "$HOME/uor-codex/20261118-paired-role-fence/role/panels"
printf '%s\n' 'ed720b1dd246effe849bdc0636a937d74986cbceb13162a392799f713f2150c5  SHA256SUMS' |
  sha256sum --strict --status -c -
awk '$2 == "train-grade.json" || $2 == "train-blind.json"' SHA256SUMS |
  sha256sum --strict --status -c -
jq -eS -f "$source_dir/historical-d12.jq" train-grade.json
