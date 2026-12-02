# Claude-468 published development reproduction

Sources on Wick are `work/claude/c468/run1/kv-ptr-adv.uorbfy04` and `work/claude/c461/panel/{inputs,labels}.json`. Only the original public development panel was scored. The SHA-256s for the model, tokenizer, panel files and two original 468 worktree executables are in the [reproduction receipt](evidence/468-ordinary-control.json). The output contains exact replies, stops and elapsed times. From the Foundation checkout, recover the archived reply sequence as follows.

```sh
set -eu
repo=$(pwd)
inputs="$repo/local/codex/ncq-s23-inputs"
base="$repo/.worktrees/claude-468-wording-balance/local"
ck="$inputs/claude468-s5000.uorbfy04"
tk=/Users/casey.allard/uor-r4-ncq-inputs/tokenizer.json
out=$(mktemp -d "$inputs/reproduction-copy.XXXXXX")
"$base/kit-target/release/butterfly-v4" fresh256-replay --unit claude-468 --ckpt "$ck" --inputs "$inputs/reproduction/inputs.json" --labels "$inputs/reproduction/labels.json" --tokenizer "$tk" --out "$out/replay.json" --conv-dir "$out/conv"
UOR_462_CHAT="$base/target/release/uor-chat" UOR_462_TOKENIZER="$tk" /bin/bash docs/loop/tasks/end-to-end-integration/claude-466/gate0f/fresh-client.sh "$ck" "$out/conv" "$out/client"
jq -c '[.[]|[.k,.reply,.stop]]' "$out/client/replies.json" > "$out/client-sequence.json"
jq -c '[.arms.active.replies[]|[.k,.reply,.stop]]' "$out/replay.json" > "$out/replay-sequence.json"
cmp "$out/client-sequence.json" "$out/replay-sequence.json"
cmp "$out/client-sequence.json" docs/loop/tasks/end-to-end-integration/claude-468/evidence/m1-laptop/kv-ptr-adv-fresh-client-replies.json
```
