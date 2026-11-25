#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick experiment root}")
out=$(realpath "${2:?diagnosis directory containing selector_probe.rs and train-key-map.json}")
rustc="${RUSTUP_HOME:-$HOME/.rustup}/toolchains/1.97.1-x86_64-unknown-linux-gnu/bin/rustc"
libs="$run/build/runtime-target/release/deps"
panel="$run/panel/frozen-v2"
raw="$run/raw/joint/held"
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
(cd "$raw" && sha256sum --strict --quiet -c raw.sha256 dispatch.sha256)
teacher="$panel/train/teacher.jsonl"
test "$(sha256sum "$teacher" | cut -d' ' -f1)" = "$(jq -r .teacher_sha256 "$out/train-key-map.json")"
test "$(sha256sum "$run/prefit/fit.request" | cut -d' ' -f1)" = "$(jq -r .fit_request_sha256 "$out/train-key-map.json")"
id=$(jq -er 'map(select(.wording=="proceedings" and .horizon==4)) | sort_by(.id) | first.id' "$panel/held/reference.json")
frame=$(head -n1 "$teacher" | jq -ec .frame)
jq -cen --arg id "$id" --argjson train_frame "$frame" \
  --slurpfile ref "$panel/held/reference.json" --slurpfile raw "$raw/rows.jsonl" '
  {capture: ($raw | map(select(.id==$id)) | first),
   reference: ($ref[0] | map(select(.id==$id)) | first), train_frame:$train_frame}' > "$out/fixture.json"
serde=("$libs"/libserde_json-*.rlib)
test "${#serde[@]}" -eq 1
"$rustc" --edition 2021 -L "dependency=$libs" \
  --extern "uor_r4_integer=$libs/libuor_r4_integer.rlib" --extern "serde_json=${serde[0]}" \
  "$out/selector_probe.rs" -o "$out/selector_probe"
"$out/selector_probe" "$run/trained/joint.d11" "$out/fixture.json" "$out/train-key-map.json" > "$out/result.json"
sha256sum "$libs/libuor_r4_integer.rlib" "$out/"{selector_probe.rs,train-key-map.json,fixture.json,result.json}
cat "$out/result.json"
