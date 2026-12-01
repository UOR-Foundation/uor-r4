#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick && $# -eq 2 ]]
here=$(dirname -- "$(realpath -- "$0")")
(
    cd -- "$here"
    sha256sum --check --status shard-build.sha256
)
source "$here/../../codex-4379/gpu/wick-lease.sh"
exec "$here/shard" "$@"
