#!/usr/bin/env bash
# [claude] claude-462 (copied from claude-461 gate0d/score.sh, data file made a parameter): the held-out replies of one split of one saved file through the ordinary
# client (uor-chat --butterfly-v4, greedy, cap 48). Turn 2 is given the client's own turn-1 reply.
# A client that exits non-zero is recorded as stop "error", and this script then exits 3 after
# writing score.json, so a crash can never be scored as an ordinary miss.
# usage: score.sh LABEL CHECKPOINT OUT_DIR DATA SPLIT   (SPLIT is B, M, W, P or Q; CPU; refuses an existing OUT_DIR)
set -euo pipefail
LABEL=$1; CKPT=$2; OUT=$3; DATA=$4; SPLIT=$5
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN=${UOR_462_CHAT:?set UOR_462_CHAT to the uor-chat built from this branch}
TOK=${UOR_462_TOKENIZER:?set UOR_462_TOKENIZER to the pinned tokenizer.json}
if [[ -e "$OUT" ]]; then echo "refusing to overwrite $OUT" >&2; exit 1; fi
mkdir -p "$OUT/conv"
SHA=$(sha256sum "$CKPT" | cut -c1-64); TSHA=$(sha256sum "$TOK" | cut -c1-64)
M="$OUT/manifest.json"
jq -cn --arg c "$SHA" --arg t "$TSHA" '{schema:"uor-r4.butterfly-v4-chat/1",checkpoint_sha256:$c,tokenizer_sha256:$t,dialogue_protocol:2,vocab_size:4096,bos_id:0,eos_id:1}' > "$M"
MSHA=$(sha256sum "$M" | cut -c1-64)
N=$(jq --arg s "$SPLIT" '[.rows[] | select(.split==$s)] | length' "$DATA")
if [[ ! $SPLIT =~ ^[BMWPQ]$ ]] || (( N == 0 )); then echo "split '$SPLIT' has no rows" >&2; exit 2; fi
fact=0; partner=0; errors=0; rows="[]"
# One client call; prints the stop name (eos|cap|invalid_bos|error) as the replay spells it.
turn() { # conv reply stopfile
  if "$BIN" --butterfly-v4 "$M" "$MSHA" "$CKPT" "$TOK" "$1" 48 > "$2" 2> "$3"; then
    local s; s=$(grep -o 'stop=[a-z_]*' "$3" | head -1 || true); s=${s#stop=}
    if [[ -z $s ]]; then echo error; else echo "$s"; fi
  else echo error; fi
}
for i in $(seq 0 $((N - 1))); do
  row=$(jq -c --arg s "$SPLIT" "[.rows[] | select(.split==\$s)][$i]" "$DATA")
  id=$(jq -r .id <<< "$row"); v=$(jq -r .version <<< "$row")
  user1=$(jq -r .user1 <<< "$row"); want1=$(jq -r .fact <<< "$row")
  q2=$(jq -r .q2 <<< "$row"); want2=$(jq -r .partner <<< "$row")
  b="$OUT/conv/$id-$v"
  jq -cn --arg u "$user1" '[{role:"user",content:$u}]' > "$b-1.json"
  s1=$(turn "$b-1.json" "$b-1.reply" "$b-1.stop")
  # Keep trailing newlines: `$(...)` alone strips them (claude-459 dry run, a cap reply ending "\n\n").
  r1=$(sed -e '1s/^ //' "$b-1.reply"; printf x); r1=${r1%x}
  jq -cn --arg u "$user1" --arg a "$r1" --arg q "$q2" '[{role:"user",content:$u},{role:"assistant",content:$a},{role:"user",content:$q}]' > "$b-2.json"
  s2=$(turn "$b-2.json" "$b-2.reply" "$b-2.stop")
  r2=$(sed -e '1s/^ //' "$b-2.reply"; printf x); r2=${r2%x}
  [[ $s1 == error ]] && errors=$((errors+1)); [[ $s2 == error ]] && errors=$((errors+1))
  h1=false; h2=false
  [[ $s1 == eos && "$r1" == "$want1" ]] && { h1=true; fact=$((fact+1)); }
  [[ $s2 == eos && "$r2" == "$want2" ]] && { h2=true; partner=$((partner+1)); }
  rows=$(jq -c --arg id "$id" --arg v "$v" --arg r1 "$r1" --arg w1 "$want1" --arg s1 "$s1" --argjson h1 $h1 \
    --arg r2 "$r2" --arg w2 "$want2" --arg s2 "$s2" --argjson h2 $h2 \
    '. + [{id:$id,version:$v,fact_reply:$r1,fact_expected:$w1,fact_stop:$s1,fact_hit:$h1,partner_reply:$r2,partner_expected:$w2,partner_stop:$s2,partner_hit:$h2}]' <<< "$rows")
done
pairs=$(jq '[group_by(.id)[] | select(all(.fact_hit))] | length' <<< "$rows")
jq -n --arg sp "$SPLIT" --arg l "$LABEL" --arg c "$SHA" --argjson f $fact --argjson p $partner --argjson pr $pairs --argjson n $N --argjson e $errors --argjson rows "$rows" \
  '{unit:"claude-462",what:"gate0d-client-score",split:$sp,label:$l,checkpoint_sha256:$c,fact_hits:$f,fact_turns:$n,fact_pairs_both_exact:$pr,partner_hits:$p,client_errors:$e,replies:$rows}' > "$OUT/score.json"
echo "[score $LABEL $SPLIT] fact=$fact/$N pairs=$pairs/$((N / 2)) partner=$partner/$N errors=$errors checkpoint=$SHA"
if (( errors > 0 )); then echo "[score $LABEL $SPLIT] CLIENT ERRORS: $errors" >&2; exit 3; fi
