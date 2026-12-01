#!/usr/bin/env bash
# Start a training run only when the host actually has headroom.
#
# Written after a batch-6 run reached 25.7 GB RSS on a 59 GB box that already held llama-server
# (9.8 GB) and agy (5.3 GB), which took the whole machine down. Nothing here guesses: it waits for
# llama-server to disappear if asked, then checks free RAM and free VRAM, and refuses rather than
# starting into a squeeze.
#
#   NEED_RAM_GB   minimum "available" RAM before starting (default 30)
#   NEED_VRAM_MB  minimum free VRAM before starting     (default 12000)
#   MAX_WAIT_S    how long to wait for headroom         (default 1800)
#   WAIT_FOR_LLAMA=1  also wait for llama-server to exit first
set -euo pipefail

need_ram_gb=${NEED_RAM_GB:-30}
need_vram_mb=${NEED_VRAM_MB:-12000}
max_wait=${MAX_WAIT_S:-1800}
waited=0

if [ "${WAIT_FOR_LLAMA:-0}" = "1" ]; then
    while pgrep -x llama-server >/dev/null 2>&1; do
        if [ "$waited" -ge "$max_wait" ]; then
            echo "guard: gave up waiting for llama-server after ${max_wait}s" >&2
            exit 1
        fi
        sleep 15
        waited=$((waited + 15))
    done
    echo "guard: llama-server is down"
fi

while :; do
    avail=$(free -g | awk 'NR==2{print $7}')
    vused=$(nvidia-smi --query-gpu=memory.used --format=csv,noheader,nounits | head -1)
    vtotal=$(nvidia-smi --query-gpu=memory.total --format=csv,noheader,nounits | head -1)
    vfree=$((vtotal - vused))
    if [ "$avail" -ge "$need_ram_gb" ] && [ "$vfree" -ge "$need_vram_mb" ]; then
        echo "guard: headroom ok — ram ${avail}G available (need ${need_ram_gb}G), vram ${vfree}M free (need ${need_vram_mb}M)"
        exit 0
    fi
    if [ "$waited" -ge "$max_wait" ]; then
        echo "guard: refusing to start — ram ${avail}G available (need ${need_ram_gb}G), vram ${vfree}M free (need ${need_vram_mb}M)" >&2
        exit 1
    fi
    sleep 15
    waited=$((waited + 15))
done
