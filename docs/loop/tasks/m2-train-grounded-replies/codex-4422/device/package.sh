#!/usr/bin/env bash
# Losslessly attach an 8192-byte signed-word table to the frozen geometry.
set -euo pipefail
umask 077
source_dir=$(cd "$(dirname "$0")" && pwd)
source "$source_dir/common.sh"
[[ $# == 4 ]] || { echo 'usage: package.sh RAW_WORDS WORDS_SHA GEOMETRY NEW_ATTACHMENT' >&2; exit 2; }
words=$(realpath "$1")
geometry=$(realpath "$3")
out=$(realpath -m "$4")
geometry_sha=476ce32a3d6bce7fee720402e857c179d64167949da460dc69c322cdf6d1acd7
check_sha "$2" "$words"
check_sha "$geometry_sha" "$geometry"
[[ $(wc -c < "$words") == 8192 && ! -e "$out" ]]
od -An -v --endian=little -t d2 "$words" | awk '{
    for (i=1; i<=NF; ++i) if ($i < -4096 || $i > 4096) {
        print "weight outside the registered signed bound" > "/dev/stderr"
        exit 1
    }
}'
temp=$(mktemp "$(dirname "$out")/.question-span-attachment.XXXXXXXX")
trap 'rm -f "$temp"' EXIT
printf 'UORP4QS1' > "$temp"
printf '%s' "$geometry_sha" | xxd -r -p >> "$temp"
cat "$words" >> "$temp"
body_sha=$(sha "$temp")
printf '%s' "$body_sha" | xxd -r -p >> "$temp"
[[ $(wc -c < "$temp") == 8264 ]]
ln "$temp" "$out"
jq -n --arg words_sha "$2" --arg geometry_sha "$geometry_sha" --arg attachment "$(sha "$out")" '
    {words_sha256:$words_sha,geometry_sha256:$geometry_sha,attachment_sha256:$attachment,bytes:8264}
'
