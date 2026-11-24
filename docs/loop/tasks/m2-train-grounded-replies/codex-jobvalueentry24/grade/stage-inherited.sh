#!/usr/bin/env bash
set -euo pipefail
g=$(realpath "${1:?new grade directory}")
prior=$(realpath "${2:?sealed predecessor grade directory}")
mkdir "$g/inherited"
for name in addresses guard job-guard physical references successor; do
  (cd "$prior" && awk -v name="./$name.jq" '$2 == name {print}' FIT.sha256 |
    sha256sum --quiet --strict -c -)
  cp "$prior/$name.jq" "$g/inherited/$name.jq"
done
(cd "$g" && sha256sum inherited/*.jq > inherited.sha256)
