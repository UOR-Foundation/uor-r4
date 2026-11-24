#!/usr/bin/env bash
# Verify the detached FIT using only the portable bundle.
set -euo pipefail
r=$(realpath "${1:?sealed package root}")
digest=${2:?detached FIT digest}
(cd "$r/grade" &&
  printf '%s  FIT.sha256\n' "$digest" | sha256sum --quiet --strict -c - &&
  sha256sum --quiet --strict -c FIT.sha256)
(cd "$r" && sha256sum --quiet --strict -c grade/portable-inputs.sha256)
