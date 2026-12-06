// claude-518 device test: the all-threads key-gradient update (steps 2 and 3 of the kernel, extracted verbatim from
// butterfly_kernels_v4.cu by run.sh) against (a) a transcription of the old thread-0 loop on the device and (b) a CPU
// reference, element by element, on inputs that SATURATE the 4-entry clamped chain, so the order of the entries matters.
// VAR=0 real text; VAR=1 entry order 3,2,1,0 planted; VAR=2 skip rule dropped planted.
#include "butterfly_kernels_v4.cu"
#include <cstdio>
#include <cstdlib>
#include <vector>

struct Lo { size_t pkm_key_a; size_t pkm_key_b; };

__global__ void old_ref_kernel(const int16_t* weights, int64_t* grads, const int32_t* b1in, int32_t* b2io, const int32_t* raw,
                               const int64_t* dsc, const uint32_t* suba, const uint32_t* subb, uint32_t pkm_key_dim,
                               uint32_t h_off, size_t k_base, Lo lo) {
    if (threadIdx.x != 0) return;
    const int32_t* s_buf1 = b1in; int32_t* s_buf2 = b2io;
    for (uint32_t idx = 0U; idx < (uint32_t)PKM_TOP_K; ++idx) {
        if (raw[idx] <= 0) continue;
        int64_t d_sc = dsc[idx];
        size_t ka_base = lo.pkm_key_a + k_base + (size_t)suba[idx] * pkm_key_dim;
        size_t kb_base = lo.pkm_key_b + k_base + (size_t)subb[idx] * pkm_key_dim;
        for (uint32_t j = 0U; j < pkm_key_dim; ++j) {
            atomic_add_i64(&grads[ka_base + j], (d_sc * (int64_t)s_buf1[h_off + j] + Q15_HALF) >> Q15_SHIFT);
            atomic_add_i64(&grads[kb_base + j], (d_sc * (int64_t)s_buf1[h_off + pkm_key_dim + j] + Q15_HALF) >> Q15_SHIFT);
            s_buf2[h_off + j] = clamp_act(s_buf2[h_off + j] + round_shift_q15(d_sc * (int64_t)weights[ka_base + j]));
            s_buf2[h_off + pkm_key_dim + j] = clamp_act(s_buf2[h_off + pkm_key_dim + j] + round_shift_q15(d_sc * (int64_t)weights[kb_base + j]));
        }
    }
}

