#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261123-codex-homenext"
w="$root/writer"
old="$prior/writer/target/release/direct-retry-writer"
new="$w/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
blind="$root/capture/blind-writer-input.json"
driver="$root/analysis/dispatch-wick.sh"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
sha256sum "$old" "$new" "$d11" "$blind" "$driver" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
 da6b97541b6c14edc0f49e420e4552bd1b77e198bd3b2f2ddf8644d273a8a727 "$old" \
 41592f359969cc1189f137caa34ec928a84eabe8243f58deff488225f3d77ae1 "$new" \
 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
 4855eefd57cf003aa5b9edf0d44d8c64d3c9f2f5ae8ae4c2ebb1a102e56ad691 "$blind" \
 2b5a5850202c630450c4d7b4972f84f079f4553cb0aef7389b483c78f997d0d3 "$driver" \
 f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
 3a75d656eee5016cdef9bf99065eecb9d449a8a4ce466376ff83ae4b5de90413 "$root/capture/SEAL-ROOTS.sha256" \
 8b80c1eca55f2687577cbf9cb296d02fdcf0de241dc465847ad7770dcc9333c6 "$root/capture/original-openers.json" \
 6a7fd9e8dc99878335fc88cfefce1ff5edef9e86a9a576aeca3ec32a61ab61a3 "$prior/writer/CANDIDATE.sha256" \
 c637520a6f3958c5f680e3d110d9b13ac1aa888ac52fbd04261d152d7aa676d2 "$prior/grade/FIT.sha256" \
 64655d50c944652f6420e905422e2a1094822977fac9798745a4b5bcdcc04d7e "$prior/results/raw.sha256" \
 e05996810b4e40f6f6df59284af2899293fe579b1c8c33995aba233cbe0b4cbb "$store/20261123-codex-openis/grade/packet.jq" \
 38e34cf740a60ccaf0bbb4f2974dc3ea207c7a6dc381479a6f63dfdfc973af24 "$store/20261123-codex-openis/grade/opener-packet.jq" \
 a666da6b9fa1df81efe5035cf24a0756699c8a974d83ae63fad829f739a1b41d "$store/20261123-codex-homeseed/grade/score.jq" > "$stage/inherited.sha256"
sha256sum --quiet --strict -c "$stage/inherited.sha256" "$stage/dispatch-inputs.sha256"
(cd "$prior/writer" && sha256sum --quiet --strict -c CANDIDATE.sha256)
(cd "$prior/grade" && sha256sum --quiet --strict -c FIT.sha256)
(cd "$w" && sha256sum --quiet --strict -c CANDIDATE.sha256 executables.sha256 && (cd source && sha256sum --quiet --strict -c ../changed-source.sha256) && rg 'test result: ok. [1-9][0-9][0-9] passed; 0 failed;' runtime-tests.log && rg '1 rules?, 0 failed' native-space.log)
cursor=crates/uor-r4-discrete/src/persistent_cursor_diagnostic.rs
cmp <(rg -A5 'let retry = match policy' "$prior/writer/source/$cursor") <(rg -A5 'let retry = match policy' "$w/source/$cursor")
for op in role_handoff home_entry fourth_home job_relation assistant_next; do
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
