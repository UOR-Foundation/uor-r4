#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261123-codex-openis"
w="$root/writer"
old="$prior/writer/target/release/direct-retry-writer"
new="$w/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
blind="$root/capture/blind-writer-input.json"
driver="$root/analysis/dispatch-wick.sh"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
sha256sum "$old" "$new" "$d11" "$blind" "$driver" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
 e2a8a8bb867da1b6ff87f3250b4188141a74a8408093d1d425bee86e06eb9d3f "$old" \
 da6b97541b6c14edc0f49e420e4552bd1b77e198bd3b2f2ddf8644d273a8a727 "$new" \
 6a7fd9e8dc99878335fc88cfefce1ff5edef9e86a9a576aeca3ec32a61ab61a3 "$w/CANDIDATE.sha256" \
 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
 f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
 6168a1f04d82db68eb41e67991594085a2e08ec03d51df22de88abc91c74dcd2 "$prior/writer/CANDIDATE.sha256" \
 9afec5fb237b8b81b4578dfa2530a93eaa08b534c2dae3ecba4040525865ec81 "$prior/grade/FIT.sha256" \
 271d38544c6d38deaff53d1ffff8eb5496c70fdaf36ac9eb29a1b6ea7d841139 "$prior/results/raw.sha256" \
 e05996810b4e40f6f6df59284af2899293fe579b1c8c33995aba233cbe0b4cbb "$prior/grade/packet.jq" \
 38e34cf740a60ccaf0bbb4f2974dc3ea207c7a6dc381479a6f63dfdfc973af24 "$prior/grade/opener-packet.jq" \
 a666da6b9fa1df81efe5035cf24a0756699c8a974d83ae63fad829f739a1b41d "$store/20261123-codex-homeseed/grade/score.jq" \
 bd9783c705eb0066ee8d0775910a980d9a41ae4cbe1b62ce5a55a7a63faa25da "$blind" \
 1d0402c946bcf854e97f786e86954562f46a0f66c3b75533fac8a0a3039d7557 "$root/capture/original-openers.json" \
 5e7279bbff98236ae41071f0f53ea5bc138d3e5b4f47fcdf0cc21631c1185e32 "$driver" > "$stage/inherited.sha256"
sha256sum --quiet --strict -c "$stage/inherited.sha256" "$stage/dispatch-inputs.sha256"
(cd "$prior/writer" && sha256sum --quiet --strict -c CANDIDATE.sha256)
(cd "$prior/grade" && sha256sum --quiet --strict -c FIT.sha256)
(cd "$w" && sha256sum --quiet --strict -c CANDIDATE.sha256 executables.sha256 && (cd source && sha256sum --quiet --strict -c ../changed-source.sha256) && rg 'test result: ok. [1-9][0-9][0-9] passed; 0 failed;' runtime-tests.log && rg '1 rules?, 0 failed' native-space.log)
cursor=crates/uor-r4-discrete/src/persistent_cursor_diagnostic.rs
cmp <(rg -A5 'let retry = match policy' "$prior/writer/source/$cursor") <(rg -A5 'let retry = match policy' "$w/source/$cursor")
for op in role_handoff home_entry fourth_home job_relation; do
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
