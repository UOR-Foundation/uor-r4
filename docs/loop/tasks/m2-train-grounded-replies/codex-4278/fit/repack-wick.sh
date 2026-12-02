#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

if [[ $# != 9 ]]; then
    echo "usage: bash repack-wick.sh TOOL MATCHED_BASES CODEC TEACHER TRAIN_STAGE FIT_ROOT FIT_CONFIG FROZEN_PACK OUTPUT" >&2
    exit 64
fi
test "$(hostname -s)" = wick
recipe=$(dirname -- "$(realpath -- "${BASH_SOURCE[0]}")")
bases=$(realpath -e -- "$2")
parent=$(realpath -e -- "$(dirname -- "$9")")
output="$parent/$(basename -- "$9")"
if [[ -e "$output" || -L "$output" ]]; then
    echo "repack output already exists: $output" >&2
    exit 1
fi
work=$(mktemp -d -- "$parent/.bound-instruction-repack.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT

# Work from checked private copies so the packer reads the verified bytes.
checked_copy() {
    local expected=$1 source=$2 destination=$3 actual
    cp -- "$source" "$work/$destination"
    actual=$(sha256sum < "$work/$destination")
    if [[ ${actual%% *} != "$expected" ]]; then
        echo "frozen digest mismatch for $destination: $source" >&2
        return 1
    fi
}

checked_copy 535ae7ac7875baa3544dfc2829a54d9f84d4902c5227a88d1fbb9f87b3740154 "$1" bound-instruction-fit
checked_copy a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$3" tokenizer.json
checked_copy 92d9fda9fed2c4ffefd707b84afa471c13426f96f42ae46a6b42fcfa7f46525d "$4" teacher.jsonl
checked_copy 564f1632010a1b5354f9883437629334d5c151f08349d69e57832ab7c0278013 "$5/observations.bin" observations.bin
checked_copy 764187ecac19a8c4a8961d24554e80b3ae31edb035cdf2871e3d9ddcfd70b9cf "$5/origins.jsonl" origins.jsonl
checked_copy db7881e246e08ab6dec95754d46ec35bb6362164f0e1d923e21f47b7f588b97f "$5/annotations.jsonl" annotations.jsonl
checked_copy 824b00c22eb11d0e948cba10d94ebc6611d5a159086fd9477e34463b95e0b2e3 "$5/stage.json" stage.json
fit_words=af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934
checked_copy "$fit_words" "$6/primary.words" primary.words
checked_copy "$fit_words" "$6/repeat.words" repeat.words
checked_copy 5c407264f3c85600b0cd3d2686125004b19f4b981a85e0c21dd5952b08a5c9af "$7" fit-config-final.sha256
checked_copy ea2a5bef2f9837749290cd1633327219b8fdd54e5e4509e29f685dac2b0cf5a9 "$8" PACK.sha256
checked_copy 6d524590e401fa34c7952cdbcf29874c04126de4fd69037a75f7afa2f75667df \
    "$recipe/measured/models.jsonl" frozen-models.jsonl

# Use the measured identity of each base, independent of the supplied base tree.
jq -r '"\(.matched_base_sha256)  fold-\(.fold)/ordered-all.d11"' \
    "$work/frozen-models.jsonl" > "$work/bases.sha256"
(cd "$bases" && sha256sum --strict --quiet -c "$work/bases.sha256")

"$work/bound-instruction-fit" pack "$bases" "$work/tokenizer.json" "$work/teacher.jsonl" \
    "$work/observations.bin" "$work/primary.words" "$work/fit-config-final.sha256" "$work/models"
(
    cd "$work/models"
    sha256sum -- fold-{0..8}/ordered-all.d11 > models.sha256
    sha256sum --strict --quiet -c "$work/PACK.sha256"
    cp -- "$work/PACK.sha256" .
)

# Publish the entire checked tree in one rename and refuse concurrent output.
mv -T --no-clobber -- "$work/models" "$output"
if [[ -e "$work/models" ]]; then
    echo "repack output already exists: $output" >&2
    exit 1
fi
printf 'Verified 9 D11s, 9 readers and both frozen manifests in %s\n' "$output"
