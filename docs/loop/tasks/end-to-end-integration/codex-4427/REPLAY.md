# Reproduce the two native checkpoint transcripts

The capture used a native Apple Silicon executable with SHA-256 `b7c0f0274e075f9c40340beba3356039d80b1852cf65b4f80c053d4d9c317136`. A clean reconstruction matched every byte with Rust 1.97.1 (`8bab26f4f`), Cargo 1.97.1, target `aarch64-apple-darwin`. In a checkout of [da3f280667e8738ecc0abfe64614529c683edbb0](https://github.com/UOR-Foundation/uor-r4/commit/da3f280667e8738ecc0abfe64614529c683edbb0), build with:

```sh
cargo build --release --locked --offline -p uor-r4-integer --features chat-client,butterfly-v4-client --bin uor-chat
```

An offline build requires a populated Cargo dependency cache. Set `CHAT` to the resulting release binary. Set `MODEL468` and `MODEL471` to the two recorded s5000 checkpoints, `TOKENIZER` to the 4,096-entry tokenizer, `TRANSCRIPTS` to this unit’s [conversations.jsonl](conversations.jsonl), and `REPLAY_DIR` to a fresh scratch directory. These checkpoint bytes were verified from the Codex S23 input copy of 468 and the frozen Wick file `~/work/claude/c471/run1/kv-ptr-adv.uorbfy04`. The full input pins below identify the exact files. The examples run with Bash or Zsh, jq and shasum. Each invocation cold-starts `uor-chat` in its ordinary mode.

```bash
set -eu
set -o pipefail
: "${CHAT:?}" "${MODEL468:?}" "${MODEL471:?}" "${TOKENIZER:?}" "${TRANSCRIPTS:?}" "${REPLAY_DIR:?}"
mkdir -p "$REPLAY_DIR"
digest() { shasum -a 256 "$1" | cut -d ' ' -f1; }
tokenizer_sha=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
test "$(digest "$TOKENIZER")" = "$tokenizer_sha"
test "$(digest "$TRANSCRIPTS")" = 4273d3cbd5008c7e2dd051c0047bdd3f9076108f340a2af56265f8b8ef9c65b2
for tag in 471 468; do
  model=$MODEL471
  model_sha=e820d9132d7092df24b108cf2aed84dad68b0166302d78c41001fc5b093f101f
  if [ "$tag" = 468 ]; then
    model=$MODEL468
    model_sha=2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d
  fi
  test "$(digest "$model")" = "$model_sha"
  dir="$REPLAY_DIR/$tag"
  mkdir -p "$dir"
  jq -nc --arg ck "$model_sha" --arg tk "$tokenizer_sha" '{schema:"uor-r4.butterfly-v4-chat/1",checkpoint_sha256:$ck,tokenizer_sha256:$tk,dialogue_protocol:2,vocab_size:4096,bos_id:0,eos_id:1}' > "$dir/manifest.json"
  manifest_sha=$(digest "$dir/manifest.json")
  while IFS= read -r row; do
    id=$(jq -r .id <<< "$row")
    jq -c '.messages' <<< "$row" > "$dir/$id.messages.json"
    "$CHAT" --butterfly-v4 "$dir/manifest.json" "$manifest_sha" "$model" "$TOKENIZER" "$dir/$id.messages.json" 48 --trace "$dir/$id.trace.json" > "$dir/$id.reply" 2> "$dir/$id.err"
    field="claude$tag"
    jq -j --arg f "$field" '.[$f].reply' <<< "$row" | cmp -s - "$dir/$id.reply"
    test "$(digest "$dir/$id.reply")" = "$(jq -r --arg f "$field" '.[$f].stdout_sha256' <<< "$row")"
    test "$(digest "$dir/$id.trace.json")" = "$(jq -r --arg f "$field" '.[$f].trace_sha256' <<< "$row")"
    jq -en --argjson r "$row" --arg f "$field" --slurpfile t "$dir/$id.trace.json" '$t[0].prefix == $r.prefix and $t[0].emitted == $r[$f].emitted and $t[0].stop == $r[$f].stop' >/dev/null
    test "$(cat "$dir/$id.err")" = "stop=$(jq -r --arg f "$field" '.[$f].stop' <<< "$row")"
  done < "$TRANSCRIPTS"
  echo "Verified $tag on all fifteen records."
done
```

Each row’s historical c0 trace digest is indexed in the [original receipt](../claude-454/evidence/run2/talk/receipts.sha256). That historical hash authenticates the former client trace used for the input comparison. The independent replay checks the full new native traces, including per-step state digests, against the digest stored for each model and example.
