#!/usr/bin/env bash
set -euo pipefail
umask 077
root=${1:?fit and capture root}
dispatcher=$(realpath "${2:?pinned dispatch script}")
grader=$(realpath "${3:?pinned grader}")
printf '%s  %s\n' 523cbf6bd6cb0261d0cb2fa58e7c0d1e90bbe3963be0807bd9600528b9f364e5 "$dispatcher" | sha256sum --strict --status -c -
test -s "$root/fit/COMPLETE"
(cd "$root/fit" && sha256sum --strict --status -c members.sha256)
for arm in aligned exchanged; do
    model="$root/fit/$arm/endpoint/model.uorbfy03"
    pin=$(jq -er --arg arm "$arm" 'select(.step==3425 and .identity.arm==$arm)|.model_sha256' "$root/fit/$arm/endpoint/receipt.json")
    "$dispatcher" "$model" "$pin" "$root/$arm" "$grader" 16c1fe4a6892ce23d3d69d58d42ed58a14b2228da8ba9908d131045c722ebcc5
done
