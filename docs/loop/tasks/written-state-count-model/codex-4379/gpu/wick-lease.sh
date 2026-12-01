# Source from the Wick wrappers after verifying the corresponding build manifest.
lock="$HOME/uor-codex/20261118-diagnostics/wick-codex-gpu.lock"
test -f "$lock"
exec 9<>"$lock"
flock -n 9 || exit 75

device=$(nvidia-smi --query-gpu=name,uuid,compute_cap --format=csv,noheader)
[[ "$device" =~ ^NVIDIA\ GeForce\ RTX\ 4090,\ (GPU-[[:xdigit:]-]+),\ 8\.9$ ]]
uuid=${BASH_REMATCH[1]}
pids=$(nvidia-smi --id="$uuid" --query-compute-apps=pid --format=csv,noheader)
[[ -z "$pids" ]]
used=$(nvidia-smi --id="$uuid" --query-gpu=memory.used --format=csv,noheader,nounits)
[[ "$used" =~ ^[0-9]+$ && "$used" -le 32 ]]
printf 'device=%s\ncompute_apps=0\nmemory_used_mib=%s\n' "$device" "$used" >&2

export CUDA_DISABLE_PTX_JIT=1 CUDA_VISIBLE_DEVICES="$uuid"
