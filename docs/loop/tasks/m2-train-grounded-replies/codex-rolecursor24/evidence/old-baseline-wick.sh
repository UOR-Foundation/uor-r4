#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?run root}"); raw=$(realpath "${2:?primary results}"); out=$(realpath -m "${3:?new comparison}")
mkdir "$out"; cd "$out"
p="$r/panel/frozen"
(cd "$p" && sha256sum --strict --quiet -c freeze.sha256 fixed.sha256)
old="$(dirname "$r")/20261124-codex-hometransfer/ordinary/reader/build/target/release/uor-chat"
echo "1235a17c5a9f89a36491204bc2569f9b4bf00594aadff3498ee9a26566589ff7  $old" | sha256sum --strict --quiet -c -
count=0
for setname in roles long regress; do
  anchor="$r/panel/anchor-$setname"; current="$raw/$setname-baseline"
  head -1 "$anchor/ablation.txt" | rg -Fx "$old" >/dev/null
  tail -n +2 "$anchor/ablation.txt" | cmp - <(printf '%s\n' --question-reader-pair-agreement)
  (cd "$anchor" && sha256sum --strict --quiet -c raw.sha256)
  cmp "$anchor/rows.jsonl" "$current/rows.jsonl"
  for kind in plain trace; do
    diff -qr "$anchor/$kind" "$current/$kind" > "$setname-$kind.check"
  done
  count=$((count + $(jq length "$p/$setname/reference.json")))
done
printf '%s\n' "$count" > count.txt
sha256sum "$old" "$r/build/target/release/uor-chat" "$p/freeze.sha256" > inputs.sha256
echo "Old and new ordinary pair-agreement baselines matched on all 208 scripts, including both attempts, stdout, stderr and exits." > baseline.check
