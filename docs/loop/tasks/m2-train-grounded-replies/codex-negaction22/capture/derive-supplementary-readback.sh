#!/usr/bin/env bash
set -euo pipefail
cd "${1:?Wick capture directory}"
# Reconstruct the legacy split receipt from the already-recorded predispatch
# output. Match each manifest entry exactly and preserve manifest order.
awk 'NR==FNR {sub(/^[[:xdigit:]]+  /, ""); wanted[++count]=$0 ": OK"; next}
  {seen[$0]++}
  END {
    for (i=1; i<=count; ++i) {
      if (seen[wanted[i]]<1) exit 1
      print wanted[i]
    }
  }' SUPPLEMENTARY.sha256 predispatch-check.txt > supplementary-predispatch-check.txt
test "$(wc -l < supplementary-predispatch-check.txt)" = "$(wc -l < SUPPLEMENTARY.sha256)"
