#!/usr/bin/env bash
# [claude] claude-480 on Wick: the key-norm counterfactual the owner released on 2026-12-03T17:07:06Z. No training, no
# blind panel: four spent sealed panels (claude-469, 473, 476, 478; 1,024 rows), two files (claude-468 s5000,
# claude-477 s5000), three arms each (raw, unit-RMS keys, scale-matched RMS keys) through the client's prepared CPU
# operator. Builds claude-469's kit tree (80864529) with probe480.rs added as one module and one subcommand.
# Fails closed: any input off its pin; a raw-arm reply that differs from the GPU-checked replay its blind unit scored
# (active and role_swapped, text and stop) or from claude-479's reply on any of the 1,024 rows; raw-arm counts on those
# panels that differ from the scored ones.
# usage: run.sh RUN_DIR   (refuses an existing RUN_DIR)
set -Eeuo pipefail
RUN=$1
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
W=$HOME/work/claude
C=$W/c480
TREE=$W/c469/src-run2
TREE_COMMIT=80864529a341482b46e425287031293f4d14594b
T=$W/c453/chat/tokenizer.json
S468=$W/c468/run1/kv-ptr-adv.uorbfy04
S477=$W/c477/run1/kv-ptr-adv.uorbfy04
# Scale-matched gains (Q12), from claude-479's evidence: the mean of the job and home fact-key norms over 1,024 rows,
# divided by 8 (sqrt 64) for the RMS, times 4096/32768. s468: (276565+340783)/2/8/8 = 4823; s477: (289855+393702)/2/8/8 = 5340.
G468=4823
G477=5340
if [[ -e "$RUN" ]]; then echo "refusing to overwrite $RUN" >&2; exit 1; fi
[[ "$(cat $W/c469/src-run2.commit)" == "$TREE_COMMIT" ]] || { echo "KIT TREE IS NOT $TREE_COMMIT" >&2; exit 10; }
for pair in "$T a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" \
            "$S468 2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d" \
            "$S477 ef63baca40419e30d80838428429cea6349db51f2b1e15146559845df6c0a076" \
            "$W/c479/run1/panels.json 0cd7ba72f8836d895b6ba669aed97837395da9201af2731d13e5571253ee9e66"; do
  f=${pair% *}; want=${pair##* }
  [[ "$(sha256sum "$f" | cut -c1-64)" == "$want" ]] || { echo "INPUT OFF ITS PIN: $f" >&2; exit 10; }
done
# claude-479's panels.json carries each sealed panel's pins; load_cases checks them again on read.
grep -q '"claude-478-sealed"' "$W/c479/run1/panels.json" || { echo "NOT CLAUDE-479'S PANEL LIST" >&2; exit 10; }

mkdir -p "$C"
if [[ ! -d $C/src ]]; then
  cp -a "$TREE" "$C/src"
  K=$C/src/docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src
  grep -qx 'mod fresh256;' "$K/main.rs" && grep -q '"fresh256-replay" => fresh256::cmd_fresh256_replay(&args\[2..\]),' "$K/main.rs" \
    || { echo "THE KIT main.rs IS NOT THE EXPECTED SHAPE" >&2; exit 10; }
  sed -i 's/^mod fresh256;$/mod fresh256;\nmod probe480;/' "$K/main.rs"
  sed -i 's/^\(\s*\)"fresh256-replay" => fresh256::cmd_fresh256_replay(&args\[2..\]),$/&\n\1"probe480" => probe480::cmd_probe480(\&args[2..]),/' "$K/main.rs"
fi
K=$C/src/docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src
cp "$HERE/probe480.rs" "$K/probe480.rs"
[[ $(grep -c probe480 "$K/main.rs") == 2 ]] || { echo "THE KIT main.rs IS NOT PATCHED ONCE" >&2; exit 10; }
export PATH=$HOME/.cargo/bin:$PATH
mkdir -p "$C/tmp"; export TMPDIR=$C/tmp   # Wick's /tmp is over its quota
( cd "$C/src" && CARGO_TARGET_DIR=$C/target cargo build -j 2 --release \
    --manifest-path docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/Cargo.toml ) > "$C/build.log" 2>&1 \
  || { tail -30 "$C/build.log" >&2; exit 11; }
B=$C/target/release/butterfly-v4

mkdir -p "$RUN"; cd "$RUN"
cp "$W/c479/run1/panels.json" panels.json
sha256sum "$B" "$HERE/probe480.rs" "$HERE/run.sh" "$T" "$S468" "$S477" panels.json > inputs.sha256

# The two files run side by side (two CPU threads of 32; Wick is shared).
echo "=== start $(date -u +%FT%TZ)"
"$B" probe480 --ckpt "$S468" --tokenizer "$T" --panels panels.json --scaled-gain $G468 --out s468.json --rows s468-rows.json > s468.log 2>&1 &
P1=$!
"$B" probe480 --ckpt "$S477" --tokenizer "$T" --panels panels.json --scaled-gain $G477 --out s477.json --rows s477-rows.json > s477.log 2>&1 &
P2=$!
wait $P1 || { echo "[s468] FAILED"; tail s468.log; exit 7; }
wait $P2 || { echo "[s477] FAILED"; tail s477.log; exit 7; }
echo "=== done $(date -u +%FT%TZ)"

# Identity 1: the raw arm's active replies equal claude-479's on all 1,024 rows (text and stop).
for A in s468 s477; do
  jq -c '[.[] | select(.arm == "raw") | [.panel, .k, .reply, .stop]]' "$A-rows.json" > a.json
  jq -c '[.[] | [.panel, .k, .reply, .stop]]' "$W/c479/run1/$A-vectors.json" > b.json
  cmp -s a.json b.json || { echo "[$A] RAW REPLIES DIFFER FROM CLAUDE-479'S" >&2; exit 6; }
  echo "[$A] raw active replies == claude-479's (1,024/1,024)"
done
# Identity 2: on its own blind panel, each file's raw arm equals the scored GPU-checked replay: replies of the active
# and role_swapped arms, and the pairs, complete and role_swapped counts.
same() { # arm panel replay
  jq -c --arg p "$2" '[.[] | select(.arm == "raw" and .panel == $p) | [.k, .reply, .stop, .rs_reply, .rs_stop]]' "$1-rows.json" > a.json
  jq -c '[.arms.active.replies, .arms.role_swapped.replies] | transpose | map([.[0].k, .[0].reply, .[0].stop, .[1].reply, .[1].stop])' "$3" > b.json
  cmp -s a.json b.json || { echo "[$1] RAW REPLIES ON $2 DIFFER FROM THE SCORED REPLAY" >&2; exit 6; }
  jq -e --arg p "$2" --slurpfile r "$3" '.part2.raw.panels[$p] == {pairs: $r[0].arms.active.pairs_both_complete_distinct,
      complete: $r[0].arms.active.complete, role_swapped: $r[0].arms.role_swapped.complete}' "$1.json" > /dev/null \
    || { echo "[$1] RAW COUNTS ON $2 DIFFER FROM THE SCORED REPLAY" >&2; exit 6; }
  echo "[$1] raw arm on $2 == the scored replay (replies 256/256 x 2 arms, and counts)"
}
same s468 claude-469-sealed "$W/c469/run2/s5000-fresh-replay.json"
same s477 claude-478-sealed "$W/c478/blind/s5000-fresh-replay.json"
rm a.json b.json
sha256sum ./*.json > reports.sha256
echo "PROBE480_DONE $(date -u +%FT%TZ)"
