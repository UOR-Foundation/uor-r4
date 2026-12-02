#!/usr/bin/env bash
# Repack only the published measurement, using the archived inputs and the pinned D11 identities.
set -euo pipefail
test "$(hostname -s)" = wick
r=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
archive="$r-archive/payload"
prior=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state-archive/payload
out=$(realpath -m "${1:?new repack directory on Wick ZFS}")
test ! -e "$out"
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
sha() { sha256sum "$1" | cut -d' ' -f1; }
check() { test "$(sha "$1")" = "$2"; }
packer="$archive/build-fixture-v2/target/release/scope-margin-fixture"
config="$archive/fit-config-v1.sha256"
config_hash=00ac7dbe16722b10dbedf029e6c0aee7ae708172f9dcccb6f60273ebe86c99e5
fit_hash=af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934
check "$packer" a43a42b12a26196932a82353fb462e46c50f52e54f2c01b0f990527835df72eb
check "$config" "$config_hash"
check "$archive/train/scope-pairs.bin" 5c839432291d5c23466221d70f0bc758fe05a424f56ff352dfaa4aae88b4f2c2
for attempt in primary repeat; do check "$archive/device-fit-v1/$attempt.words" "$fit_hash"; done
"$packer" pack "$prior/fit-physical-v1/models" "$prior/custody-v1/signed/tokenizer.json" \
    "$prior/custody-v1/teacher.jsonl" "$archive/train" "$archive/device-fit-v1/primary.words" \
    "$archive/device-fit-v1/repeat.words" "$config" "$config_hash" "$out"
check "$out/manifest.jsonl" 72a36cd01b534dba40a1eadcdbe410b5fed24d24d5ff815895041d44082d69de
check "$out/models.sha256" c91b335b056456f0586efc2a6aea8f536985c98bb0f16fe738c89ca44364a2c9
check "$out/PACK.sha256" c72be3b521290d37fb7ace121644f55670bd7b4dfebe757e45c301b2563cf466
(cd "$out" && sha256sum --strict --quiet -c PACK.sha256 && sha256sum --strict --quiet -c models.sha256)
sha256sum "$out/"{manifest.jsonl,models.sha256,PACK.sha256}
