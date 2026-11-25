// Physical relation candidates framed by the shared Rust structure reader.
#pragma once

#include <filesystem>

namespace relation_replay {
struct Candidate {
    uint32_t slot;
    window_pair::Pair pair;
};
struct Row {
    uint32_t count;
    Candidate candidates[window_pair::MAX_CANDIDATES];
};
struct Policy {
    uint32_t attachment;
    window_pair::Bank admission;
};
struct Read {
    uint32_t count;
    window_pair::Score score;
};
static_assert(sizeof(Candidate) == 132);
static_assert(sizeof(Policy) == 276);
static_assert(sizeof(Read) == 36);

__device__ Read read_clause(const Policy &policy, const Row &row) {
    constexpr auto absent = window_pair::ABSENT;
    window_pair::Score result{absent, absent, absent, 0, {absent, absent}, {absent, absent}};
    for (uint32_t i = 0; i < row.count; ++i) {
        const Candidate &q = row.candidates[i];
        for (uint32_t side = 0; side < 2; ++side) {
            const uint32_t d = window_pair::distance(
                q.pair.first, q.pair.second, policy.admission.points[side].pair, window_pair::ORDERED);
            if (d < result.distances[side] || (d == result.distances[side] && q.slot < result.slots[side])) {
                result.distances[side] = d;
                result.slots[side] = q.slot;
            }
        }
    }
    if (result.distances[0] != result.distances[1]) {
        const uint32_t side = result.distances[1] < result.distances[0];
        result.target = policy.admission.points[side].target;
        result.distance = result.distances[side];
        result.slot = result.slots[side];
        result.votes = policy.admission.points[side].votes;
    }
    return {row.count, result};
}

__device__ instruction::Score effective(const Read &read) {
    const auto &s = read.score;
    return {s.target, s.distance, s.votes,
            {s.distances[0], s.distances[1], window_pair::ABSENT, window_pair::ABSENT}};
}

void check_pair(const window_pair::Pair &p) {
    for (const auto *point : {&p.first, &p.second}) {
        for (const int16_t v : point->words) {
            if (v < -8 || v > 8) throw std::runtime_error("relation coordinate outside native bound");
        }
    }
}

Policy load_policy(const char *path) {
    std::ifstream file(path, std::ios::binary);
    const auto policy = ::read<Policy>(file, 1)[0];
    if (file.peek() != EOF || policy.attachment > 1) throw std::runtime_error("invalid clause policy");
    for (uint32_t side = 0; side < 2; ++side) {
        const auto &point = policy.admission.points[side];
        if (!point.votes || point.target != side) throw std::runtime_error("invalid clause point class or support");
        check_pair(point.pair);
    }
    return policy;
}

std::vector<Row> load_candidates(const char *directory, const char *request, uint32_t count,
                                 uint32_t attachment) {
    const auto batch = std::filesystem::path(request).parent_path().filename();
    const auto path = std::filesystem::path(directory) / (batch.string() + ".clause");
    std::ifstream file(path, std::ios::binary);
    char magic[8];
    if (!file.read(magic, 8) || std::string(magic, 8) != "UORRPL01" ||
        ::read<uint32_t>(file, 1)[0] != count || ::read<uint32_t>(file, 1)[0] != attachment) {
        throw std::runtime_error("invalid clause packet envelope or row count");
    }
    std::vector<Row> out(count);
    for (Row &row : out) {
        row.count = ::read<uint32_t>(file, 1)[0];
        if (row.count > window_pair::MAX_CANDIDATES) throw std::runtime_error("too many clause candidates");
        if (!file.read(reinterpret_cast<char *>(row.candidates), row.count * sizeof(Candidate))) {
            throw std::runtime_error("truncated clause candidates");
        }
        for (uint32_t i = 0; i < row.count; ++i) {
            const Candidate &q = row.candidates[i];
            if (q.slot >= window_pair::LIMIT) throw std::runtime_error("clause physical slot outside tape");
            check_pair(q.pair);
        }
    }
    if (file.peek() != EOF) throw std::runtime_error("clause packet has trailing words");
    return out;
}

__global__ void fixture(Read *out) {
    Policy policy{};
    policy.admission.points[0].target = 0;
    policy.admission.points[0].votes = 3;
    policy.admission.points[1].target = 1;
    policy.admission.points[1].votes = 7;
    policy.admission.points[1].pair.first.words[0] = 2;
    Row row{};
    out[0] = read_clause(policy, row);
    row.count = 2;
    row.candidates[0].slot = 17;
    row.candidates[1].slot = 5;
    out[1] = read_clause(policy, row);
    row.candidates[0].pair.first.words[0] = row.candidates[1].pair.first.words[0] = 1;
    out[2] = read_clause(policy, row);
    row.candidates[0].pair.first.words[0] = row.candidates[1].pair.first.words[0] = 2;
    out[3] = read_clause(policy, row);
}

void finite() {
    using window_pair::ABSENT;
    ::DeviceArray<Read> device(4);
    fixture<<<1, 1>>>(device.data());
    ::checked(cudaGetLastError(), "launch clause admission fixture");
    const auto r = device.download();
    if (r[0].count != 0 || r[0].score.target != ABSENT || r[0].score.distances[0] != ABSENT ||
        r[0].score.slots[1] != ABSENT || r[1].count != 2 || r[1].score.target != 0 ||
        r[1].score.distance != 0 || r[1].score.slot != 5 || r[1].score.votes != 3 ||
        r[2].score.target != ABSENT || r[2].score.distances[0] != 1 || r[2].score.distances[1] != 1 ||
        r[2].score.slots[0] != 5 || r[2].score.slots[1] != 5 || r[3].score.target != 1 ||
        r[3].score.distance != 0 || r[3].score.slot != 5 || r[3].score.votes != 7) {
        throw std::runtime_error("absence, explicit defer, supported tie, admit or earliest slot mismatch");
    }
    std::puts("relation readback finite passed: absence, explicit defer, supported tie, admit and earliest slot");
}
} // namespace relation_replay
