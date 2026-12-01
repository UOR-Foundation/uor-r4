#!/usr/bin/env bash
# [claude] claude-457 Gate 0: the 40 replies of one saved file through the ordinary client
# (uor-chat --butterfly-v4, greedy, cap 48). Turn 2 is given the client's own turn-1 reply.
# usage: score.sh LABEL CHECKPOINT OUT_DIR   (CPU; refuses an existing OUT_DIR)
set -euo pipefail
LABEL=$1; CKPT=$2; OUT=$3
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN=${UOR_457_CHAT:?set UOR_457_CHAT to the uor-chat built from this branch}
TOK=${UOR_457_TOKENIZER:?set UOR_457_TOKENIZER to the pinned tokenizer.json}
P="$HERE/passages.json"
if [[ -e "$OUT" ]]; then echo "refusing to overwrite $OUT" >&2; exit 1; fi
mkdir -p "$OUT/conv"
SHA=$(sha256sum "$CKPT" | cut -c1-64); TSHA=$(sha256sum "$TOK" | cut -c1-64)
M="$OUT/manifest.json"
jq -cn --arg c "$SHA" --arg t "$TSHA" '{schema:"uor-r4.butterfly-v4-chat/1",checkpoint_sha256:$c,tokenizer_sha256:$t,dialogue_protocol:2,vocab_size:4096,bos_id:0,eos_id:1}' > "$M"
MSHA=$(sha256sum "$M" | cut -c1-64)
fact=0; partner=0; rows="[]"
for i in $(seq 0 9); do
  id=$(jq -r ".[$i].id" "$P")
  for v in orig edit; do
    if [[ $v == orig ]]; then
      user1=$(jq -r ".[$i] | .passage + \" \" + .q1" "$P"); want1=$(jq -r ".[$i].a1" "$P")
    else
      # Literal replacement (split/join), the edit words occur once in the passage and in a1.
      user1=$(jq -r ".[$i] | .edit as \$e | (.passage | split(\$e[0]) | join(\$e[1])) + \" \" + .q1" "$P")
      want1=$(jq -r ".[$i] | .edit as \$e | .a1 | split(\$e[0]) | join(\$e[1])" "$P")
    fi
    q2=$(jq -r ".[$i].q2" "$P"); want2=$(jq -r ".[$i].a2" "$P")
    c1="$OUT/conv/$id-$v-1.json"; c2="$OUT/conv/$id-$v-2.json"
    jq -cn --arg u "$user1" '[{role:"user",content:$u}]' > "$c1"
    "$BIN" --butterfly-v4 "$M" "$MSHA" "$CKPT" "$TOK" "$c1" 48 > "$OUT/conv/$id-$v-1.reply" 2> "$OUT/conv/$id-$v-1.stop" || true
    r1=$(sed -e 's/^ //' "$OUT/conv/$id-$v-1.reply")
    jq -cn --arg u "$user1" --arg a "$r1" --arg q "$q2" '[{role:"user",content:$u},{role:"assistant",content:$a},{role:"user",content:$q}]' > "$c2"
    "$BIN" --butterfly-v4 "$M" "$MSHA" "$CKPT" "$TOK" "$c2" 48 > "$OUT/conv/$id-$v-2.reply" 2> "$OUT/conv/$id-$v-2.stop" || true
    r2=$(sed -e 's/^ //' "$OUT/conv/$id-$v-2.reply")
    s1=$(grep -o 'stop=[a-z_]*' "$OUT/conv/$id-$v-1.stop" | head -1); s2=$(grep -o 'stop=[a-z_]*' "$OUT/conv/$id-$v-2.stop" | head -1)
    h1=false; h2=false
    [[ $s1 == stop=eos && "$r1" == "$want1" ]] && { h1=true; fact=$((fact+1)); }
    [[ $s2 == stop=eos && "$r2" == "$want2" ]] && { h2=true; partner=$((partner+1)); }
    rows=$(jq -c --arg id "$id" --arg v "$v" --arg r1 "$r1" --arg w1 "$want1" --arg s1 "$s1" --argjson h1 $h1 \
      --arg r2 "$r2" --arg w2 "$want2" --arg s2 "$s2" --argjson h2 $h2 \
      '. + [{id:$id,version:$v,fact_reply:$r1,fact_expected:$w1,fact_stop:$s1,fact_hit:$h1,partner_reply:$r2,partner_expected:$w2,partner_stop:$s2,partner_hit:$h2}]' <<< "$rows")
  done
done
jq -n --arg l "$LABEL" --arg c "$SHA" --argjson f $fact --argjson p $partner --argjson rows "$rows" \
  '{unit:"claude-457",what:"gate0-client-score",label:$l,checkpoint_sha256:$c,fact_hits:$f,partner_hits:$p,replies:$rows}' > "$OUT/score.json"
echo "[score $LABEL] fact=$fact/20 partner=$partner/20 checkpoint=$SHA"
