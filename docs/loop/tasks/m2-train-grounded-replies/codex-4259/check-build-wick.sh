#!/usr/bin/env bash
set -euo pipefail
root=$(realpath "${1:?Wick build root}")
cd "$root"
mkdir checks
for mode in stock development; do
    bin="binaries/$mode"
    strings -a "$bin" | awk '
        index($0,"repeat_value_entry"){print "repeat_value_entry"}
        index($0,"third_release_action"){print "third_release_action"}
    ' | LC_ALL=C sort -u > "checks/$mode.markers"
    nm -C "$bin" | awk '/conjunction::ordinary_release::(successor|repeated|repeat_value|third_|repeat_tail)/{print}' \
        > "checks/$mode.symbols"
    for suite in cli runtime carrier; do
        rg '^test result: ok\.' "logs/$mode-$suite.log" > "checks/$mode-$suite.tests"
    done
done
test ! -s checks/stock.markers && test ! -s checks/stock.symbols
test "$(wc -l < checks/development.markers)" -eq 2
test -s checks/development.symbols
for flag in --question-reader-repeat-value --question-reader-third-release; do
    name=${flag#--question-reader-}
    code=0
    binaries/stock "$flag" native > "checks/$name.out" 2> "checks/$name.err" || code=$?
    printf '%s\n' "$code" > "checks/$name.code"
    test "$code" = 2 && test ! -s "checks/$name.out"
    rg -q 'home-release-dev' "checks/$name.err"
done
(cd checks && sha256sum ./* > checks.sha256)
