#!/usr/bin/env bash
# LINT ONLY. This is not a CUDA compiler: it lets
# Clippy reach the `cuda` code of uor-r4-discrete, past build.rs, on a host
# without the CUDA toolkit. Never use it for a build that will run.
#
#   NVCC="$PWD/scripts/lint-only-nvcc-stub.sh" UOR_NVCC_ARCH=compute_120 \
#     cargo clippy --locked -p uor-r4-discrete --all-targets --no-deps \
#     --features cuda,qualification,count-oracle,home-release-dev -- -D warnings
#
# -ptx lists the kernels declared in the given CUDA source with empty bodies, so
# build.rs still checks its entry inventories against the real sources. -cubin
# writes a bare ELF magic followed by text: no driver can load it.
set -euo pipefail

mode='' out='' input=''
while (($#)); do
  case "$1" in
    -ptx | -cubin) mode=$1 ;;
    -o) out=${2:?-o needs a path}; shift ;;
    -*) ;;
    *) input=$1 ;;
  esac
  shift
done
[[ -n "$out" && -f "$input" ]] || { echo 'lint-only nvcc stub: need -o OUT and an input file' >&2; exit 2; }

case "$mode" in
  -ptx)
    {
      echo '// LINT-ONLY STUB: not compiled code'
      sed -nE 's/^extern "C" __global__ void ([A-Za-z0-9_]+)\(.*/.visible .entry \1() { ret; }/p' "$input"
    } > "$out"
    ;;
  -cubin)
    printf '\177ELF LINT-ONLY STUB: not a cubin, holds no code and cannot be loaded by any driver\n' > "$out"
    echo 'lint-only nvcc stub: no resource measurements'
    ;;
  *) echo 'lint-only nvcc stub: only -ptx and -cubin are supported' >&2; exit 2 ;;
esac
