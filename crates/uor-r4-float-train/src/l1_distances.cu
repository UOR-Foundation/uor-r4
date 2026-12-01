// Fused negative-mean-L1 distances for rival selection:
//
//     out[row][v] = -mean_d |q[row][d] - table[v][d]|
//
// The selection path only needs these scores to *choose* rivals; it never backpropagates through
// them, so this is a plain forward kernel with no gradient (like the exact rival selector).
//
// Layout matters more than arithmetic here: the computation is ~19 M element operations but the
// table is 8192 x 384 floats, and a naive kernel reads the whole table once per query row. One
// block owns a tile of table rows and every query row, caching its slice of the table row in
// registers, so the table is read once per tile instead of once per (row, tile) pair.
//
// `nthreads * L1_REG` must be at least `width`; the Rust side checks that (128 * 8 = 1024).

typedef unsigned int uint;

#define L1_TILE 64
#define L1_REG 8

extern "C" __global__ void l1_distances(
    const float* q,
    const float* table,
    float* out,
    uint rows,
    uint vocab,
    uint width
) {
    __shared__ float red[256];
    const uint tid = threadIdx.x;
    const uint nthreads = blockDim.x;
    const uint v0 = blockIdx.x * L1_TILE;
    const uint v1 = min(v0 + L1_TILE, vocab);
    for (uint v = v0; v < v1; ++v) {
        const float* row = table + (size_t)v * width;
        // This thread's slice of the table row, read once and reused for every query row.
        float cached[L1_REG];
        uint slot = 0;
        for (uint d = tid; d < width && slot < L1_REG; d += nthreads, ++slot) {
            cached[slot] = row[d];
        }
        for (uint r = 0; r < rows; ++r) {
            const float* qr = q + (size_t)r * width;
            float acc = 0.0f;
            uint j = 0;
            for (uint d = tid; d < width && j < L1_REG; d += nthreads, ++j) {
                acc += fabsf(qr[d] - cached[j]);
            }
            red[tid] = acc;
            __syncthreads();
            for (uint s = nthreads / 2; s > 0; s >>= 1) {
                if (tid < s) {
                    red[tid] += red[tid + s];
                }
                __syncthreads();
            }
            if (tid == 0) {
                out[(size_t)r * vocab + v] = -red[0] / (float)width;
            }
            __syncthreads();
        }
    }
}
