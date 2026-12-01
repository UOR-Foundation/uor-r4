#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$#" == 1 ]] || { echo 'usage: reproduce.sh NEW_DIRECTORY' >&2; exit 2; }
unit="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
dest="$(realpath -m -- "$1")"
[[ "$dest" == /mnt/plexpool/uor-r4-corpus/runs/* ]] || exit 2
cd "$unit"
sha256sum -c stock.sha256
printf '%s\n' 'cc89c78bac1be27c450555204800988ec13b2134f2bdf522ae23c3ec7915266f  omit-kv.patch' | sha256sum -c -
mkdir -m 700 "$dest"
cd "$dest"
patch --batch --fuzz=0 -o omit-kv.cu "$unit/stock.cu" < "$unit/omit-kv.patch"
/usr/local/cuda/bin/nvcc -cubin -arch=sm_89 -O3 -x cu -Xptxas=-v omit-kv.cu -o omit-kv.sm89.cubin > nvcc.log 2>&1
printf '%s\n' '1d9224a10e27afed94e3700204560063c879129a98514d68de05bf1b61567782  omit-kv.cu' | sha256sum -c -
"$unit/audit-kv.sh" omit-kv.sm89.cubin audit
"$unit/audit-post.sh" "$unit/stock.sm89.cubin" omit-kv.sm89.cubin audit
cmp omit-kv.sm89.cubin "$unit/omit-kv.sm89.cubin"
