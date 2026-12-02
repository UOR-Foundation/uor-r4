#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?new Wick root}")
p="$(dirname "$r")/20261124-codex-jobvalueentry"
mkdir -p "$r/shared" "$r/verification"
for file in donors.json tokenizer.json; do
  if [[ ! -e $r/shared/$file ]]; then cp "$p/shared/$file" "$r/shared/$file"; fi
  cmp "$p/shared/$file" "$r/shared/$file"
done
sed -nE '/ (donors|tokenizer)[.]json$/p' "$p/shared/inherited.sha256" > "$r/shared/inherited.sha256"
(cd "$r/shared" && test "$(wc -l < inherited.sha256)" -eq 2 && sha256sum --strict -c inherited.sha256)
(cd "$p/results" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
echo 'Tokenizer, row key donors and original-job predecessor verified.'
