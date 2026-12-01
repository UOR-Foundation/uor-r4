#!/usr/bin/env bash
# Reopen the deployed artifact with a rebuilt ordinary client after integration.
set -euo pipefail
umask 077
[[ $# == 6 ]] || { echo 'usage: verify-ordinary.sh UOR-CHAT DEPLOYMENT MANIFEST-SHA EVAL EVAL-MEMBERS-SHA NEW-OUTPUT' >&2; exit 64; }
cli=$(realpath -e "$1")
deployed=$(realpath -e "$2")
manifest=$3
eval_dir=$(realpath -e "$4")
seal=$5
out=$(realpath -m "$6")
[[ -f "$eval_dir/COMPLETE" && "$manifest" =~ ^[a-f0-9]{64}$ && "$seal" =~ ^[a-f0-9]{64}$ ]]
(cd "$eval_dir"
 printf '%s  members.sha256\n' "$seal" | sha256sum --status --strict -c -
 sha256sum --status --strict -c members.sha256)
mkdir "$out"
printf '%s  %s\n' "$manifest" "$deployed/manifest.json" | sha256sum --status --strict -c -
sha256sum "$cli" > "$out/client.sha256"
count=0
for row in "$eval_dir"/score/suffix/[0-9][0-9][0-9][0-9]; do
    name=${row##*/}
    count=$((count+1))
    [[ $(printf '%04d' "$count") == "$name" ]]
    "$cli" --exact-suffix "$deployed" --messages "$row/messages.json" --manifest-sha256 "$manifest" \
        --max-tokens 128 --trace-file "$out/$name.json" > "$out/$name.reply"
    cmp "$out/$name.reply" "$row/response.bytes"
    fields='{prefix_tokens,prefix_sha256,emitted_ids,effective_orders,winner_counts,stop}'
    jq -ceS "$fields" "$row/ordinary.trace.json" > "$out/$name.original"
    jq -ceS "$fields" "$out/$name.json" > "$out/$name.rebuilt"
    cmp "$out/$name.original" "$out/$name.rebuilt"
done
[[ $count == 178 ]]
printf 'verified_ordinary_replies=%d\n' "$count"
