#!/usr/bin/env bash
# One-epoch run of the 44M-parameter ternary-core model on tokens-8k-reasoning.
#
# Detached (setsid) so an opencode/harness restart cannot kill it, and watched: RSS above 26 GB is
# killed before the kernel OOM killer can take the host (that has happened once already).
set -euo pipefail
cd "$(dirname "$0")/.."

export UOR4_TOKENIZER_SHA256=7d1d0ce286ad0ed190272410d6add285a2d74f3be09ce05342b3d3ef8547603b
D=/mnt/plexpool/uor-r4-corpus/data-root
OUT=/mnt/plexpool/uor-r4-corpus/runs/core38-epoch1
LOG="$OUT.log"
C=./local/probe-target/release/train-in-space

T=$(sha256sum /mnt/plexpool/uor-r4-corpus/tokens-8k-reasoning/tokens.u16 | cut -d' ' -f1)
M=$(sha256sum /mnt/plexpool/uor-r4-corpus/tokens-8k-reasoning/response_mask.u8 | cut -d' ' -f1)

NEED_RAM_GB=26 NEED_VRAM_MB=10000 MAX_WAIT_S=1800 ./scripts/train-guard.sh
echo "guard passed $(date -u +%FT%TZ)" >> "$LOG"

setsid nohup "$C" \
  --data-root $D \
  --train-split /mnt/plexpool/uor-r4-corpus/tokens-8k-reasoning \
  --train-sha256 "$T" --train-mask-sha256 "$M" \
  --dev $D/ft/dev --dev-tokens 8192 \
  --objective nearest --fast-rivals 0 --rivals 64 --rivals-chunked 1 \
  --distances-fused 1 --readout-popcount 1 \
  --tail-weight 0.125 --head-margin 0.1 --train-as-served 1 \
  --hamming-read 0 --hamming-ask 0 --token-margin 0.02 \
  --writer-address centroids --writer-probes 8 \
  --width 768 --dense-mlp 4096 --vocab-size 8192 \
  --context 512 --train-window 512 \
  --steps 612000 --batch 3 --micro-batch 3 \
  --fused-quantize 1 --lr 0.003 --lr-end 0 --lr-cosine 1 --seed 1 \
  --eval-every 25000 --samples 0 --kept-cells 16 --writer-cells identity \
  --harmonic-mix 1 --harmonic-sh 4 \
  --out "$OUT" >> "$LOG" 2>&1 &
TPID=$!
echo "$TPID" > "$OUT.pid"
echo "trainer $TPID started $(date -u +%FT%TZ)" >> "$LOG"

# Watchdog: kill the trainer, never the host.
for _ in $(seq 1 100000); do
    kill -0 "$TPID" 2>/dev/null || { echo "trainer exited $(date -u +%FT%TZ)" >> "$LOG"; exit 0; }
    rss=$(ps -o rss= -p "$TPID" 2>/dev/null | tr -d ' ')
    if [ -n "$rss" ] && [ "$rss" -gt 26000000 ]; then
        echo "watchdog: RSS ${rss}kB above 26GB, killing $TPID $(date -u +%FT%TZ)" >> "$LOG"
        kill -9 "$TPID" 2>/dev/null || true
        exit 1
    fi
    sleep 20
done
