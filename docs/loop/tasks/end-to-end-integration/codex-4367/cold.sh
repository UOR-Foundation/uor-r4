#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 9 ]] || {
    echo 'usage: cold.sh VERIFIER VERIFIER_SHA ORIGINAL_CLI TOKENIZER ACTIVE PROMPTS GPU_OUTPUT GPU_ROWS_SHA NEW_COLD_OUTPUT' >&2
    exit 2
}
[[ $2 =~ ^[0-9a-f]{64}$ && $8 =~ ^[0-9a-f]{64}$ ]]
printf '%s  %s\n' "$2" "$1" | sha256sum --strict --status -c -
exec "$1" "$2" "$3" "$4" "$5" "$6" "$7" "$8" "$9"
