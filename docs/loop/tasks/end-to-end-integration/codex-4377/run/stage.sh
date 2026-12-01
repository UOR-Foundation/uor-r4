#!/usr/bin/env bash
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
prior=$(cd "$here/../../codex-4376" && pwd)
out=${1:?fresh staging directory}
mkdir "$out"
(
    cd "$prior"
    sha256sum --strict -c - <<'PINS'
c03a8abd3818b2038d214e10610446076bd0ecd98f400a286c69ebcf69610353  run/grade.rs
506783c4efc845c86f352730c38d0075417033c2897235bdef0162c6e25d67b7  run/capture.sh
18a48060277fad647c966639980bc0d9a951f954ace663c581fc33c706c8e207  run/features.sh
1d5900fbe939807c682a24ac2277d87af27b4062a89e8564f8267eef383fba20  run/features.jq
f07cf159fd0bdcea78ec87402618cad271ee5093167a5ccc08ebbeb99db9f720  run/serve.sh
467c7df1f2e41ffded7efe676ae3f4bcfd119f2441dac4dd30a7b44aab95acd7  run/build-grader.sh
99516271b30cb5988c169c18a8f1f6697b71059b5f51eaef7e0895b1844c8630  tail/replay.rs
1748e0d6bfb48964ff1d62a437ec18013ae54b9297110ecc872518a6e4a3aa9d  tail/build-wick.sh
PINS
)
cp "$prior"/run/{features.sh,features.jq,serve.sh,build-grader.sh} "$prior"/tail/build-wick.sh "$out/"
cp "$here"/{run-wick.sh,metrics.jq,require-idle.sh,test-idle.sh} "$out/"
patch -s -o "$out/grade.rs" "$prior/run/grade.rs" < "$here/grade.patch"
patch -s -o "$out/replay.rs" "$prior/tail/replay.rs" < "$here/replay.patch"
patch -s -o "$out/capture.sh" "$prior/run/capture.sh" < "$here/capture.patch"
