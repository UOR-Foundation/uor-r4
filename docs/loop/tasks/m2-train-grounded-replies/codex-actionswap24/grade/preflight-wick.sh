#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261123-codex-exhaustretry"
w="$root/writer"
old="$prior/writer/target/release/direct-retry-writer"
new="$w/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
blind="$root/capture/blind-writer-input.json"
driver="$root/analysis/dispatch-wick.sh"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
sha256sum "$old" "$new" "$d11" "$blind" "$driver" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
 2412704856a00634ffd9122bf1dafba3ff1a41ba19a51b562fe9c3d92955e391 "$old" \
 bbced7b1a2532c9cb2876050e80bfe0ce29cb5cfef5eec4e105bd42a7ac8eade "$new" \
 154adf492ea52a87e61e7279d10a516b69daa3c7ccf3eae592aedcb2739f452e "$w/CANDIDATE.sha256" \
 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
 b0120b1ae8e0e4ef1fb22b232a59daab49af0b128e54f7dc2e5e5e05449fbac0 "$blind" \
 2df60edb57a6e8cf64938be6dbe88cae4d325f7fc06dc62ddcd6cc297828844e "$driver" \
 f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
 e6cf1122d98f1fc308d11c3d3208f6908387f5bb04a4ca62c50d1e1262a145bb "$root/capture/SEAL-ROOTS.sha256" \
 af3c2f1e265f57ce03518115e6f6afc8a28791c99ce6b926aa94ba3af5b86ba6 "$root/capture/original-openers.json" \
 031e1322f41465d398d47aa4d0991d58f852149ce44cecabfe8c60f6ee336b56 "$prior/writer/CANDIDATE.sha256" \
 11d58727621a9640362d214a8f75ab795ea76fb1b46a7cbc6e8987c541f2a5eb "$prior/grade/FIT.sha256" \
 bbcca54c728b55ef5b8843f32a4788d583000afe5c3431bed76a712d15abacfb "$prior/results/raw.sha256" \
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
