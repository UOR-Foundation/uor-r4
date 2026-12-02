#!/usr/bin/env bash
set -euo pipefail
umask 077
cd "$(dirname "$0")"

test ! -e primary-addresses.jsonl
test ! -e PRIMARY-ADDRESSES.sha256
sha256sum -c CAPTURE.sha256 REFERENCES.sha256 > primary-addresses-input.check
jq -c '
  .[] | .id as $id |
  (if .placement == "early" then .clauses[0] else .clauses[1] end) |
  .spans.clause.token_range |
  {id:$id,start:.[0],end:(.[1]-1)}
' conditions.json > primary-addresses.jsonl
jq -se 'length == 688 and ([.[].id] | unique | length) == 688 and
  all(.[]; .start < .end)' primary-addresses.jsonl > primary-addresses.check
sha256sum CAPTURE.sha256 conditions.json derive-addresses.sh primary-addresses.jsonl \
  primary-addresses-input.check primary-addresses.check > PRIMARY-ADDRESSES.sha256
sha256sum -c PRIMARY-ADDRESSES.sha256
