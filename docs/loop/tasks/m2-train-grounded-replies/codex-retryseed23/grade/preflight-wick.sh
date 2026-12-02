#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261123-codex-homeseed"
candidate="$root/writer"
old="$prior/writer/target/release/direct-retry-writer"
new="$candidate/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
blind="$root/capture/blind-writer-input.json"
sha256sum "$old" "$new" "$d11" "$blind" "$root/analysis/dispatch-wick.sh" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
  c5beb404fc7488f0a102f9ee5937a3ca0b78f154a90db7ca5dab542e31b61e9f "$old" \
  2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
  f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
  f63fb715abb82a77addea9737f6f8c49beb3520903f0fa778a2ac4a2dcc5b9a2 "$prior/writer/CANDIDATE.sha256" \
  a666da6b9fa1df81efe5035cf24a0756699c8a974d83ae63fad829f739a1b41d "$prior/grade/score.jq" \
  4bb0d78f40313fce09f3e950bd542e1c81935657672bebefb65b4bf9f5576d47 "$blind" > "$stage/inherited.sha256"
sha256sum --quiet --strict -c "$stage/inherited.sha256" "$stage/dispatch-inputs.sha256"
(cd "$prior/writer" && sha256sum --quiet --strict -c CANDIDATE.sha256)
(cd "$candidate" && sha256sum --quiet --strict -c CANDIDATE.sha256 &&
  cmp <(head -n 339 "$prior/writer/source/crates/uor-r4-discrete/src/home_entry.rs") <(head -n 339 source/crates/uor-r4-discrete/src/home_entry.rs) &&
  cmp "$prior/writer/source/crates/uor-r4-discrete/src/fourth_home.rs" source/crates/uor-r4-discrete/src/fourth_home.rs &&
  rg 'test result: ok. [1-9][0-9][0-9] passed; 0 failed;' runtime-tests.log && rg '1 rules?, 0 failed' native-space.log)
bash packet-wick.sh "$root" "$stage/input" > "$stage/input.check"
bash calibrate-wick.sh "$root" "$stage/calibration" > "$stage/calibration.check"
sha256sum "$root/capture/SEAL-ROOTS.sha256" "$candidate/CANDIDATE.sha256" "$pieces" > "$stage/seals.sha256"
cp "$stage/input/packet.json" packet.json
for f in inherited.sha256 dispatch-inputs.sha256 seals.sha256 input.check calibration.check; do cp "$stage/$f" "$f"; done
test ! -e "$root/results"
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.utc FIT.md preflight-wick.sh packet-wick.sh calibrate-wick.sh grade-wick.sh score-wick.sh packet.jq retry.jq report.jq \
  packet.json inherited.sha256 dispatch-inputs.sha256 seals.sha256 input.check calibration.check > "$stage/FIT.sha256"
sha256sum --quiet --strict -c "$stage/FIT.sha256"
ln "$stage/FIT.sha256" FIT.sha256
