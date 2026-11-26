#!/usr/bin/env bash
# shellcheck shell=bash
predecessor=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$predecessor/panel-input/predecessor-paths.sh"
held="$runs/20261125-codex-governing-source-pairs/held"
prior="$predecessor/ordinary-recipe-final-v1"
baseline="$predecessor/fit-physical-v1/models"
history="$predecessor/panel-v3"
ordinary_client="$predecessor/clients/v4/uor-chat"
ordinary_client_sha=a4f89685e5bb252dba8892a1649c679c8b9d0c05898ea4d29b495cc546be81bc
history_sha=3aeb205388d3c62d7599f792d62c2532ef4b79d1751319519b86983337a23b3b
methods="$runs/20261125-codex-within-prompt-scope-margin/panel-methods-v3/docs/loop/tasks/m2-train-grounded-replies/codex-4281/ordinary"

verify_seal() (
    cd "$1"
    sha256sum --strict --quiet -c SHA256SUMS
)

seal() (
    cd "$1"
    test ! -e SHA256SUMS
    find . -type f ! -name .seal.pending -print0 |
        LC_ALL=C sort -z | xargs -0 sha256sum > .seal.pending
    mv .seal.pending SHA256SUMS
)
