#include <stdint.h>

namespace {
constexpr uint32_t BANKS = 8;
constexpr uint32_t SLOTS = 4096;
constexpr uint32_t CANDIDATE_WORDS = BANKS + 3;
constexpr uint32_t ELECTION_WORDS = 7;
constexpr uint32_t FIT_WORDS = ELECTION_WORDS + 5 + 2 * BANKS;
constexpr uint16_t INACTIVE = UINT16_MAX;

struct Ranked {
    uint32_t best_index;
    uint32_t top_ties;
    int32_t best_score;
};

__device__ int32_t score_candidate(const uint16_t* candidate, const int16_t* weights) {
    int32_t score = 0;
    #pragma unroll
    for (uint32_t bank = 0; bank < BANKS; ++bank) {
        const uint16_t slot = candidate[bank];
        if (slot != INACTIVE) {
            score += weights[bank * SLOTS + slot];
        }
    }
    return score;
}

__device__ Ranked rank_scores(const int32_t* scores, uint32_t count) {
    Ranked ranked = {0, 1, scores[0]};
    for (uint32_t index = 1; index < count; ++index) {
        const int32_t score = scores[index];
        if (score > ranked.best_score) {
            ranked = {index, 1, score};
        } else if (score == ranked.best_score) {
            ++ranked.top_ties;
        }
    }
    return ranked;
}

__device__ void write_election(const uint16_t* candidates, uint32_t count,
                               const int32_t* scores, int32_t* out) {
    const Ranked ranked = rank_scores(scores, count);
    const bool decisive = ranked.best_score > 0 && ranked.top_ties == 1;
    const uint16_t* address = candidates + ranked.best_index * CANDIDATE_WORDS + BANKS;
    out[0] = ranked.best_score;
    out[1] = ranked.top_ties;
    out[2] = ranked.best_index;
    out[3] = decisive ? (ranked.best_index + 1 == count ? 2 : 1) : 0;
    out[4] = address[0];
    out[5] = address[1];
    out[6] = address[2];
}

__device__ void fit_step(const uint16_t* candidates, uint32_t count, uint32_t gold_index,
                         const int32_t* scores, int16_t* weights, int32_t* out) {
    uint32_t rival_index = gold_index == 0 ? 1 : 0;
    for (uint32_t index = rival_index + 1; index < count; ++index) {
        if (index != gold_index && scores[index] > scores[rival_index]) {
            rival_index = index;
        }
    }
    const int32_t gold_score = scores[gold_index];
    const int32_t rival_score = scores[rival_index];
    const bool contrast = gold_score <= rival_score;
    const bool floor_only = !contrast && gold_score <= 0;
    out[0] = gold_score;
    out[1] = rival_score;
    out[2] = rival_index;
    out[3] = contrast || floor_only;
    out[4] = contrast ? 1 : (floor_only ? 2 : 0);

    const uint16_t* gold = candidates + gold_index * CANDIDATE_WORDS;
    const uint16_t* rival = candidates + rival_index * CANDIDATE_WORDS;
    #pragma unroll
    for (uint32_t bank = 0; bank < BANKS; ++bank) {
        int16_t* weights_bank = weights + bank * SLOTS;
        const uint16_t gold_slot = gold[bank];
        const uint16_t rival_slot = rival[bank];
        if (floor_only || (contrast && gold_slot != rival_slot)) {
            if (gold_slot != INACTIVE && weights_bank[gold_slot] < INT16_MAX) {
                ++weights_bank[gold_slot];
            }
            if (contrast && rival_slot != INACTIVE && weights_bank[rival_slot] > INT16_MIN) {
                --weights_bank[rival_slot];
            }
        }
        out[5 + bank] = gold_slot == INACTIVE ? 0 : weights_bank[gold_slot];
        out[5 + BANKS + bank] = rival_slot == INACTIVE ? 0 : weights_bank[rival_slot];
    }
}
}

extern "C" __global__ void source_entry_evaluate(const uint16_t* candidates,
                                                 const uint32_t* rows,
                                                 const int16_t* weights,
                                                 int32_t* all_scores,
                                                 int32_t* elections) {
    const uint32_t row_index = blockIdx.x;
    const uint32_t candidate_offset = rows[2 * row_index];
    const uint32_t count = rows[2 * row_index + 1];
    const uint16_t* row = candidates + candidate_offset * CANDIDATE_WORDS;
    int32_t* scores = all_scores + candidate_offset;
    for (uint32_t index = threadIdx.x; index < count; index += blockDim.x) {
        scores[index] = score_candidate(row + index * CANDIDATE_WORDS, weights);
    }
    __syncthreads();
    if (threadIdx.x == 0) {
        write_election(row, count, scores, elections + row_index * ELECTION_WORDS);
    }
}

extern "C" __global__ void source_entry_fit(const uint16_t* candidates,
                                            const uint32_t* rows,
                                            const uint32_t* events,
                                            uint32_t event_count,
                                            int16_t* weights,
                                            int32_t* all_scores,
                                            int32_t* updates) {
    for (uint32_t event_index = 0; event_index < event_count; ++event_index) {
        const uint32_t* event = events + 3 * event_index;
        const uint32_t* row_bounds = rows + 2 * event[0];
        const uint32_t count = row_bounds[1];
        const uint16_t* row = candidates + row_bounds[0] * CANDIDATE_WORDS;
        int32_t* scores = all_scores + event[2];
        for (uint32_t index = threadIdx.x; index < count; index += blockDim.x) {
            scores[index] = score_candidate(row + index * CANDIDATE_WORDS, weights);
        }
        __syncthreads();
        if (threadIdx.x == 0) {
            int32_t* out = updates + event_index * FIT_WORDS;
            write_election(row, count, scores, out);
            fit_step(row, count, event[1], scores, weights, out + ELECTION_WORDS);
        }
        __syncthreads();
    }
}
