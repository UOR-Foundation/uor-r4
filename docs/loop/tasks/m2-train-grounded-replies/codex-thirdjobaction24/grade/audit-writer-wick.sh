#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
out=$(realpath -m "${2:?new writer audit directory}")
w="$r/writer"
p="$(dirname "$r")/20261124-codex-jobvalueentry/writer"
mkdir "$out"
(cd "$p" &&
  printf '%s  CANDIDATE.sha256\n' ea18432d8cc54847149ef21853381763e44dbeef3fb106f0a2840dd8a65ce4bf |
    sha256sum --strict -c - &&
  sha256sum --strict -c CANDIDATE.sha256 executable.sha256 source-tree.sha256) > "$out/predecessor.check"
(cd "$w" && sha256sum --strict -c CANDIDATE.sha256 executable.sha256 source-tree.sha256) > "$out/writer.check"
(cd "$w/source" && patch --batch --reverse --dry-run --fuzz=0 -p1 -i "$w/recipe/writer.patch") > "$out/patch.check"
awk '/^\+\+\+ b\// {print "source/" substr($2,3)}' "$w/recipe/writer.patch" | LC_ALL=C sort > "$out/patch-paths.txt"
comm -13 <(LC_ALL=C sort "$p/source-tree.sha256") <(LC_ALL=C sort "$w/source-tree.sha256") |
  awk '{print $2}' | LC_ALL=C sort > "$out/changed-paths.txt"
cmp "$out/patch-paths.txt" "$out/changed-paths.txt"
comm -23 <(awk '{print $2}' "$p/source-tree.sha256" | LC_ALL=C sort) \
  <(awk '{print $2}' "$w/source-tree.sha256" | LC_ALL=C sort) > "$out/removed-paths.txt"
test ! -s "$out/removed-paths.txt"
cmp "$w/source-tree-symlinks.txt" "$p/source-tree-symlinks.txt"
sha256sum "$w/target/release/statement-release" "$w/recipe/writer.patch" "$w/CANDIDATE.sha256" > "$out/runtime.sha256"
(cd "$out" && sha256sum ./*.check ./*.txt runtime.sha256 > WRITER-AUDIT.sha256)
