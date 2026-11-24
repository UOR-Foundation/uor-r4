#!/usr/bin/env bash
set -euo pipefail
g=$(realpath "${1:?new grade directory}")
p=$(realpath "${2:?sealed predecessor grade directory}")
mkdir "$g/inherited"
for name in addresses guard job-guard physical references successor; do
  (cd "$p" && awk -v file="inherited/$name.jq" '$2 == file {print}' FIT.sha256 |
    sha256sum --quiet --strict -c -)
  cp "$p/inherited/$name.jq" "$g/inherited/"
done
(cd "$p" && awk '$2 == "./value.jq" {print}' FIT.sha256 | sha256sum --quiet --strict -c -)
cp "$p/value.jq" "$g/inherited/"
(cd "$g" && sha256sum inherited/*.jq > inherited.sha256)
