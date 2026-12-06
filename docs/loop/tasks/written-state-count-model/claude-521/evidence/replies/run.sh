#!/bin/bash
set -u
A=/mnt/plexpool/uor-r4-archive/c521
TOK=$HOME/work/claude/c453/chat/tokenizer.json
CONV=$HOME/work/claude/c508/repo/docs/loop/tasks/end-to-end-integration/codex-4427/conversations.jsonl
cd $A/replies
digest() { sha256sum "$1" | cut -d" " -f1; }
tsha=$(digest $TOK)
for spec in "Z18 $A/target-chat/release/uor-chat" "Z22 $A/target-chat22/release/uor-chat" "Z0 $A/target-chat/release/uor-chat"; do
  set -- $spec; tag=$1; CHAT=$2; model=$A/runs/$tag/artifacts/$tag.uorbfy04; msha=$(digest $model)
  mkdir -p $tag
  jq -nc --arg ck "$msha" --arg tk "$tsha" "{schema:\"uor-r4.butterfly-v4-chat/1\",checkpoint_sha256:\$ck,tokenizer_sha256:\$tk,dialogue_protocol:2,vocab_size:4096,bos_id:0,eos_id:1}" > $tag/manifest.json
  msh=$(digest $tag/manifest.json)
  for id in 01-hello 02-arith 03-qa 04-told-one-turn 05-told-three-turns 06-rust 07-story c1-near-job; do
    jq -c "select(.id==\"$id\")|.messages" $CONV > $tag/$id.messages.json
    nice -n 10 taskset -c 14 $CHAT --butterfly-v4 $tag/manifest.json $msh $model $TOK $tag/$id.messages.json 48 --trace $tag/$id.trace.json > $tag/$id.reply 2> $tag/$id.err
    echo "$tag $id rc=$? $(cat $tag/$id.err)" >> status
  done
done
echo ALL_DONE >> status
