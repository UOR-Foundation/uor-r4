#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261123-codex-homepara/writer"
candidate="$root/writer"
old="$prior/target/release/direct-retry-writer"
new="$candidate/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
blind="$root/capture/blind-writer-input.json"
sha256sum "$old" "$new" "$d11" "$blind" "$root/analysis/dispatch-wick.sh" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
  103479b188abc5ac13f1f27ae9dbe597ad2a610b419fb6e89227d7bd8bf622a3 "$old" \
  2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
  f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
  68e78c0e0d42fa40581a94e98fea867cd11b1f0cd9497875419c754d49593260 "$prior/CANDIDATE.sha256" \
  5e2a811a7c17684a5d0b977b0f6e27b53be231b74174a53a3192e1768f6e8b7a "$blind" > "$stage/inherited.sha256"
sha256sum --quiet --strict -c "$stage/inherited.sha256" "$stage/dispatch-inputs.sha256"
bash packet-wick.sh "$root" "$stage/input" > "$stage/input.check"
bash calibrate-wick.sh "$root" "$stage/calibration" > "$stage/calibration.check"
(cd "$prior" && sha256sum --quiet --strict -c CANDIDATE.sha256)
(cd "$candidate" && sha256sum --quiet --strict -c CANDIDATE.sha256 &&
  cmp changed-paths.txt <(printf '%s\n' crates/uor-r4-discrete/src/{conjunction,home_handoff,persistent_cursor_diagnostic}.rs docs/labs/question-causal-state/direct-retry/main.rs) &&
  cmp "$prior/source/crates/uor-r4-discrete/src/home_entry.rs" source/crates/uor-r4-discrete/src/home_entry.rs &&
  cmp "$prior/source/crates/uor-r4-discrete/src/fourth_home.rs" source/crates/uor-r4-discrete/src/fourth_home.rs &&
  rg 'test result: ok. 13[5-9] passed' runtime-tests.log && rg '1 rules?, 0 failed' native-space.log)
sha256sum "$root/capture/SEAL-ROOTS.sha256" "$candidate/CANDIDATE.sha256" "$pieces" > "$stage/seals.sha256"
cp "$stage/input/packet.json" packet.json
for f in inherited.sha256 dispatch-inputs.sha256 seals.sha256 input.check calibration.check; do cp "$stage/$f" "$f"; done
test ! -e "$root/results"
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.utc FIT.md preflight-wick.sh packet-wick.sh calibrate-wick.sh grade-wick.sh packet.jq score.jq summary.jq \
  comparison.jq packet.json inherited.sha256 dispatch-inputs.sha256 seals.sha256 input.check calibration.check > "$stage/FIT.sha256"
sha256sum --quiet --strict -c "$stage/FIT.sha256"
ln "$stage/FIT.sha256" FIT.sha256
