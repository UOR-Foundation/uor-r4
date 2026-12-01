#!/usr/bin/env bash
# [claude] claude-466: the m2-fresh256 conversations written by `fresh256-replay --conv-dir`
# (per-turn/v1: the told facts as consecutive user turns, then the question), each run through the
# ordinary client (uor-chat --butterfly-v4, greedy, cap 48). Writes replies.json, one
# {k, reply, stop} per case, the reply with one leading space stripped as the replay strips it.
# A client that exits non-zero is recorded as stop "error"; the script then exits 3 after writing.
# usage: fresh-client.sh CHECKPOINT CONV_DIR OUT_DIR   (CPU; refuses an existing OUT_DIR)
set -euo pipefail
CKPT=$1; CONV=$2; OUT=$3
BIN=${UOR_462_CHAT:?set UOR_462_CHAT to the uor-chat built from this branch}
TOK=${UOR_462_TOKENIZER:?set UOR_462_TOKENIZER to the pinned tokenizer.json}
if [[ -e "$OUT" ]]; then echo "refusing to overwrite $OUT" >&2; exit 1; fi
mkdir -p "$OUT/r"
SHA=$(sha256sum "$CKPT" | cut -c1-64); TSHA=$(sha256sum "$TOK" | cut -c1-64)
M="$OUT/manifest.json"
jq -cn --arg c "$SHA" --arg t "$TSHA" '{schema:"uor-r4.butterfly-v4-chat/1",checkpoint_sha256:$c,tokenizer_sha256:$t,dialogue_protocol:2,vocab_size:4096,bos_id:0,eos_id:1}' > "$M"
MSHA=$(sha256sum "$M" | cut -c1-64)
N=$(find "$CONV" -maxdepth 1 -name '[0-9][0-9][0-9].json' | wc -l)
(( N == 256 )) || { echo "expected 256 conversations in $CONV, found $N" >&2; exit 2; }
errors=0
: > "$OUT/rows.jsonl"
for k in $(seq 0 255); do
  f=$(printf '%s/%03d.json' "$CONV" "$k"); b=$(printf '%s/r/%03d' "$OUT" "$k")
  if "$BIN" --butterfly-v4 "$M" "$MSHA" "$CKPT" "$TOK" "$f" 48 > "$b.reply" 2> "$b.stop"; then
    s=$(grep -o 'stop=[a-z_]*' "$b.stop" | head -1 || true); s=${s#stop=}; [[ -n $s ]] || s=error
  else s=error; fi
  [[ $s == error ]] && errors=$((errors + 1))
  # Keep trailing newlines: `$(...)` alone strips them.
  r=$(sed -e '1s/^ //' "$b.reply"; printf x); r=${r%x}
  jq -cn --argjson k "$k" --arg r "$r" --arg s "$s" '{k:$k, reply:$r, stop:$s}' >> "$OUT/rows.jsonl"
done
jq -s . "$OUT/rows.jsonl" > "$OUT/replies.json"
echo "[fresh-client] $CKPT rows=256 errors=$errors"
(( errors == 0 )) || exit 3
