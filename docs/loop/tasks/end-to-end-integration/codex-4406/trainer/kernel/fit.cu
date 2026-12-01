#include <stdint.h>

using i64 = long long;
constexpr int width = 64;
constexpr int threads = 128;
constexpr int margin = 8;
constexpr int max_scale = 64;
constexpr int record_words = 14;

__device__ int score_q15(i64 raw, int shift, int clamp) {
    int rounded = int((raw + (1LL << (shift - 1))) >> shift);
    return max(-clamp, min(clamp, rounded));
}

__device__ i64 sum_block(i64 value, i64* shared) {
    int lane = threadIdx.x;
    shared[lane] = value;
    __syncthreads();
    for (int stride = threads / 2; stride > 0; stride /= 2) {
        if (lane < stride) shared[lane] += shared[lane + stride];
        __syncthreads();
    }
    i64 result = shared[0];
    __syncthreads();
    return result;
}

extern "C" __global__ void score_candidates(
    const int16_t* rows, const int* features, const int* bases,
    i64* dots, int dim, int sample
) {
    __shared__ i64 sums[threads];
    const int16_t* row = rows + (bases[sample] + blockIdx.x) * dim;
    const int* h = features + sample * dim;
    i64 raw = 0;
    for (int d = threadIdx.x; d < dim; d += threads) raw += i64(h[d]) * row[d];
    raw = sum_block(raw, sums);
    if (threadIdx.x == 0) dots[blockIdx.x] = raw;
}

extern "C" __global__ void fit_target(
    int16_t* rows, const int* features, const int* bases,
    const int* targets, const int* eligibility, const int* peak,
    const i64* raw, i64* online_dots, i64* records,
    int dim, int shift, int clamp, int sample, int offset
) {
    __shared__ i64 sums[threads];
    __shared__ int rival, rank, ties, scale;
    const int lane = threadIdx.x;
    const int base = bases[sample];
    const int target = targets[sample];
    if (lane < width) online_dots[sample * width + lane] = raw[lane];
    const int target_score = score_q15(raw[target], shift, clamp);
    const int* h = features + sample * dim;
    const int h_peak = peak[sample];
    if (lane == 0) {
        rival = -1;
        rank = 1;
        ties = 0;
        for (int j = 0; j < width; ++j) {
            if (j == target || !eligibility[sample * width + j]) continue;
            int score = score_q15(raw[j], shift, clamp);
            rank += score > target_score;
            ties += score == target_score;
            if (rival < 0 || score > score_q15(raw[rival], shift, clamp)) rival = j;
        }
    }
    __syncthreads();
    i64* record = records + offset * record_words;
    const int rival_score = score_q15(raw[rival], shift, clamp);
    const int deficit = margin - (target_score - rival_score);
    i64 norm = 0;
    if (deficit > 0 && h_peak > 0) {
        for (int d = lane; d < dim; d += threads) norm += i64(h[d]) * h[d];
    }
    norm = sum_block(norm, sums);
    if (lane == 0) {
        // Ceil the ideal step based on raw dot movement, then round each
        // coordinate independently and measure the exact predicted movement.
        i64 wanted = i64(deficit) * (1LL << shift);
        i64 denominator = 2 * norm;
        scale = 0;
        if (norm) {
            i64 cap_movement = (denominator * max_scale) / h_peak;
            scale = wanted >= cap_movement ? max_scale
                : int((wanted * h_peak + denominator - 1) / denominator);
        }
    }
    __syncthreads();

    int16_t* positive = rows + (base + target) * dim;
    int16_t* negative = rows + (base + rival) * dim;
    i64 predicted = 0, realized = 0, clipped = 0, changed = 0;
    if (scale > 0) {
        for (int d = lane; d < dim; d += threads) {
            int coordinate = h[d];
            int magnitude = (scale * abs(coordinate) + h_peak / 2) / h_peak;
            int capacity = coordinate >= 0
                ? min(32767 - positive[d], negative[d] + 32767)
                : min(positive[d] + 32767, 32767 - negative[d]);
            int bounded = min(magnitude, capacity);
            int delta = coordinate >= 0 ? bounded : -bounded;
            predicted += i64(abs(coordinate)) * magnitude;
            realized += i64(coordinate) * delta;
            clipped += magnitude != bounded;
            changed += bounded != 0;
            positive[d] += delta;
            negative[d] -= delta;
        }
    }
    predicted = sum_block(predicted, sums);
    realized = sum_block(realized, sums);
    clipped = sum_block(clipped, sums);
    changed = sum_block(changed, sums);
    if (lane == 0) {
        record[0] = base + target;
        record[1] = base + rival;
        record[2] = rank;
        record[3] = ties;
        record[4] = target_score;
        record[5] = rival_score;
        record[6] = raw[target];
        record[7] = raw[rival];
        record[8] = scale;
        record[9] = predicted;
        record[10] = realized;
        record[11] = clipped;
        record[12] = changed;
        record[13] = score_q15(raw[target] + realized, shift, clamp)
            - score_q15(raw[rival] - realized, shift, clamp);
    }
}
