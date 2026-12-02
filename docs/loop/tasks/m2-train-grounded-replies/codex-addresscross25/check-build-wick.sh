#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?Wick study root}")
cd "$run"
mkdir checks
for mode in stock development; do
    binary="binaries/$mode"
    nm -C "$binary" | awk '/conjunction::ordinary_(job_anchor|release::successor)::/{print}' > "checks/$mode.symbols"
    strings -a "$binary" | awk '
      index($0,"generated_successor_token"){print "generated_successor_token"}
      index($0,"first_job_anchor"){print "first_job_anchor"}
    ' | LC_ALL=C sort -u > "checks/$mode.markers"
    for suite in cli runtime carrier; do
        awk '/^test result: ok\./ {print}' "logs/$mode-$suite.log" > "checks/$mode-$suite.tests"
        test -s "checks/$mode-$suite.tests"
    done
done
test ! -s checks/stock.symbols && test ! -s checks/stock.markers
test -s checks/development.symbols
rg -q 'conjunction::ordinary_job_anchor::' checks/development.symbols
rg -q 'conjunction::ordinary_release::successor::' checks/development.symbols
test "$(wc -l < checks/development.markers)" -eq 2
for flag in --question-reader-job-anchor --question-reader-repeat-next; do
    status=0
    name=${flag#--question-reader-}
    binaries/stock "$flag" native > "checks/$name.out" 2> "checks/$name.err" || status=$?
    printf '%s\n' "$status" > "checks/$name.code"
    test "$status" = 2 && test ! -s "checks/$name.out"
    rg -q 'home-release-dev' "checks/$name.err"
done
(cd checks && sha256sum ./* > checks.sha256)
