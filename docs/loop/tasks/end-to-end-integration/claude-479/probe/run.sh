#!/usr/bin/env bash
# [claude] claude-479 on Wick: the trunk-geometry diagnostic the owner released on 2026-12-03T14:37:09Z. No training,
# no blind panel: four spent sealed panels (claude-469, 473, 476, 478; 48 wordings, 1,024 rows), four files
# (f0, fa, claude-468 s5000, claude-477 s5000), one `probe479` run each through the client's prepared CPU operator.
# Builds claude-469's kit tree (80864529, the tree of the 3b9f59a3 binary that scored claude-469 and claude-478) with
# probe479.rs added as one module and one subcommand; nothing else in the tree changes.
# Fails closed: any input off its pin; a no-op read that changes a greedy token; a reply of claude-468's s5000 on
# claude-469's panel, or of claude-477's s5000 on claude-478's panel, that differs from the GPU-checked replay those
# units scored (text and stop, 256/256 each).
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR)
set -Eeuo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
W=$HOME/work/claude
C=$W/c479
TREE=$W/c469/src-run2
TREE_COMMIT=80864529a341482b46e425287031293f4d14594b
ART=/mnt/plexpool/uor-r4-corpus/runs/20261129-claude-448-full-f0-fa-r2/artifacts
T=$W/c453/chat/tokenizer.json
F0=$ART/v4f_d1024_l6_h8sk16_band0_sorted.uorbfy04
FA=$ART/v4f_d1024_l6_h8sk16_band1_sorted.uorbfy04
S468=$W/c468/run1/kv-ptr-adv.uorbfy04
S477=$W/c477/run1/kv-ptr-adv.uorbfy04
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
[[ "$(cat $W/c469/src-run2.commit)" == "$TREE_COMMIT" ]] || { echo "KIT TREE IS NOT $TREE_COMMIT" >&2; exit 10; }
for pair in "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$F0 8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f" \
            "$FA c69d339d7a7c7a3fea7141cba016d389a262e60d3a2a5f02d9db7046e9f17eae" \
            "$S468 2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d" \
            "$S477 ef63baca40419e30d80838428429cea6349db51f2b1e15146559845df6c0a076" \
            "$W/c469/draw/sealed/inputs.json ea1f93970f49b529c5a8e43f26a864c527fdb1023f9563dcc9789cc3a3d0def9" \
            "$W/c469/draw/sealed/labels.json 22fe6c8a8eecb4a9a65592413603027dc5d8cadfcabc38e48c3388996a93efa8" \
            "$W/c473/draw/sealed/inputs.json 93460951b3e4f031ec0f9dc773d22e9379b251587f57922a4381b44196475887" \
            "$W/c473/draw/sealed/labels.json 9a946bde9b9b4ad77fe6c572d922219a66a69dace5587e283c50f59df0e10caa" \
            "$W/c476/draw/sealed/inputs.json a2d8aa9051706f38c6fb91e77d8e406f33b1b0a9d59796ea631a0b8ad8b2fbb6" \
            "$W/c476/draw/sealed/labels.json 0c8044b9e529f5adb6ccdc2783d0371df7d1da245221d167b239b9ab4e969528" \
            "$W/c478/draw/sealed/inputs.json 59fed0575a92b934bc74dc80edef007341441e5c521ef7604c5d460301989c3b" \
            "$W/c478/draw/sealed/labels.json f3ab9e59ab0724e496d6548171de5b0f0ea6dc8fb9e4042899231269a732ffa0"; do
  f=${pair% *}; want=${pair##* }
  [[ "$(sha256sum "$f" | cut -c1-64)" == "$want" ]] || { echo "INPUT OFF ITS PIN: $f" >&2; exit 10; }
done

# Build: a copy of the kit tree with probe479.rs as one module and one subcommand (CPU only, two jobs: Wick is shared).
mkdir -p "$C"
if [[ ! -d $C/src ]]; then
  cp -a "$TREE" "$C/src"
  K=$C/src/docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src
  grep -qx 'mod fresh256;' "$K/main.rs" && grep -q '"fresh256-replay" => fresh256::cmd_fresh256_replay(&args\[2..\]),' "$K/main.rs" \
    || { echo "THE KIT main.rs IS NOT THE EXPECTED SHAPE" >&2; exit 10; }
  sed -i 's/^mod fresh256;$/mod fresh256;\nmod probe479;/' "$K/main.rs"
  sed -i 's/^\(\s*\)"fresh256-replay" => fresh256::cmd_fresh256_replay(&args\[2..\]),$/&\n\1"probe479" => probe479::cmd_probe479(\&args[2..]),/' "$K/main.rs"
  [[ $(grep -c 'probe479' "$K/main.rs") == 2 ]] || { echo "THE PATCH DID NOT APPLY" >&2; exit 10; }
fi
cp "$HERE/probe479.rs" "$C/src/docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/probe479.rs"
export PATH=$HOME/.cargo/bin:$PATH
mkdir -p "$C/tmp"; export TMPDIR=$C/tmp   # Wick's /tmp is over its quota (blake3's build script failed there)
[[ $(grep -c probe479 "$C/src/docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/main.rs") == 2 ]] || { echo "THE KIT main.rs IS NOT PATCHED ONCE" >&2; exit 10; }
( cd "$C/src" && CARGO_TARGET_DIR=$C/target cargo build -j 2 --release \
    --manifest-path docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/Cargo.toml ) > "$C/build.log" 2>&1
B=$C/target/release/butterfly-v4

mkdir -p "$RUN"; cd "$RUN"
jq -n --arg w "$W" '[
  {name: "claude-469-sealed", inputs: "\($w)/c469/draw/sealed/inputs.json", labels: "\($w)/c469/draw/sealed/labels.json",
   pin_inputs: "ea1f93970f49b529c5a8e43f26a864c527fdb1023f9563dcc9789cc3a3d0def9", pin_labels: "22fe6c8a8eecb4a9a65592413603027dc5d8cadfcabc38e48c3388996a93efa8"},
  {name: "claude-473-sealed", inputs: "\($w)/c473/draw/sealed/inputs.json", labels: "\($w)/c473/draw/sealed/labels.json",
   pin_inputs: "93460951b3e4f031ec0f9dc773d22e9379b251587f57922a4381b44196475887", pin_labels: "9a946bde9b9b4ad77fe6c572d922219a66a69dace5587e283c50f59df0e10caa"},
  {name: "claude-476-sealed", inputs: "\($w)/c476/draw/sealed/inputs.json", labels: "\($w)/c476/draw/sealed/labels.json",
   pin_inputs: "a2d8aa9051706f38c6fb91e77d8e406f33b1b0a9d59796ea631a0b8ad8b2fbb6", pin_labels: "0c8044b9e529f5adb6ccdc2783d0371df7d1da245221d167b239b9ab4e969528"},
  {name: "claude-478-sealed", inputs: "\($w)/c478/draw/sealed/inputs.json", labels: "\($w)/c478/draw/sealed/labels.json",
   pin_inputs: "59fed0575a92b934bc74dc80edef007341441e5c521ef7604c5d460301989c3b", pin_labels: "f3ab9e59ab0724e496d6548171de5b0f0ea6dc8fb9e4042899231269a732ffa0"}]' > panels.json
