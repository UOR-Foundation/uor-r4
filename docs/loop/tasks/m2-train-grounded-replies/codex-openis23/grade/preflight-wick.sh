#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261123-codex-retryseed"
candidate="$root/writer"
old="$prior/writer/target/release/direct-retry-writer"
new="$candidate/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
blind="$root/capture/blind-writer-input.json"
driver="$root/analysis/dispatch-wick.sh"
sha256sum "$old" "$new" "$d11" "$blind" "$driver" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
  0a4cbf584f7cb103c0d894398ede0231d898629d73bde4fa2a8f9942e0c698bd "$old" \
  2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
  f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
  266a3ddec003e127998af1b1f9ee46b265946e4b0751aa482252cf31b7a92baa "$prior/writer/CANDIDATE.sha256" \
  71a482c2f1492b80f94a7a98989aaaebb410584d864023e765ab53f34e6b5c91 "$prior/grade/FIT.sha256" \
  8bc5ded6039db5d49f9ae914a05da277c9e9aaa22b91fc2538fe65d2d7f1c254 "$prior/results/raw.sha256" \
  a666da6b9fa1df81efe5035cf24a0756699c8a974d83ae63fad829f739a1b41d "$store/20261123-codex-homeseed/grade/score.jq" \
  5c067a81efecef180877269c40b4c22ad80bc1e1701a0510ed2f75c7708ee8ae "$blind" \
  3cf66e5e4ccd69f0353df736371d77f7bf8a6ccb4c1481e9a9fb9d30c8f37c74 "$root/capture/original-openers.json" \
  83d2902dac3642389eea0edac3c523a30b091d507a84543bb25369f0bbe84836 "$driver" > "$stage/inherited.sha256"
sha256sum --quiet --strict -c "$stage/inherited.sha256" "$stage/dispatch-inputs.sha256"
(cd "$prior/writer" && sha256sum --quiet --strict -c CANDIDATE.sha256)
(cd "$candidate" && sha256sum --quiet --strict -c CANDIDATE.sha256 && rg 'test result: ok. [1-9][0-9][0-9] passed; 0 failed;' runtime-tests.log && rg '1 rules?, 0 failed' native-space.log)
# Compare the actual inherited evidence operators and retry decision to their previously sealed source.
for operator in role_handoff home_entry fourth_home job_relation direct_retry_evidence; do
  file="crates/uor-r4-discrete/src/$operator.rs"
  cmp "$prior/writer/source/$file" "$candidate/source/$file"
done
cursor=crates/uor-r4-discrete/src/persistent_cursor_diagnostic.rs
cmp <(rg -A5 "let retry = match policy" "$prior/writer/source/$cursor") <(rg -A5 "let retry = match policy" "$candidate/source/$cursor")
cmp <(printf "%s\n" "$cursor" "docs/labs/question-causal-state/direct-retry/main.rs") "$candidate/changed-paths.txt"
bash packet-wick.sh "$root" "$stage/input" > "$stage/input.check"
bash calibrate-wick.sh "$root" "$stage/calibration" > "$stage/calibration.check"
sha256sum "$root/capture/SEAL-ROOTS.sha256" "$candidate/CANDIDATE.sha256" "$pieces" > "$stage/seals.sha256"
cp "$stage/input/packet.json" packet.json
for f in inherited.sha256 dispatch-inputs.sha256 seals.sha256 input.check calibration.check; do cp "$stage/$f" "$f"; done
test ! -e "$root/results"
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.utc FIT.md preflight-wick.sh packet-wick.sh calibrate-wick.sh grade-wick.sh score-wick.sh packet.jq opener-packet.jq finite-packet.jq open.jq report.jq \
  packet.json inherited.sha256 dispatch-inputs.sha256 seals.sha256 input.check calibration.check > "$stage/FIT.sha256"
sha256sum --quiet --strict -c "$stage/FIT.sha256"
ln "$stage/FIT.sha256" FIT.sha256
