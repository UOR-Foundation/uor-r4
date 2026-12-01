// One exact L1 distance per original candidate in the stock folded space.
// Input is the two unmodified native_q31_read_address outputs. Their last
// query and every earlier key come from the same causal read window.
using Signed = long long;
using Unsigned = unsigned long long;
constexpr unsigned AddressWords = 16;

extern "C" __global__ void source_rank_l1(
    const Signed* queries,
    const Signed* keys,
    unsigned candidates,
    Unsigned* distances
) {
    const unsigned item = blockIdx.x * blockDim.x + threadIdx.x;
    if (item >= candidates) return;
    const Signed* query = queries + (Unsigned)candidates * AddressWords;
    const Signed* key = keys + (Unsigned)item * AddressWords;
    Unsigned total = 0;
    for (unsigned lane = 0; lane < AddressWords; ++lane) {
        const Signed q = query[lane];
        const Signed k = key[lane];
        total += q >= k ? (Unsigned)(q - k) : (Unsigned)(k - q);
    }
    distances[item] = total;
}
