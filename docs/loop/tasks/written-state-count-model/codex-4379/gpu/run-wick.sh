#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick && $# -eq 2 ]]
here=$(dirname -- "$(realpath -- "$0")")
(cd "$here" && sha256sum --strict --status -c build.sha256)

source "$here/wick-lease.sh"
"$here/emit" "$1" "$2"
