#!/usr/bin/env bash
# Retain the held evidence and runtime inputs. Full source trees are recoverable
# from their Git revision or predecessor patch chain, also retained on Wick ZFS.
set -euo pipefail
r=$(realpath "${1:?Wick run}")
a=$(realpath -m "${2:?new archive root}")
mkdir -p "$a"
test ! -e "$a/evidence.tar.zst"
cd "$r"
{
  find results grades grade analysis diagnosis -type f
  find capture -type f ! -path '*/target/*' ! -name prior-rows.json ! -name prior-turns.txt
  find writer -maxdepth 1 -type f
  find writer/finite writer/recipe reader/bin reader/state -type f
  find reader/probes -path reader/probes/rebuild-v1 -prune -o -type f -print
  find reader -maxdepth 1 -type f
  find reader/recipe -maxdepth 1 -type f ! -name '*.tar'
  for f in independent verification recipes; do [[ ! -d $f ]] || find "$f" -type f; done
  for f in replay.check independent.check; do [[ ! -f $f ]] || echo "$f"; done
  echo writer/target/release/factbind-batch
  echo writer/target/release/uor-chat
} | LC_ALL=C sort -u > "$a/files.txt"
tar -I 'zstd -T2 -8' -cf "$a/evidence.tar.zst" -T "$a/files.txt"
(cd "$a" && sha256sum evidence.tar.zst > SHA256SUMS)
test "$(tar -I zstd -tf "$a/evidence.tar.zst" | wc -l)" = "$(wc -l < "$a/files.txt")" || {
  # Leading whitespace from wc varies by platform.
  test "$(tar -I zstd -tf "$a/evidence.tar.zst" | wc -l)" -eq "$(wc -l < "$a/files.txt")"
}
mkdir "$a/readback"
tar -I zstd -xf "$a/evidence.tar.zst" -C "$a/readback"
while IFS= read -r f; do cmp "$r/$f" "$a/readback/$f"; done < "$a/files.txt"
(cd "$a/readback/reader" && sha256sum --quiet --strict -c BINDING.sha256)
(cd "$a/readback/grades" && sha256sum --quiet --strict -c graded.sha256)
for f in "$a"/readback/results/*/; do (cd "$f" && sha256sum --quiet --strict -c raw.sha256); done
wc -l "$a/files.txt"
wc -c "$a/evidence.tar.zst"
cat "$a/SHA256SUMS"
echo 'All archived members and raw outcome manifests verified after extraction.'
