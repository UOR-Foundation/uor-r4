#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
prior=$(cd "$here/../../codex-4377/run" && pwd)
out=${1:?fresh staging directory}
bash "$prior/stage.sh" "$out"
patch -s -d "$out" -p0 < "$here/capture.patch"
patch -s -d "$out" -p0 < "$here/grade.patch"
patch -s -d "$out" -p0 < "$here/replay.patch"
cp "$here"/{run-wick.sh,serve-row.sh,features.jq,fit-metrics.jq} "$out/"
chmod 700 "$out"
