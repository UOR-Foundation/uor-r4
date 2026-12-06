#!/usr/bin/env bash
# claude-518 device test runner. usage: run.sh KERNEL.cu [WORKDIR]   (needs nvcc and one CUDA GPU, sm_89 by default; ARCH=120 etc. to change)
# Extracts the real step 2 and 3 text from the kernel, builds three binaries (real text, entry order reversed, skip rule dropped),
# and requires: real = 0 mismatches against the CPU reference and the old thread-0 loop, both planted defects > 0 mismatches,
# and the inputs really saturate (CPU forward chain differs from CPU reversed chain in at least one element).
set -uo pipefail
export PATH=/usr/local/cuda/bin:$PATH
K=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); W=${2:-./clamp_test_work}; T=$(cd "$(dirname "$0")" && pwd)/clamp_chain_test.cu
mkdir -p "$W" && cd "$W"
awk '/const uint32_t kd2 = 2U \* pkm_key_dim;/ {on=1} on && /^ *__syncthreads\(\);/ {exit} on {print}' "$K" > step23.inc
grep -q "Step 2" step23.inc && grep -q "Step 3" step23.inc && grep -q "s_pkm_dsc\[idx\]" step23.inc || { echo "EXTRACT FAILED"; exit 2; }
cp step23.inc step23.var0.inc
sed -e 's#for (uint32_t idx = 0U; idx < (uint32_t)PKM_TOP_K; ++idx) {#for (uint32_t idx = (uint32_t)PKM_TOP_K; idx-- > 0U;) {#' step23.inc > step23.var1.inc
sed -e '/if (s_pkm_raw\[idx\] <= 0) continue;/d' step23.inc > step23.var2.inc
cmp -s step23.var0.inc step23.var1.inc && { echo "VAR1 EDIT DID NOT CHANGE THE TEXT"; exit 2; }
cmp -s step23.var0.inc step23.var2.inc && { echo "VAR2 EDIT DID NOT CHANGE THE TEXT"; exit 2; }
KD=$(dirname "$K"); RC=0
for V in 0 1 2; do
  nvcc -O1 -std=c++17 -arch=sm_${ARCH:-89} -I"$KD" -I. -DSTEP_INC="\"step23.var$V.inc\"" -o t$V "$T" > build$V.log 2>&1 || { echo "BUILD VAR=$V FAILED"; tail -5 build$V.log; exit 2; }
  ./t$V $V | tee out$V.txt; echo "exit=$?" >> out$V.txt
done
grep -q "exit=0" out0.txt || { echo "FAIL: real text does not match the references"; RC=1; }
grep -q "mismatch_s_buf2=0 mismatch_grads=0 old_loop_vs_cpu_mismatch=0 " out0.txt || { echo "FAIL: real text or old-loop transcription differs from the CPU reference"; RC=1; }
grep -q "exit=1" out1.txt || { echo "FAIL: reversed-order defect not detected"; RC=1; }
grep -q "exit=1" out2.txt || { echo "FAIL: skip-rule defect not detected"; RC=1; }
grep -q "mismatch_s_buf2=0 " out2.txt && { echo "FAIL: skip-rule defect not caught in s_buf2 (step 3)"; RC=1; }
grep -q "cpu_forward_vs_reversed_differ=0$" out0.txt && { echo "FAIL: inputs do not saturate the chain"; RC=1; }
[ $RC -eq 0 ] && echo "DEVTEST PASS" || echo "DEVTEST FAIL"
exit $RC
