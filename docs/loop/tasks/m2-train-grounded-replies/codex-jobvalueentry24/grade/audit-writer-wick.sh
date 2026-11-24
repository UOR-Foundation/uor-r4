#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
out=$(realpath -m "${2:?new writer-audit directory}")
w="$r/writer"
prior="$(dirname "$r")/20261124-codex-jobsuccessor/writer"
mkdir "$out"
(
  cd "$prior"
  printf '%s  CANDIDATE.sha256\n' 64fad5c07f2d1fe33e44f3ccc6aa2b3bde7c3b9fef1f828ea115e33cd7b0da71 |
    sha256sum --strict -c -
  sha256sum --strict -c CANDIDATE.sha256 executable.sha256 source-tree.sha256
) > "$out/predecessor.check"
(cd "$w" && sha256sum --strict -c CANDIDATE.sha256 executable.sha256 source-tree.sha256) > "$out/writer.check"
(cd "$w/source" && patch --batch --reverse --dry-run --fuzz=0 -p1 -i "$w/recipe/writer.patch") > "$out/patch.check"
awk '/^\+\+\+ b\// {print "source/" substr($2,3)}' "$w/recipe/writer.patch" | LC_ALL=C sort > "$out/patch-paths.txt"
comm -13 <(LC_ALL=C sort "$prior/source-tree.sha256") <(LC_ALL=C sort "$w/source-tree.sha256") |
  awk '{print $2}' | LC_ALL=C sort > "$out/changed-paths.txt"
cmp "$out/patch-paths.txt" "$out/changed-paths.txt"
comm -23 <(awk '{print $2}' "$prior/source-tree.sha256" | LC_ALL=C sort) <(awk '{print $2}' "$w/source-tree.sha256" | LC_ALL=C sort) > "$out/removed-paths.txt"
test ! -s "$out/removed-paths.txt"
cmp "$w/source-tree-symlinks.txt" "$prior/source-tree-symlinks.txt"
sha256sum "$w/target/release/statement-release" "$w/recipe/writer.patch" "$w/CANDIDATE.sha256" > "$out/runtime.sha256"
(cd "$out" && sha256sum ./*.check ./*.txt runtime.sha256 > WRITER-AUDIT.sha256)
