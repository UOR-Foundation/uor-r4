#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?sealed writer root}")
rebuild=$(realpath "${2:?fresh build root}")
prior=$(realpath "${3:?predecessor run}")
recipe=$(realpath "$(dirname "$0")")
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256 source-tree.sha256)
bash "$recipe/build-wick.sh" "$rebuild" "$prior/writer"
(cd "$rebuild" && sha256sum -c --quiet "$writer/source-tree.sha256")
bash "$recipe/finite-wick.sh" "$rebuild" "$prior"
for found in "$writer"/finite/*.json "$writer"/finite/*.check "$writer"/finite/*.stderr; do
    cmp "$found" "$rebuild/finite/${found##*/}"
done
(
  cd "$rebuild"
  sha256sum target/release/statement-release native-space.log runtime-tests.log finite/{matrix.json,summary.json}
) > "$rebuild/RECONSTRUCTION.sha256"
