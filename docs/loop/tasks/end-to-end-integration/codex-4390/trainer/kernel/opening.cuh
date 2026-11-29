// Opening loss in native Q15 score units. The derivative is one Q15 unit
// (32768) toward the target and away from the strongest admissible rival.
constexpr uint32_t OPENING_MASK = 2U;
constexpr int32_t OPENING_MARGIN_Q15 = 256;
constexpr int32_t OPENING_GAIN_Q15 = 32768;

__device__ uint64_t opening_or_stock_loss(
    uint32_t mask,
    const int32_t* scores,
    uint32_t slot,
    uint32_t bos_slot,
    bool fine,
    uint32_t stock_loss,
    int32_t stock_param,
    int32_t* gradient,
    uint32_t* witness_rival
) {
    const uint32_t target = fine ? slot & 63U : slot >> 6;
    if (mask != 0U && mask != OPENING_MASK) {
        return loss_and_grad_64_dev(scores, target, stock_loss, stock_param, gradient);
    }
    for (uint32_t i = 0U; i < HIER_COARSE; ++i) {
        gradient[i] = 0;
    }
    // The authenticated V4 artifact has 4096 slots and only original ID 0
    // is ineligible. Its group always has another admissible slot.
    const uint32_t excluded = fine && (slot >> 6) == (bos_slot >> 6) ? bos_slot & 63U : 64U;
    if (mask == 0U || target == excluded) {
        return 0ULL;
    }

    uint32_t rival = 64U;
    for (uint32_t i = 0U; i < HIER_COARSE; ++i) {
        // The production writer replaces its best row only on strict increase.
        if (i != target && i != excluded && (rival == 64U || scores[i] > scores[rival])) {
            rival = i;
        }
    }
    if (witness_rival != nullptr) {
        *witness_rival = rival;
    }
    const int64_t gap = (int64_t)OPENING_MARGIN_Q15 + (int64_t)scores[rival] - (int64_t)scores[target];
    if (gap <= 0LL) {
        return 0ULL;
    }
    gradient[target] = -OPENING_GAIN_Q15;
    gradient[rival] = OPENING_GAIN_Q15;
    return (uint64_t)gap;
}

// This kernel exposes the same head-loss call used in backward. The small
// inputs and all signed gradient words are recorded before the optimizer.
extern "C" __global__ void bfy_v4_opening_witness(
    const int32_t* __restrict__ scores,
    const uint32_t* __restrict__ cases,
    int32_t* __restrict__ witnesses,
    uint64_t* __restrict__ losses
) {
    const uint32_t row = blockIdx.x;
    const uint32_t mask = cases[4U * row];
    const uint32_t slot = cases[4U * row + 1U];
    const uint32_t bos_slot = cases[4U * row + 2U];
    const bool fine = cases[4U * row + 3U] != 0U;
    const int32_t* row_scores = scores + 64U * row;
    int32_t* witness = witnesses + 64U * row;
    uint32_t rival = 64U;
    losses[row] = opening_or_stock_loss(mask, row_scores, slot, bos_slot, fine, 1U, 64, witness, &rival);
    witnesses[64U * gridDim.x + row] = (int32_t)rival;
}
