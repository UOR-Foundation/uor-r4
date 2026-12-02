#!/usr/bin/env bash
# Check blind physical matching against the previous independent packet and malformed tapes.
set -euo pipefail
umask 077
capture=$(realpath "${1:?supply the new capture recipe directory}")
old=$(realpath "${2:?supply the sealed predecessor capture}")
out=$(realpath -m "${3:?supply a fresh output directory}")
mkdir "$out"
cd "$out"
(cd "$old" && sha256sum --quiet --strict -c INPUT.sha256 REFERENCES.sha256 token-pieces.sha256)
pieces=$(cut -c67- "$old/token-pieces.sha256")
project() {
    jq -ce -f "$capture/witness-prompts.jq" --slurpfile pieces "$pieces" --arg mode "$1" "$2"
}
for mode in current opposite; do
    project "$mode" "$old/blind-writer-input.json" > "$mode.json"
done
jq -ne --slurpfile c current.json --slurpfile o opposite.json --slurpfile m "$old/counterpart-map.json" \
    --slurpfile p "$old/blind-writer-input.json" '
    ($p[0].rows|INDEX(.id)) as $b | ($m[0]|INDEX(.id)) as $m | ($o[0].rows|INDEX(.id)) as $o |
    ($c[0].rows|length)==128 and ($o|length)==128 and all($c[0].rows[];.id as $id|
      .prompt==$b[$id].prompt and $o[$id].prompt==$b[$m[$id].counterpart_id].prompt and .prompt!=$o[$id].prompt)' > witness-calibration.check
jq '.rows[0].prompt=.rows[1].prompt' "$old/blind-writer-input.json" > duplicate.json
jq '.rows[0].prompt[-1]=1' "$old/blind-writer-input.json" > broken-frame.json
for fixture in duplicate broken-frame; do
    if project opposite "$fixture.json" > /dev/null 2> "$fixture.stderr"; then
        echo "accepted malformed $fixture" >&2
        exit 1
    fi
    echo "$fixture rejected" >> witness-calibration.check
done
sha256sum "$capture/witness-prompts.jq" "$old/INPUT.sha256" "$old/REFERENCES.sha256" \
    current.json opposite.json duplicate.json broken-frame.json witness-calibration.check > calibration.sha256
