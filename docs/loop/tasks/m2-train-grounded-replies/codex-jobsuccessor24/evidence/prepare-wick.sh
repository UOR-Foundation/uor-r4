#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?new Wick root}")
p="$(dirname "$r")/20261124-codex-jobopener"
mkdir -p "$r/shared" "$r/verification"
for file in independent.jq paired.jq donors.json tokenizer.json inherited.sha256; do
  if [[ ! -e $r/shared/$file ]]; then cp "$p/shared/$file" "$r/shared/$file"; fi
  cmp "$p/shared/$file" "$r/shared/$file"
done
(cd "$r/shared" && sha256sum --strict -c inherited.sha256)
sha256sum --strict --quiet -c "$p/results/runtime.sha256"
echo 'Inherited tokenizer, shared scorer, #4243 writer, D11 and fact reader verified.'
