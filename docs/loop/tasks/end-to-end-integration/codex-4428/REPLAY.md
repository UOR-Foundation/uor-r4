# Reproduce the ordinary-client captures

Use Bash with jq and shasum. Start from a UOR-Foundation/uor-r4 checkout containing the public source commits in [Claude-474](https://github.com/UOR-Foundation/uor-r4/pull/4407). The four-head client used that trial’s native-vector code plus the earlier compatible integer client crate. A [second build](client-build.json) produced the same executable bytes on Apple Silicon. Set `BUILD` to a new scratch path before building. An offline build requires cached locked dependencies.

```bash
set -eu
set -o pipefail
: "${BUILD:?Set BUILD to a new scratch directory}"
test ! -e "$BUILD"
mkdir -p "$BUILD/src"
git archive db7a7ed0577db6ea13c0e3d3de358cf72941de02 -- Cargo.toml Cargo.lock rust-toolchain.toml .cargo crates conformance third_party tools xtask docs/labs/m1-d11-artifact-scorer/instrument ':(exclude)crates/uor-r4-integer' | tar -x -C "$BUILD/src"
test ! -e "$BUILD/src/crates/uor-r4-integer"
git archive 6f670c82f3895696c64df5c715041c53c322d83d crates/uor-r4-integer | tar -x -C "$BUILD/src"
export CARGO_TARGET_DIR="$BUILD/target"
(cd "$BUILD/src" && cargo build --release --locked --offline -p uor-r4-integer --features chat-client,butterfly-v4-client --bin uor-chat)
echo "560d14536b7b5985bbe59275bd9b77831a30623f5dbfe095fc0480f19054b2fd  $BUILD/target/release/uor-chat" | shasum -a 256 -c -
```

Set `CHAT` to that executable, `MODEL` to one of the four frozen files and `MODEL_SHA` to its recorded digest. Set `TOKENIZER` to the matching 4,096-entry tokenizer and `INPUTS` to [the fifteen published 4427 conversations](../codex-4427/conversations.jsonl). Set `OUT` to an unused directory with an existing parent. Run once per file. Model and tokenizer binaries are maintained separately from this repository.

```bash
set -euo pipefail
: "${CHAT:?}" "${MODEL:?}" "${MODEL_SHA:?}" "${TOKENIZER:?}" "${INPUTS:?}" "${OUT:?}"
digest() { shasum -a 256 "$1" | cut -d ' ' -f1; }
tokenizer_sha=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
test "$(digest "$MODEL")" = "$MODEL_SHA"
test "$(digest "$TOKENIZER")" = "$tokenizer_sha"
test "$(digest "$INPUTS")" = 4273d3cbd5008c7e2dd051c0047bdd3f9076108f340a2af56265f8b8ef9c65b2
mkdir "$OUT"
jq -nc --arg ck "$MODEL_SHA" --arg tk "$tokenizer_sha" '{schema:"uor-r4.butterfly-v4-chat/1",checkpoint_sha256:$ck,tokenizer_sha256:$tk,dialogue_protocol:2,vocab_size:4096,bos_id:0,eos_id:1}' > "$OUT/manifest.json"
manifest_sha=$(digest "$OUT/manifest.json")
while IFS= read -r row; do
  id=$(jq -r '.id' <<< "$row")
  base="$OUT/$id"
  jq -c '.messages' <<< "$row" > "$base.messages.json"
  "$CHAT" --butterfly-v4 "$OUT/manifest.json" "$manifest_sha" "$MODEL" "$TOKENIZER" "$base.messages.json" 48 --trace "$base.trace.json" > "$base.stdout" 2> "$base.stderr"
  jq -en --argjson row "$row" --arg ck "$MODEL_SHA" --arg tk "$tokenizer_sha" --arg mh "$manifest_sha" --slurpfile t "$base.trace.json" '$t[0] as $s | $s.prefix==$row.prefix and $s.prefix_u16le_sha256==$row.prefix_u16le_sha256 and $s.checkpoint_sha256==$ck and $s.tokenizer_sha256==$tk and $s.manifest_sha256==$mh and $s.max_tokens==48 and (if $s.stop=="eos" then $s.emitted[-1]==1 and ($s.emitted|length)<=48 elif $s.stop=="cap" then ($s.emitted|length)==48 and ($s.emitted|index(1))==null else false end)' >/dev/null
  test "$(cat "$base.stderr")" = "stop=$(jq -r '.stop' "$base.trace.json")"
  bytes=$(base64 < "$base.stdout" | tr -d '\n')
  jq -nc --arg id "$id" --rawfile display "$base.stdout" --arg bytes "$bytes" --arg sha "$(digest "$base.stdout")" --arg trace "$(digest "$base.trace.json")" --slurpfile t "$base.trace.json" '{id:$id,prefix_sha256:$t[0].prefix_u16le_sha256,emitted:$t[0].emitted,stop:$t[0].stop,stdout_display:$display,stdout_base64:$bytes,stdout_sha256:$sha,trace_sha256:$trace}' >> "$OUT/replies.jsonl"
done < "$INPUTS"
jq -se 'length==15 and (unique_by(.prefix_sha256)|length)==13 and (group_by(.prefix_sha256)|all(.[]; ([.[]|del(.id)]|unique|length)==1))' "$OUT/replies.jsonl" >/dev/null
shasum -a 256 "$OUT/replies.jsonl"
```

The compact records join the original messages by case ID and exact token-prefix hash. `stdout_base64` preserves the literal output bytes, including truncated UTF-8 byte sequences. `stdout_display` is the decoded display text. The trace hash binds the native state digests and greedy output for each token. A duplicate history must produce exactly the same record apart from the case ID. Existing 468 and 471 results must additionally match the original emitted IDs, stop, and both stdout and trace hashes on all fifteen entries. The banded parent and the four-head trial have their own committed output records.


Compare each full capture to the corresponding compact receipt in `evidence/` with `cmp`. For the two retention references also verify the published checkpoint-specific hashes against the current client. With `CHECKPOINT` set to 468 or 471, run:

```bash
jq -en --arg k "claude$CHECKPOINT" --slurpfile old "$INPUTS" --slurpfile new "$OUT/replies.jsonl" '
  $new | length == 15 and ([.[].id] | unique | length) == 15 and
  all(.[]; . as $r | ($old | map(select(.id == $r.id))) as $x |
    ($x | length) == 1 and $x[0].prefix_u16le_sha256 == $r.prefix_sha256 and
    ($x[0][$k] | .emitted == $r.emitted and .stop == $r.stop and
      .stdout_sha256 == $r.stdout_sha256 and .trace_sha256 == $r.trace_sha256))'
```

[Reproduce the passive first-decision read](OBSERVER.md) using the same client traces. The banded starting checkpoint has no dynamic copy pointer. The observer accepts the three fitted pointer artifacts.
