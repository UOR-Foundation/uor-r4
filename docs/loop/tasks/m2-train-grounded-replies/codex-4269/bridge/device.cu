// AOT replay over the signed writer and a lossless UORACT03 window extension.
#define UOR_INSTRUCTION_DEVICE_NO_MAIN
#include "../../codex-4267/learner/device.cu"
#include "../pair/window_pair.cuh"
#include <cstdlib>

namespace bridge {
using namespace instruction;
constexpr uint32_t SIGNED_ROWS = 376, CAP = 48, ENDING_WIDTH = 3, EDGE_BUDGET = 8;
enum Entry : uint32_t { NATIVE, ORDERED, PERMUTED };
enum Ending : uint32_t { ALL, RIGHT, LEFT };

struct Policy {
    Entry entry;
    Ending ending;
    window_pair::Bank admission, role;
};
struct Slots {
    uint32_t admission, opening, ending[LABELS];
};
static_assert(sizeof(Policy) == 552);
static_assert(sizeof(Slots) == 6 * sizeof(uint32_t));

__device__ Score pair_score(const window_pair::Bank &bank, const Projections &features,
                            Entry entry, uint32_t &slot) {
    window_pair::Feature windows[WINDOWS];
    for (uint32_t i = 0; i < features.length; ++i) {
        for (uint32_t c = 0; c < 32; ++c) windows[i].words[c] = features.slots[slot_base(1) + i].coords[c];
    }
    const auto mode = entry == ORDERED ? window_pair::ORDERED : window_pair::PERMUTED;
    const auto pair = window_pair::score(bank, windows, features.length, mode);
    Score result{pair.target, pair.distance, pair.votes, {ABSENT, ABSENT, ABSENT, ABSENT}};
    for (uint32_t p = 0; p < 2; ++p) result.by_target[bank.points[p].target] = pair.distances[p];
    slot = pair.slot;
    return result;
}

__device__ Score ending_score(const Bank &bank, const Projections &query,
                              Ending ending, Slots &slots) {
    const uint32_t count = count_slots(query.length, ENDING_WIDTH);
    const uint32_t half = count / 2;
    const uint32_t budget = half < EDGE_BUDGET ? half : EDGE_BUDGET;
    const uint32_t start = ending == RIGHT ? count - budget : 0;
    const uint32_t end = ending == LEFT ? budget : count;
    Score best = absent_score();
    bool tied = false;
    for (uint32_t i = 0; i < bank.count; ++i) {
        const Prototype &point = bank.points[i];
        uint32_t distance = ABSENT;
        uint32_t offset = ABSENT;
        for (uint32_t s = start; s < end; ++s) {
            const uint32_t d = l1(point.feature, query.slots[slot_base(ENDING_WIDTH) + s]);
            if (d < distance) {
                distance = d;
                offset = s;
            }
        }
        if (distance == ABSENT) continue;
        uint32_t &target_distance = best.by_target[point.target];
        uint32_t &target_offset = slots.ending[point.target];
        if (distance < target_distance || (distance == target_distance && offset < target_offset)) {
            target_distance = distance;
            target_offset = offset;
        }
        if (distance < best.distance) {
            best.target = point.target;
            best.distance = distance;
            best.votes = point.votes;
            tied = false;
        } else if (distance == best.distance) {
            if (point.target != best.target) tied = true;
            else if (point.votes > best.votes) best.votes = point.votes;
        }
    }
    if (tied) {
        best.target = best.distance = ABSENT;
        best.votes = 0;
    }
    return best;
}

__global__ void verify(HeaderWords h, const Example *examples, const uint32_t *tape,
                       const uint32_t *signatures, const Projections *projected,
                       const Bank *banks, const RouteWords *routes, const Row *rows,
                       Policy policy, Trajectory *output, Slots *locations) {
    const uint32_t index = blockIdx.x * blockDim.x + threadIdx.x;
    if (index >= h.cases) return;
    const TurnCase turn = frame(examples[index]);
    const Projections &features = projected[index];
    Trajectory &out = output[index];
    Slots &slots = locations[index];
    slots = {ABSENT, ABSENT, {ABSENT, ABSENT, ABSENT, ABSENT}};
    out.opening = out.release = absent_score();
    out.opening_route = out.release_route = ABSENT;
    out.reply.outcome = 2;
    for (uint32_t s = 0; s < h.signatures && !out.has_declaration; ++s) {
        Candidate source;
        out.has_declaration = resolve(turn, tape, {COPY, signatures[2 * s], signatures[2 * s + 1]}, source);
    }
    out.admission = policy.entry == NATIVE ? select_bank(banks[0], features, 3)
        : pair_score(policy.admission, features, policy.entry, slots.admission);
    out.admitted = out.admission.target == 1;
    if (!out.admitted || !out.has_declaration) return;
    if (policy.entry != NATIVE) {
        out.opening = pair_score(policy.role, features, policy.entry, slots.opening);
        out.opening_route = out.opening.target;
    }

    Key key{};
    for (uint32_t c = 0; c < 32; ++c) key.instruction[c] = features.slots[0].coords[c];
    if (out.opening_route != ABSENT) set_key(key, routes[out.opening_route]);

    State state{0, {ABSENT, ABSENT}, ABSENT, ABSENT};
    uint32_t previous = ABSENT, previous_token = ABSENT;
    Candidate first_copy{};
    out.reply.outcome = 3;
    for (uint32_t i = 0; i < h.cap; ++i) {
        const uint32_t prior_completed = state.completed;
        const Step step = next_step(rows, h.rows, turn, tape, state, key, 0, previous, previous_token);
        const uint32_t kind = step.candidate.action.kind;
        if (kind == 0 || kind == ABSENT) {
            out.reply.outcome = kind == 0 ? 2 : 4;
            return;
        }
        for (uint32_t c = 0; c < 32; ++c) out.active_key[i].coords[c] = key.instruction[c];
        out.reply.output[out.reply.steps++] = step;
        if (prior_completed == 0 && kind == COPY) first_copy = step.candidate;
        if (prior_completed == 0 && state.completed == 1) out.verified_first = first_copy;
        if (prior_completed == 2 && state.completed == 3) {
            for (uint32_t phase = 0; phase < 2; ++phase) {
                if (!same_first(routes[2 * phase], out.verified_first.action)) continue;
                out.release_reached = true;
                out.release = ending_score(banks[3 + phase], features, policy.ending, slots);
                out.release_route = out.release.target;
                if (out.release_route != ABSENT) set_key(key, routes[out.release_route]);
                break;
            }
        }
        if (step.candidate.token == turn.eos) {
            out.reply.outcome = 1;
            return;
        }
    }
}

void pair_check(const window_pair::Bank &bank, uint32_t second) {
    for (uint32_t i = 0; i < 2; ++i) {
        const auto &point = bank.points[i];
        if (point.target != i * second || !point.votes) throw std::runtime_error("invalid pair target or support");
        for (uint32_t c = 0; c < 32; ++c) {
            if (std::abs(point.pair.first.words[c]) > 2 || std::abs(point.pair.second.words[c]) > 2) {
                throw std::runtime_error("invalid width-one pair coordinate");
            }
        }
    }
}

bool same_action_words(Action a, Action b) {
    return a.kind == b.kind && a.a == b.a && a.b == b.b;
}

void check_source(const HeaderWords &h, const std::vector<uint32_t> &signatures,
                  const std::vector<Row> &rows, const std::vector<RouteWords> &routes) {
    for (uint32_t id : signatures) {
        if (id >= h.vocabulary) throw std::runtime_error("source signature ID out of bounds");
    }
    for (const Row &row : rows) {
        const Action a = row.action;
        if (!valid_key(row.key) || a.kind < LITERAL || a.kind > STOP ||
            (a.kind == LITERAL && (a.a >= h.vocabulary || a.b != 0)) ||
            (a.kind == COPY && (a.a >= h.vocabulary || a.b >= h.vocabulary)) ||
            (a.kind == STOP && (a.a != 0 || a.b != 0))) {
            throw std::runtime_error("invalid signed writer row");
        }
    }
    Action first[LABELS];
    for (uint32_t i = 0; i < LABELS; ++i) {
        const auto &route = routes[i];
        first[i] = {route.first_kind, route.first_a, route.first_b};
        if (first[i].kind != COPY || first[i].a >= h.vocabulary || first[i].b >= h.vocabulary) {
            throw std::runtime_error("invalid route source");
        }
        bool signature = false;
        for (uint32_t s = 0; s < h.signatures; ++s) {
            signature |= first[i].a == signatures[2 * s] && first[i].b == signatures[2 * s + 1];
        }
        bool opening = false, release = false;
        for (const Row &row : rows) {
            if (!row.votes[0] || !std::equal(route.key, route.key + 32, row.key.instruction)) continue;
            if (row.key.completed == 0 && row.action.kind == COPY) {
                if (!same_action_words(first[i], row.action)) throw std::runtime_error("ambiguous route source");
                opening = true;
            }
            release |= row.key.completed == 3 && row.key.recent[0] == ABSENT && row.key.recent[1] == ABSENT;
        }
        if (!signature || !opening || !release) throw std::runtime_error("missing signed source or route row");
        for (uint32_t prior = 0; prior < i; ++prior) {
            if (std::equal(route.key, route.key + 32, routes[prior].key)) throw std::runtime_error("duplicate route key");
        }
    }
    if (!same_action_words(first[0], first[1]) || !same_action_words(first[2], first[3]) ||
        same_action_words(first[0], first[2])) throw std::runtime_error("invalid paired release phases");
}

void check_bank(const Bank &bank, uint32_t allowed) {
    if (bank.width >= WIDTHS || !bank.count || bank.count > LABELS) throw std::runtime_error("invalid locator bank");
    uint32_t present = 0;
    const int32_t bound = 2 * (bank.width ? bank.width : WINDOWS);
    for (uint32_t i = 0; i < bank.count; ++i) {
        const auto &p = bank.points[i];
        if (p.target >= LABELS || !p.votes || !(allowed & (1u << p.target))) throw std::runtime_error("invalid locator target or support");
        for (int16_t c : p.feature.coords) {
            if (std::abs(c) > bound) throw std::runtime_error("invalid locator coordinate");
        }
        present |= 1u << p.target;
    }
    if (present != allowed) throw std::runtime_error("missing locator target");
}

void run(const char *request, const char *output, const char *projection_file, const char *extension) {
    std::ifstream extra(extension, std::ios::binary);
    const Policy policy = read<Policy>(extra, 1)[0];
    if (extra.peek() != std::ifstream::traits_type::eof() || policy.entry > PERMUTED || policy.ending > LEFT) {
        throw std::runtime_error("invalid UORACT03 window words");
    }
    pair_check(policy.admission, 1);
    pair_check(policy.role, 2);
    std::ifstream input(request, std::ios::binary);
    const HeaderWords h = read<HeaderWords>(input, 1)[0];
    if (h.magic != PACKET || h.operation != REPLAY_POLICY || h.cases == 0 ||
        h.cases > MAX_PACKET_CASES || !h.tape_ids || h.tape_ids > MAX_TAPE ||
        h.vocabulary < 2 || h.vocabulary > (1u << 20) || !h.signatures ||
        h.signatures > MAX_SIGNATURES || h.cap != CAP || h.mode != LEGACY ||
        h.admission != 1 || h.active || h.families || h.rows != SIGNED_ROWS) {
        throw std::runtime_error("invalid window replay packet dimensions");
    }
    const auto cases = read<Example>(input, h.cases);
    const auto tape = read<uint32_t>(input, h.tape_ids);
    const auto packed = read<uint32_t>(input, h.vocabulary);
    const auto signatures = read<uint32_t>(input, h.signatures * 2);
    const auto axes = read<uint32_t>(input, AXIS_WORDS);
    const auto roots = read<int32_t>(input, ROOT_WORDS);
    const auto banks = read<Bank>(input, BANKS);
    const auto routes = read<RouteWords>(input, LABELS);
    const auto rows = read<Row>(input, h.rows);
    if (input.peek() != std::ifstream::traits_type::eof()) throw std::runtime_error("unexpected replay trailer");
    check_packet(h, cases, tape);
    check_source(h, signatures, rows, routes);
    check_bank(banks[0], 3);
    for (uint32_t phase = 0; phase < 2; ++phase) {
        const Bank &bank = banks[3 + phase];
        if (bank.width != ENDING_WIDTH) throw std::runtime_error("wrong ending locator width");
        check_bank(bank, 3u << (2 * phase));
    }
    for (uint32_t root : packed) if (root > UINT16_MAX) throw std::runtime_error("invalid packed orbit root");
    for (uint32_t axis : axes) if (axis >= 16) throw std::runtime_error("invalid signed axis");
    for (int32_t c : roots) if (c < -2 || c > 2) throw std::runtime_error("invalid signed root");

    DeviceArray<Example> d_cases(cases.size());
    DeviceArray<uint32_t> d_tape(tape.size()), d_packed(packed.size()),
        d_signatures(signatures.size()), d_axes(axes.size());
    DeviceArray<int32_t> d_roots(roots.size());
    DeviceArray<Projections> projected(cases.size());
    DeviceArray<Bank> d_banks(banks.size());
    DeviceArray<RouteWords> d_routes(routes.size());
    DeviceArray<Row> d_rows(rows.size());
    DeviceArray<Trajectory> result(cases.size());
    DeviceArray<Slots> locations(cases.size());
    d_cases.upload(cases);
    d_tape.upload(tape);
    d_packed.upload(packed);
    d_signatures.upload(signatures);
    d_axes.upload(axes);
    d_roots.upload(roots);
    d_banks.upload(banks);
    d_routes.upload(routes);
    d_rows.upload(rows);
    projected.clear();
    result.clear();

    project_cases<<<h.cases, THREADS>>>(d_cases.data(), d_tape.data(), d_packed.data(),
        d_signatures.data(), d_axes.data(), d_roots.data(), h.signatures, projected.data());
    checked(cudaGetLastError(), "launch independent window projection");
    verify<<<(h.cases + THREADS - 1) / THREADS, THREADS>>>(h, d_cases.data(), d_tape.data(),
        d_signatures.data(), projected.data(), d_banks.data(), d_routes.data(), d_rows.data(),
        policy, result.data(), locations.data());
    checked(cudaGetLastError(), "launch independent window replay");
    const auto trajectories = result.download();
    const auto slots = locations.download();
    const auto projections = projected.download();
    write_new(output, trajectories);
    write_new(projection_file, projections);
    write_new((std::string(output) + ".window-slots").c_str(), slots);
}
#include "finite.cuh"
} // namespace bridge

int main(int argc, char **argv) {
    try {
        if (argc == 2 && std::string(argv[1]) == "finite") {
            bridge::finite();
            return 0;
        }
        if (argc != 4) throw std::runtime_error("usage: window-device REQUEST NEW_WORDS NEW_PROJECTIONS");
        const uint16_t endian = 1;
        if (*reinterpret_cast<const uint8_t *>(&endian) != 1) throw std::runtime_error("expected little-endian host");
        const char *extension = std::getenv("UOR_WINDOW_WORDS");
        if (!extension || !*extension) throw std::runtime_error("missing UOR_WINDOW_WORDS readback path");
        bridge::run(argv[1], argv[2], argv[3], extension);
        return 0;
    } catch (const std::exception &error) {
        std::fprintf(stderr, "%s\n", error.what());
        return 1;
    }
}
