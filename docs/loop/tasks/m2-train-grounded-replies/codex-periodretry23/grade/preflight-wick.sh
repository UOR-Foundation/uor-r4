#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261123-codex-openerspan"
w="$root/writer"
old="$prior/writer/target/release/direct-retry-writer"
new="$w/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
blind="$root/capture/blind-writer-input.json"
driver="$root/analysis/dispatch-wick.sh"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
sha256sum "$old" "$new" "$d11" "$blind" "$driver" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
 41592f359969cc1189f137caa34ec928a84eabe8243f58deff488225f3d77ae1 "$old" \
 e1aabc6318f0e4cca72526dfb69c42336648fc9effb66c555c504c2c9b41946a "$new" \
 45412b1c70869b8d3b310c51939a63355693105bae30e4ac9be7322ece184b0f "$w/CANDIDATE.sha256" \
 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
 cc20cda9e22a0a501d0a43fa274fa39ebf78b2952b65a5a71e319f89e6ec0eb5 "$blind" \
 297f23a9add7950e9645a1037569e2986e47bc66ccccb2630f793b9c529d0cf7 "$driver" \
 f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
 701dcb9016335be92f8623e6b3f2672a9146e3da693990477ab17b28a1247ddf "$root/capture/SEAL-ROOTS.sha256" \
 464d64b2521b6ab533829de9875a42a18ed0bb1dfb36ec413db3a0514ac2105a "$root/capture/original-openers.json" \
 e16664104a5031acf93ab9089cc34ed4c9579349eecb9fccce0cc412558e7959 "$prior/writer/CANDIDATE.sha256" \
 308c03f57cb0d89cfb4c8504791221d6b9ed457e140c044c68a367a84e3bb705 "$prior/grade/FIT.sha256" \
 4b8370a3f120bdd55f7f91b4b0ade163471e695727cb627370d7af386a647d04 "$prior/results/raw.sha256" \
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
