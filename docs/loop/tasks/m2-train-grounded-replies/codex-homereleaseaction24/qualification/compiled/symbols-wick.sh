#!/usr/bin/env bash
set -euo pipefail
q=$(realpath "${1:?final compile-out verification}")
prior=$(realpath "${2:?preliminary stock binary}")
out="$q/logs/symbol-audit"
mkdir "$out"
cd "$out"
for mode in preliminary-stock stock development; do
    if [[ "$mode" == preliminary-stock ]]; then binary="$prior"; else binary="$q/binaries/$mode"; fi
    nm -C "$binary" | awk '/conjunction::ordinary_release::(Attempt>::(select|witness)|Decision>::observe|Tag>::of|HomeWords>::from_tokens)/{print}' > "$mode.symbols"
    strings -a "$binary" | awk 'index($0,"current_user_wording"){print "current_user_wording"}index($0,"current_attempt_generated_job_opening"){print "current_attempt_generated_job_opening"}' | LC_ALL=C sort -u > "$mode.markers"
    stat -c %s "$binary" > "$mode.bytes"
done
test ! -s stock.symbols && test ! -s stock.markers
for mode in preliminary-stock development; do
    for method in 'Attempt>::select' 'Attempt>::witness' 'Decision>::observe' 'Tag>::of' 'HomeWords>::from_tokens'; do rg -Fq "$method" "$mode.symbols"; done
    test "$(wc -l < "$mode.markers")" = 2
done
sha256sum *.symbols *.markers *.bytes > symbols.sha256
