#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261124-codex-mismatchretry"
w="$root/writer"
old="$prior/writer/target/release/direct-retry-writer"
new="$w/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
blind="$root/capture/blind-writer-input.json"
driver="$root/analysis/dispatch-wick.sh"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
current="$root/capture/current-instruction-prompts.json"
opposite="$root/capture/opposite-instruction-prompts.json"
sha256sum "$old" "$new" "$d11" "$blind" "$current" "$opposite" "$driver" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
 5ce6dae78568824dfad8b01962389d965c55f0b65091bf86899c5bc74441e225 "$old" \
 74571fa28586e45ec7cf67e0ef5e3cff0ea2ec01a410d6866b756b2b2dda1734 "$new" \
 ea28688e111827b5c572e88c791c817cc40030dfe5416a924d0beb2a3368d165 "$w/CANDIDATE.sha256" \
 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
 8283e3e1783764791a6f03f0a4dc3ba6ee6b5cab766d38f5616ef506381e5203 "$blind" \
 0802fe327eb1ed85b11bf1909d4889e7dc9cf654e843c390f0c58fb30cdbe65c "$current" \
 3e3a9d9b738992e145039e912c9754cf1243b8aa3d9359fc6b965ad1eac801bc "$opposite" \
 25ad23a7a677223528850c6a12258b226c97fdaec688b8066f65877044113c0f "$prior/review-audit/recipe/AUDIT.sha256" \
 77f8f8d93e607a6e473f236ac44a7d46a9c64d97b2bf19f6648593d0b70008d4 "$root/grade/receipts.jq" \
 fab203b697a530373dd5a18bad0d555d9f6a90ac20c98dcb147fcac838d798d9 "$driver" \
 f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
 2829bc33e153755da8a756ef34929380cd0a84807b41cbb2b45d137aa35d3c91 "$root/capture/SEAL-ROOTS.sha256" \
 fdf12c9a59062b062d2e6d5545a82196d3c65f211147e73a18633f2a5adee8a5 "$root/capture/original-openers.json" \
 f0d32ad86d0b6c9109adb24a449b52b8128a1526be2fef228a96cf1b1fdcae47 "$prior/writer/CANDIDATE.sha256" \
 0b676766ab2d1bc98eadb505ee5a5320e10eb0346453294c39803fe6f12bdff6 "$prior/grade/FIT.sha256" \
 d1461f85b65e6df3e58f05697003bc5e8f6baf8da4fadf163282ca9c16dfb4aa "$prior/results/raw.sha256" \
 e05996810b4e40f6f6df59284af2899293fe579b1c8c33995aba233cbe0b4cbb "$store/20261123-codex-openis/grade/packet.jq" \
 38e34cf740a60ccaf0bbb4f2974dc3ea207c7a6dc381479a6f63dfdfc973af24 "$store/20261123-codex-openis/grade/opener-packet.jq" \
 a666da6b9fa1df81efe5035cf24a0756699c8a974d83ae63fad829f739a1b41d "$store/20261123-codex-homeseed/grade/score.jq" > "$stage/inherited.sha256"
sha256sum --quiet --strict -c "$stage/inherited.sha256" "$stage/dispatch-inputs.sha256"
(cd "$prior/writer" && sha256sum --quiet --strict -c CANDIDATE.sha256)
(cd "$prior/grade" && sha256sum --quiet --strict -c FIT.sha256)
(cd "$w" && sha256sum --quiet --strict -c CANDIDATE.sha256 executables.sha256 && (cd source && sha256sum --quiet --strict -c ../changed-source.sha256) && rg 'test result: ok. [1-9][0-9][0-9] passed; 0 failed;' runtime-tests.log && rg '1 rules?, 0 failed' native-space.log)
cursor=crates/uor-r4-discrete/src/persistent_cursor_diagnostic.rs
cmp <(rg -A2 'let retry = match policy' "$prior/writer/source/$cursor") <(rg -A2 'let retry = match policy' "$w/source/$cursor")
for op in role_handoff home_entry fourth_home job_relation assistant_next direct_retry_evidence; do
 file="crates/uor-r4-discrete/src/$op.rs"
 cmp "$prior/writer/source/$file" "$w/source/$file"
done
bash packet-wick.sh "$root" "$stage/input" > "$stage/input.check"
bash calibrate-wick.sh "$root" "$stage/calibration" > "$stage/calibration.check"
sha256sum "$root/capture/SEAL-ROOTS.sha256" "$w/CANDIDATE.sha256" "$pieces" > "$stage/seals.sha256"
cp "$stage/input/packet.json" packet.json
for file in inherited.sha256 dispatch-inputs.sha256 seals.sha256 input.check calibration.check; do cp "$stage/$file" "$file"; done
test ! -e "$root/results"
date -u +%FT%T.%NZ > FIT.utc
sha256sum FIT.utc FIT.md *.sh *.jq packet.json inherited.sha256 dispatch-inputs.sha256 seals.sha256 input.check calibration.check > "$stage/FIT.sha256"
sha256sum --strict --quiet -c "$stage/FIT.sha256"
ln "$stage/FIT.sha256" FIT.sha256
