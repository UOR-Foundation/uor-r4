#!/bin/bash
# claude-506 U3: relay the seven corpus files, heldout and tokenizer from Wick to the pod; verify sha256 on the pod.
# No dev-test file is copied, opened or hashed.
set -euo pipefail
POD=$1
UP=$HOME/uor-r4/scripts/pod/uor-pod
P=/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus
$UP ssh $POD 'mkdir -p /workspace/c506/inputs/corpus /workspace/c506/inputs/m2-fresh256 /workspace/c506/run /workspace/c506/scratch'
send() { # wick_path pod_path sha
  ssh wick "cat $1" | $UP ssh $POD "cat > $2"
  got=$($UP ssh $POD "sha256sum $2" | cut -c1-64)
  [ "$got" = "$3" ] && echo "ok $2" || { echo "SHA MISMATCH $2 $got"; exit 3; }
}
C=/workspace/c506/inputs/corpus
send $P/train.tokens.u16 $C/train.tokens.u16 ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670
send $P/train.mask.u8 $C/train.mask.u8 c90aaea431910dd82ccb277678b99fad3ef7ae78e1c8d6826aeabbc4c0f88292
send $P/dev-tune.tokens.u16 $C/dev-tune.tokens.u16 99b714a67415d92e42750577110d9ce405625d93adabbd906739bbfca60d9c78
send $P/dev-tune.mask.u8 $C/dev-tune.mask.u8 643fccbbd63f38f4ac61dbedff02d75964c91809d9b277e75a27e5a8fbd30199
send $P/dev-tune.novel.u8 $C/dev-tune.novel.u8 6239ac461ebb4e32fe8f170290ffd78c6d3149e0214b67e8068a485816e29fe4
send $P/dev-tune.absent.u8 $C/dev-tune.absent.u8 8860f193f6f069037ac87f2a590a3a6ddd1d3ba72c0b3a0de148a6aa08cc658b
send $P/id-bytes.u8 $C/id-bytes.u8 befb22f6908751ae522a80336afa584eb2c24e36a10b90ad3105e39271a48ac9
send /mnt/plexpool/uor-r4-corpus/inputs/chat-v0-p2/heldout.u16 /workspace/c506/inputs/heldout.u16 e5f400b0e676791fd0458ce810163c5d2542adda80dccc8282f37d9ca8904cef
send $HOME/work/claude/c453/chat/tokenizer.json /workspace/c506/inputs/tokenizer.json a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
echo staged
