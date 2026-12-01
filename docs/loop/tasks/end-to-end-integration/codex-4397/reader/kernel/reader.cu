#include <stdint.h>

constexpr uint32_t DIM = 512;

extern "C" __global__ void fit_reader(
    const int32_t *calibration, int32_t *prototypes) {
    const uint32_t index = blockIdx.x * blockDim.x + threadIdx.x;
    if (index >= 2 * DIM) return;

    // The input has 32 rows per class, in original-token-ID order.
    const uint32_t category = index / DIM;
    const uint32_t coordinate = index % DIM;
    int32_t sorted[32];
    for (uint32_t row = 0; row < 32; ++row) {
        const int32_t value = calibration[(32 * category + row) * DIM + coordinate];
        uint32_t at = row;
        while (at > 0 && sorted[at - 1] > value) {
            sorted[at] = sorted[at - 1];
            --at;
        }
        sorted[at] = value;
    }
    prototypes[index] = sorted[15];
}

__device__ uint64_t delta(int32_t a, int32_t b) {
    const int64_t d = static_cast<int64_t>(a) - b;
    return d < 0 ? -d : d;
}

__device__ uint16_t pick(uint64_t first, uint64_t second) {
    return first < second ? 677 : second < first ? 924 : 0;
}

extern "C" __global__ void predict_reader(
    const int32_t *challenge, const int32_t *prototypes,
    uint64_t *distances, uint16_t *winners) {
    const uint32_t row = blockIdx.x * blockDim.x + threadIdx.x;
    if (row >= 64) return;

    uint64_t first = 0, second = 0, zero = 0;
    for (uint32_t c = 0; c < DIM; ++c) {
        const int32_t word = challenge[row * DIM + c];
        first += delta(word, prototypes[c]);
        second += delta(word, prototypes[DIM + c]);
        zero += delta(word, 0);
    }

    distances[3 * row] = first;
    distances[3 * row + 1] = second;
    distances[3 * row + 2] = zero;
    winners[3 * row] = pick(first, second);
    winners[3 * row + 1] = pick(second, first);
    // Equal zero prototypes produce equal distances and strict abstention.
    winners[3 * row + 2] = pick(zero, zero);
}
