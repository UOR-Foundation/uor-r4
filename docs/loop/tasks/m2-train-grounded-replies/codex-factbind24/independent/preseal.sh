#!/usr/bin/env bash
# The independent reviewer runs this after the detached capture, calibrations and author manifests are final.
set -euo pipefail
umask 077
r=$(realpath "${1:?run root}"); cd "$r"
test ! -e results && test ! -e grade/FIT.sha256 && test -s grade/FIT.md
test -s reader/READER.sha256 && test -s writer/CANDIDATE.sha256
test "$(sha256sum reader/READER.sha256|cut -d' ' -f1)" = 02c6bd9e6f089bcac44fe72a386667142a5dffe7b89bc2b26e67cf5a239eaa38
test "$(sha256sum writer/CANDIDATE.sha256|cut -d' ' -f1)" = 8f1fdf645af9761a3121ddd24a2e6db611d31413dbd2ab20a8a11892b7bac3ac
test "$(sha256sum capture/DESIGN.sha256|cut -d' ' -f1)" = da93c339a6f06ee14cafd467313529969223ded5d681f03750a74989bbf4c7ca
test "$(sha256sum capture/CAPTURE.sha256|cut -d' ' -f1)" = a4220a79ddd756ab686305eeefdd3e3ee261bbbc14c7eb8ca58a803e05d92af6
test "$(sha256sum capture/bridge/CAPTURE.sha256|cut -d' ' -f1)" = 80990667d502a28f49ac3964b19e1ac141f5c89d5a15815dbf80e779c52ab2c5
# Every leaf in these manifests is checked against the preexisting author digest.
(cd writer && sha256sum --quiet --strict -c CANDIDATE.sha256 source-tree.sha256 predecessor.sha256 stock-inputs.sha256 executables.sha256)
(cd writer/source && sha256sum --quiet --strict -c ../changed-source.sha256)
(cd writer/finite && sha256sum --quiet --strict -c finite.sha256)
(cd reader && sha256sum --quiet --strict -c BINDING.sha256 READER.sha256)
(cd reader/recipe && sha256sum --quiet --strict -c provenance.sha256)
(cd capture && sha256sum --quiet --strict -c DESIGN.sha256 script-files.sha256 frozen-inputs.sha256)
for c in capture capture/bridge; do
    (cd "$c" && sha256sum --quiet --strict -c CAPTURE.sha256 packets.sha256 raw.sha256)
    test "$(find "$c/scripts" -maxdepth 1 -name '*.json'|wc -l)" = 128
done
for d in grade-calibration-v2 ordinary-calibration-v1; do
    (cd "independent/$d" && sha256sum --quiet --strict -c calibration.sha256)
done
test "$(jq '.total.reached' capture/census.json)" = 88
test "$(jq '.total.reached' capture/bridge/census.json)" = 128
test -s stock-replay/stock-replay.check && test -s bridge-replay/stock-replay.check
for f in grade/{grade,ordinary,summarize}.jq grade/grade-wick.sh analysis/{dispatch,replay}-wick.sh grade/registration.md; do test -s "$f"; done
# Transform already verified leaf checksums to absolute paths for the dispatcher's flat checksum readback.
expand() {
    local dir=$1 manifest=$2
    awk -v dir="$dir/" 'length($1)!=64 || substr($0,65,2)!="  " {exit 2}
      {p=substr($0,67);print $1 "  " (substr(p,1,1)=="/"?p:dir p)}' "$manifest"
}
{
    sha256sum "$r"/grade/{registration.md,grade.jq,ordinary.jq,summarize.jq,grade-wick.sh} "$r"/analysis/{dispatch,replay}-wick.sh
    sha256sum "$r"/independent/{calibration-fixtures.jq,probe-grade.sh,probe-ordinary.sh,preseal.sh} \
        "$r"/independent/{grade-calibration-v2,ordinary-calibration-v1}/calibration.sha256 "$r"/{stock-replay,bridge-replay}/stock-replay.check
    for f in DESIGN.sha256 script-files.sha256 frozen-inputs.sha256;do
        sha256sum "$r/capture/$f"; expand "$r/capture" "$r/capture/$f"
    done
    sha256sum "$r/capture/replay.sh"
    for c in "$r/capture" "$r/capture/bridge";do
        for f in CAPTURE.sha256 raw.sha256 packets.sha256;do sha256sum "$c/$f";expand "$c" "$c/$f";done
    done
    for f in CANDIDATE.sha256 source-tree.sha256 stock-inputs.sha256 predecessor.sha256 executables.sha256;do
        sha256sum "$r/writer/$f";expand "$r/writer" "$r/writer/$f"
    done
    expand "$r/writer/source" "$r/writer/changed-source.sha256"
    expand "$r/writer/finite" "$r/writer/finite/finite.sha256"
    for f in BINDING.sha256 READER.sha256;do sha256sum "$r/reader/$f";expand "$r/reader" "$r/reader/$f";done
    expand "$r/reader/recipe" "$r/reader/recipe/provenance.sha256"
    sha256sum "$r/reader/recipe/d4430f760-source.tar"
    for d in grade-calibration-v2 ordinary-calibration-v1;do expand "$r/independent/$d" "$r/independent/$d/calibration.sha256";done
} | LC_ALL=C sort -u > grade/preflight-pins.sha256
sha256sum --strict --quiet -c grade/preflight-pins.sha256
test ! -e results
date -u +%FT%T.%NZ > grade/FIT.utc
(cd grade && sha256sum FIT.md FIT.utc preflight-pins.sha256 > FIT.sha256 && sha256sum --strict --quiet -c FIT.sha256)
sha256sum grade/FIT.sha256
