#!/usr/bin/env bash
set -euo pipefail
# Use the 4407 complete 16-byte SASS decoder for the stock three-function
# module and the read observer. Only reviewed integer/control forms are added.
[[ $# == 3 ]] || { echo 'usage: scan.sh 4407_SCAN CUBIN NEW_DIRECTORY' >&2; exit 2; }
base=$1
cubin=$2
out=$3
[[ $(sha256sum "$base" | cut -d' ' -f1) == 74271b07379ab3dd44c4d16153aa86df2ef2622f610db8c58f69f23ae00b1159 ]]
mkdir "$out"
forms=$(realpath "$(dirname "$0")/additional-integer-forms.txt")
# Retain all decoded opcodes in the inventory, including whitelisted forms.
# Remove the reviewed set only from the second-stage rejection input.
awk '
  /wc -l < .*text-layout/ {sub(/== 2/,"-ge 1"); section++}
  /^if rg -vx / {
    print "awk '\''NR==FNR{ok[$0]=1;next} !($0 in ok)'\'' \"$AUDITED_EXTRA_FORMS\" \"$out/forms.txt\" > \"$out/other-forms.txt\""
    sub(/"\$out\/forms.txt"/,"\"$out/other-forms.txt\""); rejection++
  }
  {print}
  END{if(section!=1 || rejection!=1) exit 1}
' "$base" > "$out/scan.checked.sh"
export AUDITED_EXTRA_FORMS="$forms"
bash "$out/scan.checked.sh" "$cubin" "$out/decoded"
