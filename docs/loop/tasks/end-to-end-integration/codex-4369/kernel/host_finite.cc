#include "paired_opening.cuh"

#include <array>
#include <cassert>
#include <cstdio>

using namespace uor_paired_opening;
using RowArray = std::array<int64_t, 2 * row_words>;
using Trace = std::array<int64_t, trace_words>;
using Words = std::array<int32_t, 64>;

constexpr uint32_t own_group = 39;
constexpr uint32_t partner_group = 6;
constexpr uint32_t epoch = 123;
constexpr uint64_t eligibility = (UINT64_C(1) << own_group) | (UINT64_C(1) << partner_group);
constexpr RowArray expected{
    0, epoch, 122, 2999, own_group, partner_group, 0, 7,
    1, epoch, 155, 3821, partner_group, own_group, 1, 15,
};

Trace run(const RowArray& rows, const Words& scores, Words& gradients,
          int32_t margin = 50, int32_t gain = 30, uint32_t index = 0,
          uint64_t mask = eligibility) {
    Trace trace{};
    apply(rows.data(), index, epoch, index == 0 ? 122 : 155, index == 0 ? 2999 : 3821,
          index == 0 ? own_group : partner_group, mask, margin, gain,
          scores.data(), gradients.data(), trace.data());
    return trace;
}

int main() {
    Words a_scores{}, b_scores{};
    a_scores[own_group] = 0;
    a_scores[partner_group] = 7;
    b_scores[own_group] = 15;
    b_scores[partner_group] = 1;
    Words untouched{};
    untouched.fill(51);

    auto gradients = untouched;
    assert(run(expected, a_scores, gradients) == (Trace{1, 1, 0, 7, -21, 30, 0, 122}));
    auto a_delta = untouched;
    a_delta[own_group] -= 30;
    a_delta[partner_group] += 30;
    assert(gradients == a_delta);
    gradients = untouched;
    assert(run(expected, b_scores, gradients, 50, 30, 1) == (Trace{1, 1, 1, 15, -21, 30, 0, 155}));
    auto b_delta = untouched;
    b_delta[own_group] += 30;
    b_delta[partner_group] -= 30;
    assert(gradients == b_delta);

    gradients = untouched;
    assert(run(expected, a_scores, gradients, 50, 0) == (Trace{1, 1, 0, 7, -21, 0, 0, 122}));
    assert(gradients == untouched);

    auto altered = expected;
    altered[row_expected_own] = 13;
    altered[row_words + row_expected_own] = 15;
    a_scores[own_group] = 13;
    assert(run(altered, a_scores, gradients, 6) == (Trace{1, 1, 13, 7, 6, 0, 0, 122}));
    assert(gradients == untouched);
    a_scores[own_group] = 0;

    altered = expected;
    altered[row_expected_partner] = 8;
    assert(run(altered, a_scores, gradients) == (Trace{1, -3, 0, 7, 0, 0, 0, 122}));
    assert(gradients == untouched);
    for (const uint32_t word : {row_index, row_epoch, row_opening, row_token, row_own_group, row_partner_group}) {
        altered = expected;
        ++altered[word];
        assert(run(altered, a_scores, gradients)[status] == wrong_identity);
        assert(gradients == untouched);
    }
    assert(run(expected, a_scores, gradients, 50, 30, 0, 0)[status] == wrong_identity);
    assert(gradients == untouched);

    gradients[own_group] = -clamp + 1;
    gradients[partner_group] = clamp - 1;
    auto trace = run(expected, a_scores, gradients);
    assert(trace[clipped] == 2 && gradients[own_group] == -clamp && gradients[partner_group] == clamp);
    const auto before_duplicate = gradients;
    apply(expected.data(), 0, epoch, 122, 2999, own_group, eligibility, 50, 30,
          a_scores.data(), gradients.data(), trace.data());
    assert(trace[visits] == 2 && trace[status] == duplicate_visit && gradients == before_duplicate);
    std::puts("paired opening finite arithmetic PASS");
}
