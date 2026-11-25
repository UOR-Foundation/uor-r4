// AOT CUDA implementation of the instruction discriminator. Reuse the
// frozen source authentication and writer transition for ordinary replay.
#define main role_action_4265_main
#include "../../codex-4265/learner/device.cu"
#undef main
#include <algorithm>
#include <array>

namespace instruction {
constexpr uint32_t PACKET = 0x31534944;
constexpr uint32_t TRAIN = 1, REPLAY_POLICY = 2;
constexpr uint32_t WIDTHS = 5, WINDOWS = 128, BANKS = 5, LABELS = 4;
constexpr uint32_t MAX_FAMILIES = 32;
constexpr uint32_t MAX_PACKET_CASES = 4096, MAX_ACTIVE = 1024;
constexpr uint32_t FEATURE_SLOTS = 1 + 4 * WINDOWS;
constexpr unsigned THREADS = 128;

struct HeaderWords {
    uint32_t magic, operation, cases, tape_ids, vocabulary, signatures;
    uint32_t active, families, rows, mode, admission, cap;
};
struct Example {
    uint32_t offset, length, start, end, period, question, bang, eos;
    uint32_t family, category, take, weight, active, witnessed;
};
struct Feature { int16_t coords[32]; };
struct Projections { uint32_t length; Feature slots[FEATURE_SLOTS]; };
struct Prototype { Feature feature; uint32_t target, votes, row, slot; };
struct Bank {
    uint32_t width, count, minimum_recall, correct;
    Prototype points[LABELS];
};
struct Score {
    uint32_t target, distance, votes;
    uint32_t by_target[LABELS];
};
struct Slot { uint32_t index, relative; };
struct RouteWords { int32_t key[32]; uint32_t first_kind, first_a, first_b; };
struct Trajectory {
    Replay reply;
    Score admission, opening, release;
    uint32_t opening_route, release_route, release_reached, admitted, has_declaration;
    Candidate verified_first;
    Feature active_key[MAX_CAP];
};
enum Mode : uint32_t { LEGACY = 0, WHOLE = 1, PHASED = 2, TEACHER = 3 };

static_assert(sizeof(Example) == 14 * sizeof(uint32_t));
static_assert(sizeof(Projections) == 4 + 64 * FEATURE_SLOTS);
static_assert(sizeof(Prototype) == 80);
static_assert(sizeof(Bank) == 16 + 80 * LABELS);
static_assert(sizeof(Score) == 7 * sizeof(uint32_t));
static_assert(sizeof(RouteWords) == 35 * sizeof(uint32_t));
static_assert(sizeof(Trajectory) == sizeof(Replay) + (3 * 7 + 5) * sizeof(uint32_t) + sizeof(Candidate) + MAX_CAP * sizeof(Feature));

__device__ TurnCase frame(Example example) {
    TurnCase result{};
    result.offset = example.offset;
    result.length = example.length;
    result.start = example.start;
    result.end = example.end;
    result.period = example.period;
    result.other_ends[0] = example.question;
    result.other_ends[1] = example.bang;
    result.eos = example.eos;
    return result;
}

__host__ __device__ uint32_t count_slots(uint32_t length, uint32_t width) {
    if (width == 0) return 1;
    return length < width ? 0 : length - width + 1;
}

__host__ __device__ uint32_t slot_base(uint32_t width) {
    return width == 0 ? 0 : 1 + (width - 1) * WINDOWS;
}

__device__ Feature project(const uint32_t *ids, uint32_t count, const uint32_t *packed_roots,
                           const uint32_t *axes, const int32_t *roots) {
    Feature result{};
    for (uint32_t slot = 0; slot < count; ++slot) {
        const uint32_t packed = packed_roots[ids[count - 1 - slot]];
        const uint32_t phase = 1 + slot % 63;
        for (uint32_t block = 0; block < 4; ++block) {
            const uint32_t root = (packed >> (block * 4)) & 15;
            for (uint32_t axis = 0; axis < 8; ++axis) {
                const uint32_t code = axes[8 * phase + axis];
                const int32_t coordinate = roots[8 * root + (code & 7)];
                result.coords[block * 8 + axis] += (code & 8) == 0 ? coordinate : -coordinate;
            }
        }
    }
    return result;
}

__global__ void project_cases(const Example *examples, const uint32_t *tape,
                              const uint32_t *packed_roots, const uint32_t *signatures,
                              const uint32_t *axes, const int32_t *roots, uint32_t signature_count,
                              Projections *projected) {
    const uint32_t index = blockIdx.x;
    const TurnCase turn = frame(examples[index]);
    __shared__ uint32_t start;
    if (threadIdx.x == 0) {
        start = turn.start;
        for (uint32_t i = 0; i < signature_count; ++i) {
            Candidate copy;
            if (resolve(turn, tape, {COPY, signatures[2 * i], signatures[2 * i + 1]}, copy) &&
                copy.period >= start) {
                start = copy.period + 1;
            }
        }
        if (turn.end - start > WINDOWS) start = turn.end - WINDOWS;
        projected[index].length = turn.end - start;
        projected[index].slots[0] =
            project(tape + turn.offset + start, turn.end - start, packed_roots, axes, roots);
    }
    __syncthreads();
    const uint32_t local_start = threadIdx.x;
    for (uint32_t width = 1; width < WIDTHS; ++width) {
        if (local_start + width <= turn.end - start) {
            projected[index].slots[slot_base(width) + local_start] =
                project(tape + turn.offset + start + local_start, width, packed_roots, axes, roots);
        }
    }
}

__device__ uint32_t l1(const Feature &a, const Feature &b) {
    uint32_t sum = 0;
    for (uint32_t i = 0; i < 32; ++i) {
        const int32_t delta = static_cast<int32_t>(a.coords[i]) - b.coords[i];
        sum += delta < 0 ? -delta : delta;
    }
    return sum;
}
__device__ uint32_t nearest(const Feature &point, const Projections &query, uint32_t width) {
    uint32_t best = ABSENT;
    for (uint32_t s = 0; s < count_slots(query.length, width); ++s) {
        const uint32_t here = l1(point, query.slots[slot_base(width) + s]);
        if (here < best) best = here;
    }
    return best;
}

__device__ Score absent_score() {
    return {ABSENT, ABSENT, 0, {ABSENT, ABSENT, ABSENT, ABSENT}};
}
__device__ Score select_bank(const Bank &bank, const Projections &query, uint32_t allowed) {
    Score score = absent_score();
    bool tie = false;
    for (uint32_t p = 0; p < bank.count; ++p) {
        const Prototype &candidate = bank.points[p];
        if ((allowed & (1u << candidate.target)) == 0) continue;
        const uint32_t distance = nearest(candidate.feature, query, bank.width);
        if (distance == ABSENT) continue;
        if (distance < score.by_target[candidate.target]) score.by_target[candidate.target] = distance;
        if (distance < score.distance) {
            score.target = candidate.target;
            score.distance = distance;
            score.votes = candidate.votes;
            tie = false;
        } else if (distance == score.distance) {
            if (candidate.target != score.target) {
                tie = true;
            } else if (candidate.votes > score.votes) {
                score.votes = candidate.votes;
            }
        }
    }
    if (tie) {
        score.target = ABSENT;
        score.distance = ABSENT;
        score.votes = 0;
    }
    return score;
}

// Two whole-route targets can represent the same first physical source.
// Their opening tie chooses the lower matching route only within that source.
__device__ Score whole_opening(const Bank &bank, const Projections &query) {
    Score score = select_bank(bank, query, 15);
    const uint32_t *d = score.by_target;
    const uint32_t home = d[0] <= d[1] ? 0 : 1;
    const uint32_t job = d[2] <= d[3] ? 2 : 3;
    if (d[home] == d[job]) {
        score.target = score.distance = ABSENT;
        score.votes = 0;
    } else {
        const uint32_t target = d[home] < d[job] ? home : job;
        const Score winner = select_bank(bank, query, 1u << target);
        score.target = winner.target;
        score.distance = winner.distance;
        score.votes = winner.votes;
    }
    return score;
}

#if !defined(UOR_INSTRUCTION_DEVICE_NO_MAIN) && !defined(UOR_INSTRUCTION_DEVICE_NO_FIT)
#include "fit.cuh"
#endif
#include "replay.cuh"

void check_packet(const HeaderWords &h, const std::vector<Example> &cases,
                  const std::vector<uint32_t> &tape) {
    for (const Example &e : cases) {
        if (e.offset > h.tape_ids || e.length > h.tape_ids - e.offset || e.start > e.end ||
            e.end > e.length || e.period >= h.vocabulary || e.question >= h.vocabulary ||
            e.bang >= h.vocabulary || e.eos >= h.vocabulary) {
            throw std::runtime_error("invalid framed example");
        }
        if (h.mode == TEACHER && e.category >= LABELS) {
            throw std::runtime_error("invalid exact TRAIN anchor route");
        }
        if (h.operation == TRAIN && (e.family >= h.families || e.take > 1 ||
            (e.take != 0 ? e.category >= LABELS : e.category != ABSENT) ||
            e.weight == 0 || e.active >= h.active)) {
            throw std::runtime_error("invalid TRAIN supervision");
        }
    }
    if (std::any_of(tape.begin(), tape.end(), [&](uint32_t id) { return id >= h.vocabulary; })) {
        throw std::runtime_error("token ID is outside the frozen codebook");
    }
}

#ifndef UOR_INSTRUCTION_DEVICE_NO_MAIN
void run(const char *request, const char *output, const char *projection_file) {
    std::ifstream input(request, std::ios::binary);
    const HeaderWords h = read<HeaderWords>(input, 1)[0];
#ifdef UOR_INSTRUCTION_DEVICE_NO_FIT
    if (h.operation != REPLAY_POLICY) throw std::runtime_error("replay-only instruction device");
#endif
    if (h.magic != PACKET || (h.operation != TRAIN && h.operation != REPLAY_POLICY) ||
        h.cases == 0 || h.cases > MAX_PACKET_CASES || h.tape_ids == 0 || h.tape_ids > MAX_TAPE ||
        h.vocabulary < 2 || h.vocabulary > (1u << 20) || h.signatures == 0 ||
        h.signatures > MAX_SIGNATURES || h.cap == 0 || h.cap > MAX_CAP ||
        (h.operation == TRAIN && (h.active == 0 || h.active > MAX_ACTIVE ||
         h.families < 2 || h.families > MAX_FAMILIES || h.rows != 0)) ||
        (h.operation == REPLAY_POLICY && (h.mode > TEACHER || h.rows == 0 ||
         h.rows > MAX_ROWS || h.admission > 1 || h.active != 0 || h.families != 0))) {
        throw std::runtime_error("invalid instruction packet dimensions");
    }
    const auto cases = read<Example>(input, h.cases);
    const auto tape = read<uint32_t>(input, h.tape_ids);
    const auto packed = read<uint32_t>(input, h.vocabulary);
    const auto signatures = read<uint32_t>(input, h.signatures * 2);
    const auto axes = read<uint32_t>(input, AXIS_WORDS);
    const auto roots = read<int32_t>(input, ROOT_WORDS);
    check_packet(h, cases, tape);

    DeviceArray<Example> d_cases(cases.size());
    DeviceArray<uint32_t> d_tape(tape.size()), d_packed(packed.size()),
        d_signatures(signatures.size()), d_axes(axes.size());
    DeviceArray<int32_t> d_roots(roots.size());
    DeviceArray<Projections> projected(cases.size());
    d_cases.upload(cases);
    d_tape.upload(tape);
    d_packed.upload(packed);
    d_signatures.upload(signatures);
    d_axes.upload(axes);
    d_roots.upload(roots);
    projected.clear();
    project_cases<<<cases.size(), THREADS>>>(d_cases.data(), d_tape.data(), d_packed.data(),
        d_signatures.data(), d_axes.data(), d_roots.data(), h.signatures, projected.data());
    checked(cudaGetLastError(), "launch independent projection");
    const auto projected_words = projected.download();
    write_new(projection_file, projected_words);
#ifndef UOR_INSTRUCTION_DEVICE_NO_FIT
    if (h.operation == TRAIN) {
        const auto active = read<uint32_t>(input, h.active);
        if (input.peek() != std::ifstream::traits_type::eof()) {
            throw std::runtime_error("unexpected TRAIN trailer");
        }
        train(h, cases, active, projected_words, d_cases, projected, output);
    } else
#endif
    {
        const auto banks = read<Bank>(input, BANKS);
        const auto routes = read<RouteWords>(input, LABELS);
        const auto source_rows = read<Row>(input, h.rows);
        if (input.peek() != std::ifstream::traits_type::eof()) {
            throw std::runtime_error("unexpected replay trailer");
        }
        replay(h, d_cases, d_tape, d_signatures, projected, banks, routes, source_rows, output);
    }
}
#endif
} // namespace instruction

#ifndef UOR_INSTRUCTION_DEVICE_NO_MAIN
int main(int argc, char **argv) {
    try {
        if (argc != 4) {
            throw std::runtime_error("usage: instruction-device REQUEST NEW_WORDS NEW_PROJECTIONS");
        }
        const uint16_t endian = 1;
        if (*reinterpret_cast<const uint8_t *>(&endian) != 1) {
            throw std::runtime_error("device packet requires a little-endian host");
        }
        instruction::run(argv[1], argv[2], argv[3]);
        return 0;
    } catch (const std::exception &error) {
        std::fprintf(stderr, "%s\n", error.what());
        return 1;
    }
}
#endif
