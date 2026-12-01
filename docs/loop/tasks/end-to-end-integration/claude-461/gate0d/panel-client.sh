#!/usr/bin/env bash
# [claude] claude-461: the m2-fresh256 active-arm conversations (written by `fresh256-replay
# --conv-dir`) through the ordinary client (uor-chat --butterfly-v4, greedy, cap 48). Writes
# replies.json as [[reply, stop], ...] in case order, the shape run.sh compares with the replay.
# A client that exits non-zero is recorded as stop "error"; the script then exits 3 after writing.
# usage: panel-client.sh CHECKPOINT CONV_DIR OUT_DIR   (CPU; refuses an existing OUT_DIR)
set -euo pipefail
CKPT=$1; CONV=$2; OUT=$3
BIN=${UOR_461_CHAT:?set UOR_461_CHAT to the uor-chat built from this branch}
TOK=${UOR_461_TOKENIZER:?set UOR_461_TOKENIZER to the pinned tokenizer.json}
if [[ -e "$OUT" ]]; then echo "refusing to overwrite $OUT" >&2; exit 1; fi
mkdir -p "$OUT/r"
SHA=$(sha256sum "$CKPT" | cut -c1-64); TSHA=$(sha256sum "$TOK" | cut -c1-64)
M="$OUT/manifest.json"
jq -cn --arg c "$SHA" --arg t "$TSHA" '{schema:"uor-r4.butterfly-v4-chat/1",checkpoint_sha256:$c,tokenizer_sha256:$t,dialogue_protocol:2,vocab_size:4096,bos_id:0,eos_id:1}' > "$M"
MSHA=$(sha256sum "$M" | cut -c1-64)
errors=0; rows="[]"
for f in "$CONV"/*.json; do
  k=$(basename "$f" .json)
  if "$BIN" --butterfly-v4 "$M" "$MSHA" "$CKPT" "$TOK" "$f" 48 > "$OUT/r/$k.reply" 2> "$OUT/r/$k.stop"; then
    s=$(grep -o 'stop=[a-z_]*' "$OUT/r/$k.stop" | head -1 || true); s=${s#stop=}; [[ -z $s ]] && s=error
  else s=error; fi
  [[ $s == error ]] && errors=$((errors+1))
  # Keep trailing newlines: `$(...)` alone strips them.
  r=$(sed -e '1s/^ //' "$OUT/r/$k.reply"; printf x); r=${r%x}
  rows=$(jq -c --arg r "$r" --arg s "$s" '. + [[$r, $s]]' <<< "$rows")
done
jq -c . <<< "$rows" > "$OUT/replies.json"
echo "[panel-client] replies=$(jq length "$OUT/replies.json") errors=$errors checkpoint=$SHA"
if (( errors > 0 )); then exit 3; fi