__global__ void new_kernel(const int16_t* weights, int64_t* grads, const int32_t* b1in, int32_t* b2io, const int32_t* raw,
                           const int64_t* dsc, const uint32_t* suba, const uint32_t* subb, uint32_t pkm_key_dim,
                           uint32_t h_off, size_t k_base, Lo lo) {
    __shared__ int32_t s_work_pair[2 * MAX_DIM];
    int32_t* s_buf1 = s_work_pair;
    int32_t* s_buf2 = s_work_pair + MAX_DIM;
    __shared__ int32_t s_pkm_raw[PKM_TOP_K];
    __shared__ int64_t s_pkm_dsc[PKM_TOP_K];
    __shared__ uint32_t s_pkm_sub_a[PKM_TOP_K];
    __shared__ uint32_t s_pkm_sub_b[PKM_TOP_K];
    const uint32_t tid = threadIdx.x, bdim = blockDim.x;
    for (uint32_t i = tid; i < (uint32_t)MAX_DIM; i += bdim) { s_buf1[i] = b1in[i]; s_buf2[i] = b2io[i]; }
    if (tid < (uint32_t)PKM_TOP_K) { s_pkm_raw[tid] = raw[tid]; s_pkm_dsc[tid] = dsc[tid]; s_pkm_sub_a[tid] = suba[tid]; s_pkm_sub_b[tid] = subb[tid]; }
    __syncthreads();
    {  // the included text starts inside the kernel block and ends with its closing brace
#include STEP_INC
    __syncthreads();
    for (uint32_t i = tid; i < (uint32_t)MAX_DIM; i += bdim) b2io[i] = s_buf2[i];
}

static uint64_t rs = 88172645463325252ULL;
static uint64_t rnd() { rs ^= rs << 13; rs ^= rs >> 7; rs ^= rs << 17; return rs; }
static int64_t rnd_range(int64_t m) { return (int64_t)(rnd() % (uint64_t)(2 * m + 1)) - m; }
static int32_t cpu_clamp(int64_t x) { return x < -ACT_CLAMP ? -ACT_CLAMP : (x > ACT_CLAMP ? ACT_CLAMP : (int32_t)x); }
static int32_t cpu_rs15(int64_t p) { return cpu_clamp((p + Q15_HALF) >> Q15_SHIFT); }

int main(int argc, char** argv) {
    int var = argc > 1 ? atoi(argv[1]) : 0;
    const uint32_t kds[] = {32, 64, 5};
    const uint32_t bds[] = {256, 64, 33};
    long total_bad_buf2 = 0, total_bad_grads = 0, total_rev_differs = 0, total_elems = 0, total_old_bad = 0;
    int cases = 0;
    for (uint32_t kd : kds) for (uint32_t bd : bds) for (int rep = 0; rep < 8; ++rep) {
        const uint32_t h_off = (rep & 1) ? kd * 2 : 0;           // second head slot on odd reps (h_off + 2*kd <= MAX_DIM)
        const size_t k_base = 7;
        const uint32_t rows = 6;                                  // sub-key rows per half
        Lo lo; lo.pkm_key_a = 11; lo.pkm_key_b = lo.pkm_key_a + k_base + rows * kd + 13;
        const size_t wlen = lo.pkm_key_b + k_base + rows * kd + 5;
        std::vector<int16_t> w(wlen); std::vector<int64_t> g0(wlen, 0), g1(wlen, 0);
        const int64_t scales[] = {1LL << 4, 1LL << 8, 1LL << 11, 1LL << 13, 32767};
        for (auto& x : w) x = (int16_t)rnd_range(scales[rnd() % 5]);
        std::vector<int32_t> b1(MAX_DIM, 0), b2(MAX_DIM, 0);
        for (auto& x : b1) x = (int32_t)rnd_range(ACT_CLAMP);
        for (auto& x : b2) x = (int32_t)(((rnd() & 1) ? 1 : -1) * (ACT_CLAMP - (int64_t)(rnd() % 40000)));  // near the clamp
        int32_t raw[4]; int64_t dsc[4]; uint32_t sa[4], sb[4];
        for (int i = 0; i < 4; ++i) {
            raw[i] = (rnd() % 4 == 0) ? (int32_t)(-(int64_t)(rnd() % 9)) : (int32_t)(1 + rnd() % 1000);   // some skipped (<= 0)
            dsc[i] = rnd_range(ACT_CLAMP);
            sa[i] = (uint32_t)(rnd() % rows); sb[i] = (uint32_t)(rnd() % rows);
        }
        // CPU reference (forward order), and CPU reversed-order chain to show the inputs discriminate.
        std::vector<int32_t> c2 = b2, c2rev = b2; std::vector<int64_t> cg(wlen, 0);
        for (uint32_t r = 0; r < 2 * kd; ++r) {
            bool kb = r >= kd; uint32_t j = kb ? r - kd : r;
            for (int pass = 0; pass < 2; ++pass) {
                int32_t acc = b2[h_off + r];
                for (int ii = 0; ii < 4; ++ii) {
                    int idx = pass ? 3 - ii : ii;
                    if (raw[idx] <= 0) continue;
                    size_t base = kb ? lo.pkm_key_b + k_base + (size_t)sb[idx] * kd : lo.pkm_key_a + k_base + (size_t)sa[idx] * kd;
                    acc = cpu_clamp((int64_t)acc + cpu_rs15(dsc[idx] * (int64_t)w[base + j]));
                }
                (pass ? c2rev : c2)[h_off + r] = acc;
            }
            total_rev_differs += (c2[h_off + r] != c2rev[h_off + r]);
        }
        for (int idx = 0; idx < 4; ++idx) {
            if (raw[idx] <= 0) continue;
            for (uint32_t j = 0; j < kd; ++j) {
                cg[lo.pkm_key_a + k_base + (size_t)sa[idx] * kd + j] += (dsc[idx] * (int64_t)b1[h_off + j] + Q15_HALF) >> Q15_SHIFT;
                cg[lo.pkm_key_b + k_base + (size_t)sb[idx] * kd + j] += (dsc[idx] * (int64_t)b1[h_off + kd + j] + Q15_HALF) >> Q15_SHIFT;
            }
        }
        total_elems += 2 * kd;
        // device
        int16_t *dw; int32_t *db1, *db2o, *db2n, *draw; int64_t *dg_o, *dg_n, *ddsc; uint32_t *dsa, *dsb;
        cudaMalloc(&dw, wlen * 2); cudaMalloc(&dg_o, wlen * 8); cudaMalloc(&dg_n, wlen * 8); cudaMalloc(&db1, MAX_DIM * 4);
        cudaMalloc(&db2o, MAX_DIM * 4); cudaMalloc(&db2n, MAX_DIM * 4); cudaMalloc(&draw, 16); cudaMalloc(&ddsc, 32);
        cudaMalloc(&dsa, 16); cudaMalloc(&dsb, 16);
        cudaMemcpy(dw, w.data(), wlen * 2, cudaMemcpyHostToDevice); cudaMemset(dg_o, 0, wlen * 8); cudaMemset(dg_n, 0, wlen * 8);
        cudaMemcpy(db1, b1.data(), MAX_DIM * 4, cudaMemcpyHostToDevice); cudaMemcpy(db2o, b2.data(), MAX_DIM * 4, cudaMemcpyHostToDevice);
        cudaMemcpy(db2n, b2.data(), MAX_DIM * 4, cudaMemcpyHostToDevice); cudaMemcpy(draw, raw, 16, cudaMemcpyHostToDevice);
        cudaMemcpy(ddsc, dsc, 32, cudaMemcpyHostToDevice); cudaMemcpy(dsa, sa, 16, cudaMemcpyHostToDevice); cudaMemcpy(dsb, sb, 16, cudaMemcpyHostToDevice);
        old_ref_kernel<<<1, 32>>>(dw, dg_o, db1, db2o, draw, ddsc, dsa, dsb, kd, h_off, k_base, lo);
        new_kernel<<<1, bd>>>(dw, dg_n, db1, db2n, draw, ddsc, dsa, dsb, kd, h_off, k_base, lo);
        cudaError_t e = cudaDeviceSynchronize();
        if (e != cudaSuccess) { printf("CUDA ERROR %s\n", cudaGetErrorString(e)); return 3; }
        std::vector<int32_t> n2(MAX_DIM), o2(MAX_DIM); std::vector<int64_t> ng(wlen), og(wlen);
        cudaMemcpy(n2.data(), db2n, MAX_DIM * 4, cudaMemcpyDeviceToHost); cudaMemcpy(o2.data(), db2o, MAX_DIM * 4, cudaMemcpyDeviceToHost);
        cudaMemcpy(ng.data(), dg_n, wlen * 8, cudaMemcpyDeviceToHost); cudaMemcpy(og.data(), dg_o, wlen * 8, cudaMemcpyDeviceToHost);
        for (uint32_t r = 0; r < 2 * kd; ++r) {
            total_bad_buf2 += (n2[h_off + r] != c2[h_off + r]);
            total_old_bad += (o2[h_off + r] != c2[h_off + r]);
        }
        for (size_t i = 0; i < wlen; ++i) { total_bad_grads += (ng[i] != cg[i]); total_old_bad += (og[i] != cg[i]); }
        // buffers outside the head's slot must be untouched
        for (uint32_t i = 0; i < (uint32_t)MAX_DIM; ++i) if (i < h_off || i >= h_off + 2 * kd) total_bad_buf2 += (n2[i] != b2[i]);
        cudaFree(dw); cudaFree(dg_o); cudaFree(dg_n); cudaFree(db1); cudaFree(db2o); cudaFree(db2n); cudaFree(draw); cudaFree(ddsc); cudaFree(dsa); cudaFree(dsb);
        ++cases;
    }
    printf("VAR=%d cases=%d elements=%ld mismatch_s_buf2=%ld mismatch_grads=%ld old_loop_vs_cpu_mismatch=%ld cpu_forward_vs_reversed_differ=%ld\n",
           var, cases, total_elems, total_bad_buf2, total_bad_grads, total_old_bad, total_rev_differs);
    return (total_bad_buf2 || total_bad_grads) ? 1 : 0;
}
