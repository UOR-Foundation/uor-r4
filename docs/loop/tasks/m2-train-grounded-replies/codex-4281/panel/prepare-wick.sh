#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
study="$runs/20261125-codex-within-prompt-scope-margin"
predecessor="$runs/20261125-codex-bound-instruction-state"
source "$predecessor/panel-input/predecessor-paths.sh"
out=$(realpath -m "${1:?new design directory}")
on_wick
[[ $out == "$study"/panel-design-v* && ! -e $out ]]
check_hash "$codec_sha" "$codec"
export CARGO_TARGET_DIR="$study/panel-target"
cargo build --release --locked --offline --manifest-path "$here/Cargo.toml"
binary="$CARGO_TARGET_DIR/release/within-prompt-scope-panel"
mkdir "$out"
"$binary" prepare "$codec" "$out/fresh" | tee "$out/fixture.txt"
jq -e '
  . as $rows |
  group_by([.family,.fact]) | map({family:.[0].family,fact:.[0].fact,rows:length}) |
  if length==4 and all(.[];.rows==64) then
    {cells:.,rows:($rows|length),take:([$rows[]|select(.admission=="take")]|length),
     defer:([$rows[]|select(.admission=="defer")]|length),
     wording_and_facts:[$rows|group_by(.family)[] |
       {family:.[0].family, fact_pairs:[group_by(.fact)[]|.[0].fact_spans[]|{role,value}]}]}
  else error("wrong factorial enrollment") end' "$out/fresh/reference.json" > "$out/enrollment.json"
sha256sum "$here/"{Cargo.toml,Cargo.lock,prepare-wick.sh,src/main.rs} "$binary" "$codec" > "$out/authority.sha256"
(cd "$out" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS)
sha256sum "$out/"{SHA256SUMS,fresh/reference.json}
