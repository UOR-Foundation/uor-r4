#pragma once
#include <stdint.h>

#ifdef __CUDACC__
#define UOR_PAIR_DEVICE __device__
#else
#define UOR_PAIR_DEVICE
#endif

namespace uor_paired_opening {
constexpr int32_t clamp = 1 << 22;
constexpr uint32_t row_words = 8;
constexpr uint32_t trace_words = 8;

enum RowWord {
    row_index, row_epoch, row_opening, row_token, row_own_group, row_partner_group,
    row_expected_own, row_expected_partner,
};
enum TraceWord {
    visits, status, score_own, score_partner, reciprocal_gap, derivative, clipped, label_index,
};
enum Status {
    accepted = 1,
    wrong_shape = -1,
    wrong_identity = -2,
    wrong_scores = -3,
    duplicate_visit = -4,
};

UOR_PAIR_DEVICE inline int32_t bounded(int64_t word) {
    return word < -clamp ? -clamp : word > clamp ? clamp : static_cast<int32_t>(word);
}

UOR_PAIR_DEVICE inline bool valid_expected(const int64_t* row) {
    return row[row_expected_own] == bounded(row[row_expected_own]) &&
        row[row_expected_partner] == bounded(row[row_expected_partner]);
}

// Called on the masked supervised opening by thread zero, after the legacy
// strongest-rival term. The host must validate both traces before AdamW.
UOR_PAIR_DEVICE inline void apply(
    const int64_t* rows, uint32_t index, uint32_t epoch, uint32_t opening,
    uint32_t token, uint32_t own_group, uint64_t eligible, int32_t margin,
    int32_t gain, const int32_t* scores, int32_t* gradients, int64_t* trace
) {
    if (++trace[visits] != 1) {
        trace[status] = duplicate_visit;
        return;
    }
    trace[label_index] = opening;
    const auto* own = rows + index * row_words;
    const auto* partner = rows + (1U - index) * row_words;
    const int64_t opposite = own[row_partner_group];
    if (epoch == 0 || opening == 0 || token < 2 || own_group >= 64 ||
        opposite < 0 || opposite >= 64 || opposite == own_group ||
        own[row_index] != index || partner[row_index] != 1U - index ||
        own[row_epoch] != epoch || partner[row_epoch] != epoch ||
        own[row_opening] != opening || own[row_token] != token ||
        own[row_own_group] != own_group || partner[row_own_group] != opposite ||
        partner[row_partner_group] != own_group ||
        ((eligible >> own_group) & 1U) == 0 || ((eligible >> opposite) & 1U) == 0 ||
        margin < 1 || gain < 0 || gain > clamp ||
        !valid_expected(own) || !valid_expected(partner)) {
        trace[status] = wrong_identity;
        return;
    }

    trace[score_own] = scores[own_group];
    trace[score_partner] = scores[opposite];
    if (trace[score_own] != own[row_expected_own] ||
        trace[score_partner] != own[row_expected_partner]) {
        trace[status] = wrong_scores;
        return;
    }

    const int64_t gap = own[row_expected_own] - own[row_expected_partner] +
        partner[row_expected_own] - partner[row_expected_partner];
    trace[reciprocal_gap] = gap;
    trace[status] = accepted;
    if (gap >= margin || gain == 0) {
        return;
    }

    trace[derivative] = gain;
    const int64_t own_sum = static_cast<int64_t>(gradients[own_group]) - gain;
    const int64_t opposite_sum = static_cast<int64_t>(gradients[opposite]) + gain;
    gradients[own_group] = bounded(own_sum);
    gradients[opposite] = bounded(opposite_sum);
    trace[clipped] = (gradients[own_group] != own_sum) + (gradients[opposite] != opposite_sum);
}
}  // namespace uor_paired_opening

#undef UOR_PAIR_DEVICE
