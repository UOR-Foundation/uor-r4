#!/usr/bin/env bash
set -euo pipefail
umask 077
r=$(realpath "${1:?run root}")
lane=${2:?statement or release}
extra_seal=${3:?candidate seal path}
p="$(dirname "$r")/20261124-codex-factbind"
c="$r/capture/$lane"
f="$r/verification/$lane"
g="$r/grade"
test -f "$f/FIT.md" && test ! -e "$f/FIT.sha256" && test ! -e "$f/pins.sha256"
extra_seal=$(realpath "$extra_seal")
(cd "$r/capture" && sha256sum --strict --quiet -c DESIGN.sha256 script-files.sha256 frozen-inputs.sha256)
(cd "$c" && sha256sum --strict --quiet -c CAPTURE.sha256 packets.sha256 raw.sha256)
(cd "$p/writer" && sha256sum --strict --quiet -c CANDIDATE.sha256 executables.sha256)
(cd "$p/reader" && sha256sum --strict --quiet -c BINDING.sha256)
(cd "$(dirname "$extra_seal")" && sha256sum --strict --quiet -c "$extra_seal")
case "$lane" in
  statement)
    extra=("$r/statement"/{Cargo.toml,Cargo.lock,reader.rs,support.json,finite-wick.sh,bin/native-statement-reader})
    (cd "$r/capture/independent/ordinary-old-bridge" && sha256sum --strict --quiet -c probe-ordinary.sha256)
    (cd "$r/capture/independent" && sha256sum --strict --quiet -c witness-overlap.sha256)
    controls=("$r/capture/independent/ordinary-old-bridge/probe-ordinary.sha256"
        "$r/capture/independent"/witness-overlap.{json,jq,sha256} "$g"/statement-check.jq)
    ;;
  release)
    extra=("$r/release/target/release/statement-release")
    if [[ -s "$r/release/donors.json" ]]; then extra+=("$r/release/donors.json"); fi
    controls=("$g/release-check.jq")
    ;;
  *) exit 2;;
esac
{
    printf '%s\0' "$r/capture"/{DESIGN.sha256,design-seal.utc,script-files.sha256,frozen-inputs.sha256,collect.sh,verify-pairs.jq}
    printf '%s\0' "$p/writer"/{CANDIDATE.sha256,executables.sha256,target/release/factbind-batch,target/release/uor-chat}
    printf '%s\0' "$p/reader"/{READER.sha256,BINDING.sha256,bin/native-fact-reader}
    printf '%s\0' "$r/analysis/dispatch-wick.sh" "$g"/{grade.jq,summary.jq,ordinary.jq,grade-wick.sh,registration.md}
    printf '%s\0' "$r/capture/independent"/{recount.jq,fixture.jq,common-fixture.jq,probe-common.sh,fit-seal.sh}
    printf '%s\0' "$r/capture/independent/common-final/probe.sha256" "$r/capture/independent/calibration/calibration.sha256"
    printf '%s\0' "${extra[@]}" "${controls[@]}" "$extra_seal"
    awk '{printf "%s%c",$2,0}' "$r/capture/frozen-inputs.sha256"
    find "$c" "$p/reader/state" -type f -print0
} | sort -zu | xargs -0 sha256sum > "$f/pins.sha256"
sha256sum --strict --quiet -c "$f/pins.sha256"
date -u +%FT%T.%NZ > "$f/FIT.utc"
sha256sum "$f"/{FIT.md,FIT.utc,pins.sha256} > "$f/FIT.sha256"
sha256sum --strict --quiet -c "$f/FIT.sha256"
sha256sum "$f/FIT.sha256"
