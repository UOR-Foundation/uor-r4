#!/usr/bin/env bash
# claude-507 E12 builds and gates on vast-64285608. A = main + claude-504 (dc509dec), B = this unit,
# N = B with BFY_DIV_FAST_NO_CORRECTION (G5 negative: estimate only).
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_89
C=/workspace/c507; S=$C/build.status; K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4
echo "start $(date -u +%FT%TZ) nvcc=$(nvcc --version | tail -1)" > $S
rm -rf $C/srcN; cp -a $C/srcB $C/srcN
sed -i '1i #define BFY_DIV_FAST_NO_CORRECTION 1' $C/srcN/$K/src/butterfly_kernels_v4.cu; echo "N: $(head -1 $C/srcN/$K/src/butterfly_kernels_v4.cu)" >> $S
b() { ( cd $C/src$1/$K && CARGO_TARGET_DIR=$C/target$1 cargo build --release --features cuda --bin butterfly-v4 ) > $C/build$1.log 2>&1
  echo "build$1 exit $? $(date -u +%FT%TZ)" >> $S; cp $C/target$1/release/butterfly-v4 $C/bin$1 && sha256sum $C/bin$1 >> $S; }
b B; b N; b A
cd $C && nvcc -arch=sm_89 -O3 -cubin -Xptxas -v -x cu srcB/$K/src/butterfly_kernels_v4.cu -o kB.cubin 2>&1 | grep -A2 "entry function .bfy_v4_batch_fwd_bwd_kernel\|entry function .bfy_v4_div" > ptxasB.txt
nvcc -arch=sm_89 -O3 -ptx -x cu srcB/$K/src/butterfly_kernels_v4.cu -o kB.ptx && cuobjdump -sass kB.cubin > kB.sass && cuobjdump -res-usage kB.cubin > kB.res
./binB ptx-scan --ptx kB.ptx --sass kB.sass --res kB.res --out ptxscanB.json > ptxscanB.log 2>&1; echo "G6 ptx-scan rc=$? $(grep -o '"pass": [a-z]*' ptxscanB.json | head -1)" >> $S
./binB div-fast-check > G123B.log 2>&1; echo "G1-3 B rc=$? $(tr '\n' '|' < G123B.log)" >> $S
./binN div-fast-check > G5N.log 2>&1; echo "G5 N rc=$? $(tr '\n' '|' < G5N.log)" >> $S
./binB givens-table-check >> $S 2>&1
echo "done $(date -u +%FT%TZ)" >> $S
