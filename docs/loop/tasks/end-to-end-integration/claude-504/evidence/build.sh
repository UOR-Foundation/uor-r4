#!/usr/bin/env bash
# claude-504 E10 builds on vast-64296771: A = main f933fa1a, B = this unit, C = B minus the
# post-AdamW refresh (negative arm), R = B with BFY_GIVENS_TABLE_RANGE_CHECK (provenance trap).
set -uo pipefail
export PATH=$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH UOR_NVCC_ARCH=compute_89
C=/workspace/c504; S=$C/build.status; echo "start $(date -u +%FT%TZ) nvcc=$(nvcc --version | tail -1)" > $S
K=docs/loop/tasks/end-to-end-integration/claude-485/butterfly-v4
b() { local A=$1; ( cd $C/src$A/$K && cargo build --release --features cuda --bin butterfly-v4 ) > $C/build$A.log 2>&1
  echo "build$A exit $? $(date -u +%FT%TZ)" >> $S; cp $C/src$A/$K/target/release/butterfly-v4 $C/bin$A && sha256sum $C/bin$A >> $S; }
pt() { nvcc -arch=sm_89 -O3 -cubin -Xptxas -v -x cu $C/src$1/$K/src/butterfly_kernels_v4.cu -o $C/k$1.cubin 2>&1 | grep -A2 "entry function .bfy_v4_" > $C/ptxas$1.txt; }
b A; b B
cp -a $C/srcB $C/srcC; cp -a $C/srcB $C/srcR
F=$C/srcC/$K/src/cuda_backend.rs; before=$(grep -c "^            self.refresh_givens_table()?;$" $F)
sed -i '/^            self.refresh_givens_table()?;$/d' $F; echo "C: refresh lines removed $before -> $(grep -c '^            self.refresh_givens_table()?;$' $F)" >> $S
sed -i '1i #define BFY_GIVENS_TABLE_RANGE_CHECK 1' $C/srcR/$K/src/butterfly_kernels_v4.cu; echo "R: $(head -1 $C/srcR/$K/src/butterfly_kernels_v4.cu)" >> $S
b C; b R; pt A; pt B
echo "done $(date -u +%FT%TZ)" >> $S
