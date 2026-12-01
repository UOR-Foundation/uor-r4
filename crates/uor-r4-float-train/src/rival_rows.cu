// Gathering a row of the writer table by index, and adding a gradient back onto it.
//
// Candle's `index_select`/`index_add` are fine as *primitives* but their CUDA kernels are shaped for
// small `left_size`: the element loop is `left_size * right_size` threads, each walking every id in
// a serial loop, so gathering `rows * k` table rows costs a threaded walk over that many ids. At
// k=256 that measured 233 ms of backward for 6 rows x 384 columns, 18x the forward.
//
// Here one block owns one gathered row and its threads sweep the row coalesced, so the cost is
// O(n * width) with full parallelism. `scatter_add_rows` is the exact adjoint (atomic because two
// batch rows may gather the same table row).

typedef unsigned int uint;

extern "C" __global__ void gather_rows(
    const float* __restrict__ table,
    const uint* __restrict__ ids,
    float* __restrict__ out,
    uint n,
    uint width
) {
    const uint i = blockIdx.x;
    if (i >= n) {
        return;
    }
    const float* src = table + (size_t)ids[i] * width;
    float* dst = out + (size_t)i * width;
    for (uint d = threadIdx.x; d < width; d += blockDim.x) {
        dst[d] = src[d];
    }
}

extern "C" __global__ void scatter_add_rows(
    const uint* __restrict__ ids,
    const float* __restrict__ grad,
    float* __restrict__ out,
    uint n,
    uint width
) {
    const uint i = blockIdx.x;
    if (i >= n) {
        return;
    }
    const float* src = grad + (size_t)i * width;
    float* dst = out + (size_t)ids[i] * width;
    for (uint d = threadIdx.x; d < width; d += blockDim.x) {
        atomicAdd(dst + d, src[d]);
    }
}
