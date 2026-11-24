#!/usr/bin/env bash
set -euo pipefail
umask 077
r=$(realpath "${1:?run root}")
primary=${2:?detached primary statement FIT digest}
f="$r/verification/sensitivity"
previous="$r/verification/statement"
q="$r/statement/sensitivity"
test -f "$f/FIT.md" && test ! -e "$f/FIT.sha256" && test ! -e "$f/pins.sha256"
(cd "$previous" && echo "$primary  FIT.sha256" | sha256sum --strict --quiet -c -)
sha256sum --strict --quiet -c "$previous"/{FIT,pins}.sha256
(cd "$q" && sha256sum --strict --quiet -c SENSITIVITY.sha256)
cmp "$q/support.json" "$r/statement/support.json"
for check in "$q"/*.check; do jq -e '.==true' "$check" >/dev/null; done
test "$(realpath "$q/bin/native-statement-reader")" = "$q/bin/native-statement-reader"
sha256sum "$previous"/{FIT,pins}.sha256 "$f/FIT.md" \
    "$r/analysis/sensitivity-wick.sh" "$r/capture/independent/fit-sensitivity-seal.sh" \
    "$q"/{reader.rs,support.json,Cargo.toml,Cargo.lock,SENSITIVITY.sha256,SENSITIVITY.utc,bin/native-statement-reader} \
    "$r/statement"/{sensitivity.patch,sensitivity-wick.sh} "$q"/*.check > "$f/pins.sha256"
cat "$previous/pins.sha256" >> "$f/pins.sha256"
sha256sum --strict --quiet -c "$f/pins.sha256"
date -u +%FT%T.%NZ > "$f/FIT.utc"
sha256sum "$f"/{FIT.md,FIT.utc,pins.sha256} > "$f/FIT.sha256"
sha256sum --strict --quiet -c "$f/FIT.sha256"
sha256sum "$f/FIT.sha256"