sha256sum "$B" "$HERE/probe479.rs" "$HERE/run.sh" "$T" "$F0" "$FA" "$S468" "$S477" panels.json > inputs.sha256

for pair in "f0 $F0" "fa $FA" "s468 $S468" "s477 $S477"; do
  A=${pair%% *}; F=${pair#* }
  echo "=== $A $(date -u +%FT%TZ)"
  "$B" probe479 --ckpt "$F" --tokenizer "$T" --panels panels.json --out "$A.json" --vectors "$A-vectors.json" > "$A.log" 2>&1
  jq -e '.rows == 1024 and .wordings == 48 and .job_wordings == 24 and .noop_read_greedy_diffs == 0' "$A.json" > /dev/null \
    || { echo "[$A] NOT 1,024 ROWS OF 48 WORDINGS (24 JOB), OR THE NO-OP READ MOVED A TOKEN" >&2; exit 7; }
done

# Identity: the trained files' replies here equal the GPU-checked replays their own blind units scored.
same() { # arm panel replay
  jq -c --arg p "$2" '[.[] | select(.panel == $p) | [.k, .reply, .stop]]' "$1-vectors.json" > "$1-$2-replies.json"
  jq -c '[.arms.active.replies[] | [.k, .reply, .stop]]' "$3" > "$1-$2-scored-replies.json"
  cmp -s "$1-$2-replies.json" "$1-$2-scored-replies.json" || { echo "[$1] REPLIES ON $2 DIFFER FROM THE SCORED REPLAY" >&2; exit 6; }
  echo "[$1] replies on $2 == the scored replay (256/256, text and stop)"
}
same s468 claude-469-sealed "$W/c469/run2/s5000-fresh-replay.json"
same s477 claude-478-sealed "$W/c478/blind/s5000-fresh-replay.json"
rm ./*-replies.json

for A in f0 fa s468 s477; do jq -c --arg a "$A" '{arm: $a, ckpt_sha256, probes}' "$A.json"; done | jq -s . > probes.json
sha256sum ./*.json > reports.sha256
echo "PROBE479_DONE $(date -u +%FT%TZ)"
