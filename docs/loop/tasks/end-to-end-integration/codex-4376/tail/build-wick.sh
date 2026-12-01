#!/usr/bin/env bash
set -euo pipefail
umask 077
r=/mnt/plexpool/uor-r4-corpus/runs
[[ "$(hostname -s)" == wick ]]
out=${1:?fresh Wick build directory}
[[ "$out" == "$r/"* ]]
mkdir "$out"
carry="$r/20261128-codex-compact-human-carry"
deps="$carry/target/release/deps"
prior="$carry/build/docs/loop/tasks/end-to-end-integration/codex-4360/runner/src/bin/device.rs"
printf '9d3dcbf8f7a2c7918480bed06533f7338bbd2cb964e60558edee88273c526a22  %s\n' "$prior" | sha256sum --strict -c -
# Keep the prior driver and launch implementation intact. Deserialize its captured state.
sed -e 's/^fn main()/fn compact_replay_main()/' \
    -e 's/^#\[derive(Clone, Debug, PartialEq, Eq, Serialize)\]/#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]/' \
    "$prior" > "$out/compact.rs"
src="$(dirname "$(realpath "$0")")/replay.rs"
external=()
for crate in cudarc hex serde serde_json sha2 uor_r4_native_vector; do
    matches=("$deps/lib${crate}-"*.rlib)
    [[ ${#matches[@]} -eq 1 && -f ${matches[0]} ]]
    external+=(--extern "$crate=${matches[0]}")
done
COMPACT_REPLAY="$(realpath "$out/compact.rs")" \
    "$HOME/.cargo/bin/rustup" run 1.97.1 rustc --edition 2021 -O -L "dependency=$deps" "${external[@]}" "$src" -o "$out/replay"
sha256sum "$src" "$out/compact.rs" "$out/replay" > "$out/build.sha256"
