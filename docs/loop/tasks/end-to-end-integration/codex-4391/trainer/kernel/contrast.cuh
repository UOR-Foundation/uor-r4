constexpr uint32_t PAIR_STAGE = 1U;
constexpr uint32_t PAIR_BACKWARD = 2U;
constexpr int32_t HALF_OPENING_GAIN_Q15 = OPENING_GAIN_Q15 / 2;

__device__ bool pair_distinguishes_fine(uint32_t own_slot, uint32_t partner_slot) {
    return (own_slot >> 6) == (partner_slot >> 6);
}

__device__ uint32_t pair_head_row(uint32_t slot, bool fine) {
    return fine ? slot & 63U : slot >> 6;
}

__device__ uint32_t pair_weaker_lane(const int32_t* gaps) {
    // A tie assigns the contrast term to lane A (block 0).
    return gaps[0] <= gaps[1] ? 0U : 1U;
}

__device__ uint64_t contrast_or_opening_loss(
    uint32_t phase,
    uint32_t mask,
    const int32_t* scores,
    uint32_t own_slot,
    uint32_t partner_slot,
    uint32_t bos_slot,
    bool fine,
    bool weaker,
    uint32_t stock_loss,
    int32_t stock_param,
    int32_t* gradient
) {
    if (phase != PAIR_BACKWARD || mask != OPENING_MASK ||
        fine != pair_distinguishes_fine(own_slot, partner_slot)) {
        return opening_or_stock_loss(
            mask, scores, own_slot, bos_slot, fine, stock_loss, stock_param, gradient, nullptr
        );
    }

    const uint32_t own = pair_head_row(own_slot, fine);
    const uint32_t partner = pair_head_row(partner_slot, fine);
    const uint32_t excluded = fine && (own_slot >> 6) == (bos_slot >> 6) ? bos_slot & 63U : 64U;
    uint32_t third = 64U;
    for (uint32_t i = 0U; i < HIER_COARSE; ++i) {
        gradient[i] = 0;
        if (i != own && i != partner && i != excluded &&
            (third == 64U || scores[i] > scores[third])) {
            third = i;
        }
    }
    if (own == excluded || partner == excluded || own == partner || third == 64U) {
        return 0ULL;
    }

    const int32_t third_hinge = max(0, OPENING_MARGIN_Q15 + scores[third] - scores[own]);
    const int32_t partner_hinge = weaker ?
        max(0, OPENING_MARGIN_Q15 + scores[partner] - scores[own]) : 0;
    const int32_t third_gain = weaker ? HALF_OPENING_GAIN_Q15 : OPENING_GAIN_Q15;
    gradient[third] = third_hinge > 0 ? third_gain : 0;
    gradient[partner] = partner_hinge > 0 ? HALF_OPENING_GAIN_Q15 : 0;
    gradient[own] = -(gradient[third] + gradient[partner]);
    // A half-unit loss is truncated once after summing the two active terms.
    return weaker ? (uint64_t)(third_hinge + partner_hinge) / 2ULL : (uint64_t)third_hinge;
}

// The witness exposes the production head loss before any weight-gradient
// rounding, accumulation or optimizer operation. One block per case.
extern "C" __global__ void bfy_v4_contrast_witness(
    const int32_t* __restrict__ scores,
    const uint32_t* __restrict__ cases,
    const int32_t* __restrict__ staged_gaps,
    int32_t* __restrict__ gradients,
    uint64_t* __restrict__ losses,
    uint32_t* __restrict__ weaker_lanes
) {
    const uint32_t row = blockIdx.x;
    const uint32_t* spec = cases + 5U * row;
    const uint32_t weaker = pair_weaker_lane(staged_gaps + 2U * row);
    weaker_lanes[row] = weaker;
    for (uint32_t lane = 0U; lane < 2U; ++lane) {
        const uint32_t offset = 2U * row + lane;
        losses[offset] = contrast_or_opening_loss(
            PAIR_BACKWARD, spec[0], scores + 64U * offset, spec[1U + lane],
            spec[2U - lane], spec[3], spec[4] != 0U, lane == weaker, 1U, 64,
            gradients + 64U * offset
        );
    }
}
