#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?new Wick root}")
p="$(dirname "$r")/20261124-codex-jobsuccessor"
mkdir -p "$r/shared" "$r/verification"
for file in independent.jq paired.jq donors.json tokenizer.json inherited.sha256; do
  if [[ ! -e $r/shared/$file ]]; then cp "$p/shared/$file" "$r/shared/$file"; fi
  cmp "$p/shared/$file" "$r/shared/$file"
done
(cd "$r/shared" && sha256sum --strict -c inherited.sha256)
cp "$p/analysis/path.jq" "$r/shared/successor-path.jq"
(cd "$r/shared" && echo "7cdb5015793d671cecfdf1075abb05fb51284616bf5af240707db3491c77d367  successor-path.jq" | sha256sum --strict -c -)
sha256sum --strict --quiet -c "$p/results/runtime.sha256"
echo 'Inherited tokenizer, shared scorer, #4244 writer, D11 and fact reader verified.'
