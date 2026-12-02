#!/usr/bin/env bash
set -euo pipefail
cd "${1:?observer root}"
package=docs/labs/question-causal-state/assistant-next-fallback
test -s fresh/end.utc
test -s historical/end.utc
jq -e --slurpfile native fresh/native.audit.json -f examples.jq fresh/next.audit.json > fresh/examples.json
{
  find fresh historical -type f -print0 | sort -z | xargs -0 sha256sum
  sha256sum first-pass-through-period.tar.gz first-pass-seal.check build.log build-final.log fresh-raw.check fresh-references.check reference-cwd-attempt.check \
    native-observer.patch prepare.jq summary.jq examples.jq run-wick.sh seal-wick.sh \
    source/crates/uor-r4-discrete/src/conjunction.rs \
    "source/$package/"{Cargo.toml,Cargo.lock,main.rs} target/release/assistant-next-fallback
} > seal
sha256sum -c seal
