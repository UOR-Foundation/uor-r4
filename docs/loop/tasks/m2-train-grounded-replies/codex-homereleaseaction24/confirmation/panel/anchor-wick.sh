#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?confirmation run on Wick}")
p="$r/panel"
sealed="$p/frozen"
anchor=$(sed 's/.*  //' "$sealed/anchor-executable.sha256")
(cd "$sealed" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256 anchor-executable.sha256)
date -u +%FT%T.%NZ > "$p/anchor-start.utc"
mkdir -p "$r/grades"
for group in fresh regress historical abstain; do
    bash "$sealed/recipe/run-wick.sh" "$sealed" "$group" "$anchor" "$p/anchor-$group" anchor
done
date -u +%FT%T.%NZ > "$p/anchor-serving-complete.utc"
for group in fresh regress historical; do
    bash "$sealed/recipe/grade-wick.sh" "$sealed" "$group" "$p/anchor-$group" "$r/grades/$group-anchor"
done
bash "$sealed/recipe/abstain-grade-wick.sh" "$sealed" "$p/anchor-abstain" "$r/grades/abstain-anchor"
date -u +%FT%T.%NZ > "$p/anchor-complete.utc"
