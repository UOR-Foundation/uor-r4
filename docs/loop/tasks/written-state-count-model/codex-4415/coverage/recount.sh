#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd /mnt/plexpool/uor-r4-corpus/runs/20261127-codex-natural-reciprocal/custody-native-v2/native
printf '%s  %s\n' '1e3720e0a43a5115af4052cba5c3b4d0a4dce98a569cd2088d23949fc06bf677' train.openings.jsonl '9e5110e07c69a76aac6bcd0e2c48e2c04ef54158c92aae49e5153ad6ae8053b9' train-gold.jsonl '839769b4f96cebc90158d1fdb4107917f7556b2f17e72f680b69a22ad5d238a4' train-truth.jsonl | sha256sum --strict --status -c -
jq -en --slurpfile open train.openings.jsonl --slurpfile gold train-gold.jsonl --slurpfile truth train-truth.jsonl -f "$here/census.jq"
