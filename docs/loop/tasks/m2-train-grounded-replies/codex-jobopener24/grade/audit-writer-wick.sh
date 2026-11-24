#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?sealed Wick root}")
out=$(realpath -m "${2:?new writer audit directory}")
w="$r/writer"
prior="$(dirname "$r")/20261124-codex-posthomerelease/writer"
mkdir "$out"
(
  cd "$prior"
  printf '%s  CANDIDATE.sha256\n' 1c7a04dcc165fe5daa296172b84ef05b90163524628653854188da26d93cad92 |
    sha256sum --strict -c -
  sha256sum --strict -c CANDIDATE.sha256 executable.sha256 source-tree.sha256
) > "$out/predecessor.check"
(
  cd "$w"
  sha256sum --strict -c CANDIDATE.sha256
  sha256sum --strict -c source-tree.sha256
) > "$out/writer.check"
(
  cd "$w/source"
  patch --batch --reverse --dry-run --fuzz=0 -p1 -i "$w/recipe/writer.patch"
) > "$out/patch.check"
awk '/^\+\+\+ b\// {print "source/" substr($2,3)}' "$w/recipe/writer.patch" | sort > "$out/expected-changes.txt"
awk '{print $2}' "$prior/source-tree.sha256" | sort > "$out/previous-source-files.txt"
awk '{print $2}' "$w/source-tree.sha256" | sort > "$out/current-source-files.txt"
cmp "$out/previous-source-files.txt" "$out/current-source-files.txt"
comm -23 <(sort "$prior/source-tree.sha256") <(sort "$w/source-tree.sha256") |
  awk '{print $2}' | sort > "$out/actual-changes.txt"
cmp "$out/expected-changes.txt" "$out/actual-changes.txt"
sha256sum "$w/target/release/statement-release" "$w/recipe/writer.patch" "$w/CANDIDATE.sha256" > "$out/runtime.sha256"
(cd "$out" && sha256sum ./*.check ./*.txt runtime.sha256 > WRITER-AUDIT.sha256)
