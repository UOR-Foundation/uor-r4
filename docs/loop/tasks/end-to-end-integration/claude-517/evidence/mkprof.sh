#!/usr/bin/env bash
# usage: mkprof.sh IN.cu OUT.cu [noatomic]
set -euo pipefail
IN=$1; OUT=$2; NA=${3:-}
HDR='#define BFY_PROF 1
#ifdef BFY_PROF
__device__ unsigned long long g_prof[512][16];
#define PROF_MARK(k) do { __syncthreads(); if (threadIdx.x == 0) { long long _n = clock64(); g_prof[blockIdx.x & 511][k] += (unsigned long long)(_n - _pt); _pt = _n; } } while (0)
#endif'
if [ -n "$NA" ]; then HDR="#define BFY_PROF_NOATOMIC 1
$HDR"; fi
N=$(grep -n "attn_hdr\[1\] = (int32_t)attn_bos;" $IN | cut -d: -f1)
{
  printf '%s\n' "$HDR"
  cat $IN
} > $OUT.tmp
sed -i.bak \
 -e 's|^        for (int li = (int)l_hi - 1; li >= (int)l_lo; --li) {|        long long _pt = clock64();\n&|' -e 's|^            uint32_t l = (uint32_t)li;|            uint32_t l = (uint32_t)li; PROF_MARK(9);|' \
 -e 's|^            // 1. Multi-head subspace sparse PKM backward|            PROF_MARK(0);\n&|' \
 -e 's|^            // 2. Shared-`b_in` Bilinear ReGLU FFN backward|            PROF_MARK(1);\n&|' \
 -e 's|^            block_rmsnorm_backward_fast(s_buf6, weights + lo.norm2|            PROF_MARK(2);\n&|' \
 -e 's|^            // Attention backward (claude-485)|            PROF_MARK(3);\n&|' \
 -e 's|^            // 3. Recompute `n1_mix` -> `attn_shared`|            PROF_MARK(4);\n&|' \
 -e 's|^            // Stereographic `S³` quaternion backward:|            PROF_MARK(5);\n&|' \
 -e 's|^            // 4. Shared-`b_in` Rotor/K/V/Q backward|            PROF_MARK(6);\n&|' \
 -e 's|^            // 5. Exact 8-tap causal shift-mix backward|            PROF_MARK(7);\n&|' \
 -e 's|^            block_rmsnorm_backward_fast(s_x, weights + lo.norm1|            PROF_MARK(8);\n&|' \
 -e 's|^        if (!run_embed) {$|        PROF_MARK(9);\n&|' \
 $OUT.tmp
rm -f $OUT.tmp.bak
mv $OUT.tmp $OUT
# print from block 0 at kernel end (after the attn_hdr block)
M=$(grep -n "attn_hdr\[1\] = (int32_t)attn_bos;" $OUT | cut -d: -f1)
sed -i.bak "$((M+1))a\\
#ifdef BFY_PROF\\
    if (blockIdx.x == 0 \&\& threadIdx.x == 0) { printf(\"PROF %llu %llu %llu %llu %llu %llu %llu %llu %llu %llu\\\\n\", g_prof[0][0], g_prof[0][1], g_prof[0][2], g_prof[0][3], g_prof[0][4], g_prof[0][5], g_prof[0][6], g_prof[0][7], g_prof[0][8], g_prof[0][9]); }\\
#endif" $OUT
rm -f $OUT.bak
if [ -n "$NA" ]; then
  sed -i.bak 's|^        atomicAdd((unsigned long long\*)addr, (unsigned long long)delta);|        *(unsigned long long*)addr = (unsigned long long)delta;|' $OUT; rm -f $OUT.bak
fi
