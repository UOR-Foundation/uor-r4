// AOT mirror of uor_r4_integer::role_action::window_pair.
#pragma once

#include <stdint.h>

namespace window_pair {
constexpr uint32_t ABSENT = UINT32_MAX;
constexpr uint32_t GAP = 4, MAX_CANDIDATES = 32, LIMIT = 128;
enum Mode : uint32_t { ORDERED, PERMUTED, SWAPPED };

struct Feature { int16_t words[32]; };
struct Pair { Feature first, second; };
struct Prototype { Pair pair; uint32_t target, votes; };
struct Bank { Prototype points[2]; };
struct Score {
    uint32_t target, distance, slot, votes;
    uint32_t distances[2], slots[2];
};
static_assert(sizeof(Prototype) == 136);
static_assert(sizeof(Bank) == 272);
static_assert(sizeof(Score) == 32);

__host__ __device__ uint32_t candidate_starts(uint32_t length) {
    const uint32_t bounded = length < LIMIT ? length : LIMIT;
    return bounded > GAP ? bounded - GAP : 0;
}

__host__ __device__ uint32_t candidate_count(uint32_t length) {
    const uint32_t starts = candidate_starts(length);
    return starts < MAX_CANDIDATES ? starts : MAX_CANDIDATES;
}

__host__ __device__ uint32_t candidate_slot(uint32_t length, uint32_t index) {
    const uint32_t starts = candidate_starts(length);
    // Below the cap, count equals starts. Above it, the divisor is fixed.
    return starts <= MAX_CANDIDATES ? index : index * starts / MAX_CANDIDATES;
}

__device__ bool follows(const Feature &a, const Feature &b) {
    for (uint32_t i = 0; i < 32; ++i) {
        if (a.words[i] != b.words[i]) return a.words[i] > b.words[i];
    }
    return false;
}

__device__ uint32_t l1(const Feature &a, const Feature &b) {
    uint32_t sum = 0;
    for (uint32_t i = 0; i < 32; ++i) {
        const int32_t delta = static_cast<int32_t>(a.words[i]) - b.words[i];
        sum += delta < 0 ? -delta : delta;
    }
    return sum;
}

__device__ uint32_t distance(const Feature &first, const Feature &second,
                             const Pair &point, Mode mode) {
    const bool query_swap = mode == SWAPPED || (mode == PERMUTED && follows(first, second));
    const bool point_swap = mode == PERMUTED && follows(point.first, point.second);
    return l1(query_swap ? second : first, point_swap ? point.second : point.first) +
           l1(query_swap ? first : second, point_swap ? point.first : point.second);
}

__device__ Score score(const Bank &bank, const Feature *windows, uint32_t length, Mode mode) {
    Score out{ABSENT, ABSENT, ABSENT, 0, {ABSENT, ABSENT}, {ABSENT, ABSENT}};
    for (uint32_t i = 0; i < candidate_count(length); ++i) {
        const uint32_t slot = candidate_slot(length, i);
        for (uint32_t p = 0; p < 2; ++p) {
            const uint32_t d = distance(windows[slot], windows[slot + GAP], bank.points[p].pair, mode);
            if (d < out.distances[p]) {
                out.distances[p] = d;
                out.slots[p] = slot;
            }
        }
    }
    if (out.distances[0] != out.distances[1]) {
        const uint32_t i = out.distances[0] < out.distances[1] ? 0 : 1;
        out.target = bank.points[i].target;
        out.distance = out.distances[i];
        out.slot = out.slots[i];
        out.votes = bank.points[i].votes;
    }
    return out;
}
} // namespace window_pair
