#!/usr/bin/env bash
# Use the pinned qualified ordinary client and capture recipe. Each call creates one sealed result.
set -euo pipefail
test "$#" -eq 5
panel=$(realpath "$1")
cohort=$2
arm=$3
fold=$4
out=$(realpath -m "$5")
test "$(hostname -s)" = wick
runs=/mnt/plexpool/uor-r4-corpus/runs
root="$runs/20261125-codex-joint-paired-margins"
previous="$runs/20261125-codex-window-pair-ending"
frozen="$previous/panel/frozen-v2"
signed="$runs/20261125-codex-instruction-admission-phase-archive/payload"
client="$previous/build/target/release/uor-chat"
codec="$signed/signed/tokenizer.json"
recipe="$frozen/recipe"
case "$out" in "$root"/eval/*) ;; *) exit 2 ;; esac
test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs

case "$cohort" in
    regress) test "$fold" = 8 && test "$panel" = "$frozen" ;;
    held)
        case "$fold" in
            [0-7]) test "$panel" = "$root/panel/dev-v1/fold-$fold" ;;
            8) test "$panel" = "$root/panel/fresh-v1/ordinary" &&
                test -s "$root/eval/fresh-exposure-approved.sha256" &&
                (cd "$root/eval" && sha256sum --strict --quiet -c fresh-exposure-approved.sha256) &&
                (cd "$root/panel/fresh-v1" && sha256sum --strict --quiet -c SHA256SUMS pre-exposure.sha256) ;;
            *) exit 2 ;;
        esac
        ;;
    *) exit 2 ;;
esac
case "$arm" in
    signed) model="$signed/fit/legacy-admit.d11" ;;
    stock) model="$signed/signed/parent.d11" ;;
    historical)
        test "$cohort" = regress
        model="$previous/models-v1/ordered-all.d11"
        expected=$(jq -er '.[]|select(.arm=="ordered-all")|.sha256' "$previous/models-v1/manifest.json")
        printf '%s  %s\n' "$expected" "$model" | sha256sum --strict --quiet -c -
        ;;
    independent|joint)
        model="$root/models-v1/$arm/fold-$fold/ordered-all.d11"
        (cd "$(dirname "$model")" && sha256sum --strict --quiet -c models.sha256)
        ;;
    *) exit 2 ;;
esac
(cd "$signed/signed" && sha256sum --strict --quiet -c SHA256SUMS)
if [[ "$arm" == signed ]]; then
    printf '%s  %s\n' b3c1f532feb39f7eacd6dd34c970ec81a4d5cc86be39e92b30dc6608a42f753b "$model" |
        sha256sum --strict --quiet -c -
fi
(cd "$frozen" && sha256sum --strict --quiet -c freeze.sha256)
(cd "$panel" && sha256sum --strict --quiet -c freeze.sha256)
printf '%s  %s\n' a2ee99a856e727b606e34ac8effa7123668653a4e7c14a454a9ac8fcbc15ea75 "$client" |
    sha256sum --strict --quiet -c -

mkdir "$out"
printf '%s\n' "$arm" "$fold" "$cohort" > "$out/enrollment.txt"
date -u +%FT%T.%NZ > "$out/start.utc"
bash "$recipe/capture-wick.sh" "$panel" "$cohort" "$client" "$model" "$codec" "$out/raw"
bash "$recipe/grade-wick.sh" "$panel" "$cohort" "$out/raw" "$out/grade"
date -u +%FT%T.%NZ > "$out/complete.utc"
sha256sum "$0" "$recipe/grade-wick.sh" "$recipe/grade.jq" "$recipe/raw.jq" \
    "$panel/$cohort/reference.json" "$panel/freeze.sha256" "$out/raw/raw.sha256" "$out/grade/grade.sha256" \
    > "$out/readback.sha256"
