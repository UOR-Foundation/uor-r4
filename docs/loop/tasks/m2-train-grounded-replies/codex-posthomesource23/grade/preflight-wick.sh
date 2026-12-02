#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?fresh Wick run}")
cd "$root/grade"
test ! -e FIT.sha256
test ! -e "$root/results"
stage=$(mktemp -d "$PWD/preflight.XXXXXX")
store=$(dirname "$root")
prior="$store/20261123-codex-periodretry"
w="$root/writer"
old="$prior/writer/target/release/direct-retry-writer"
new="$w/target/release/direct-retry-writer"
d11="$store/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
blind="$root/capture/blind-writer-input.json"
driver="$root/analysis/dispatch-wick.sh"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
sha256sum "$old" "$new" "$d11" "$blind" "$driver" > "$stage/dispatch-inputs.sha256"
printf '%s  %s\n' \
 e1aabc6318f0e4cca72526dfb69c42336648fc9effb66c555c504c2c9b41946a "$old" \
 033be14607b87c2ff7b1a955232a81971fd7c24b77cdcc6a3562321b272ea0d7 "$new" \
 dc3899ab29c79aa403e6d9096754687d88561ab5a4117ae8db0eea0116dad2d5 "$w/CANDIDATE.sha256" \
 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
 54ad68e9c7b084bed5f7a8888a0d709505d77ad4e7c12abbc9e1dcce4ba3bd5d "$blind" \
 94017473afe98007d6893d4da1d644787efa624e57aeb8675a748a8273d20a23 "$driver" \
 f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02 "$pieces" \
 6dd43a40999976d7eb39cb38f72f4f65161d6baed0bcba4e09a4ad0eb81376c9 "$root/capture/SEAL-ROOTS.sha256" \
 05d023c6a58e716aafef939c955bce430ac28cc13489e52729a6ebaaeef25b16 "$root/capture/original-openers.json" \
 45412b1c70869b8d3b310c51939a63355693105bae30e4ac9be7322ece184b0f "$prior/writer/CANDIDATE.sha256" \
 6facf548b01995445ff73a752c6885fb2cb5b106d1b95181eeafa75548d2071a "$prior/grade/FIT.sha256" \
 4fdeeb6b3acfb670026ef3936345ff40fc26f6d4cc2813873bd11c6a14c79ed0 "$prior/results/raw.sha256" \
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
