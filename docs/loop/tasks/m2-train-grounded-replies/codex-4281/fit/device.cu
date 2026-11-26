// Scope-only integer fitting. Reuse the existing device Point, L1, bank
// format, and transfer helpers from the sealed predecessor implementation.
#define main predecessor_device_main
#include "../../codex-4278/fit/device.cu"
#undef main
#include <iterator>
#include <map>
#include <tuple>
#include <utility>

namespace scope_margin {

constexpr uint32_t packet_schema = 2;
constexpr uint32_t scope_heads = 3;
constexpr uint32_t max_pairs = 2048;
constexpr uint32_t max_points = 128;
constexpr uint32_t max_triples_per_side = max_points * max_points * max_points;
constexpr uint32_t max_triples_total = 1U << 22;
constexpr uint32_t max_position = 4096;
constexpr uint32_t fit_seed = 4281;
constexpr uint32_t sweeps = 2;
constexpr uint32_t samples = 12;
constexpr int coordinate_bound = 24;
constexpr int margin_clip = 64;
constexpr int coordinate_steps[] = {-16, -4, -1, 1, 4, 16};
constexpr uint32_t max_moves = 2 * samples + dimensions * std::size(coordinate_steps);
constexpr uint32_t threads = 128;
constexpr uint32_t lane_width = 32;
constexpr uint32_t max_point_distance = 2 * coordinate_bound * dimensions;

static_assert(3 * max_point_distance < UINT16_MAX);
static_assert(2 * margin_clip * max_pairs < INT32_MAX);

struct Side {
    std::vector<Point> points;
    std::vector<Triple> triples;
    uint32_t gold;
};

struct Pair {
    uint32_t family;
    Side side[2];
};

struct Row {
    uint32_t first_triple, triple_count, gold;
};

struct Contrast {
    Row side[2];
    uint32_t weight;
};

struct Fold {
    std::vector<Point> points;
    std::vector<Triple> triples;
    std::vector<Contrast> contrasts;
    std::vector<std::array<Point, scope_heads * 2>> gold_samples;
};

struct Objective {
    int both_strict = 0;
    int strict_sides = 0;
    int margin = 0;
    int tied_sides = 0;

    auto keys() const { return std::tie(both_strict, strict_sides, margin); }
};

struct Slot {
    uint32_t head, index;
};

struct Move {
    Point point;
    // -1 denotes a whole point. -2 denotes the current state.
    int dimension;
    int value;
};

struct RivalTerm {
    uint32_t point;
    uint16_t fixed;
};

static bool same_point(const Point &a, const Point &b) {
    return std::equal(a.coordinate, a.coordinate + dimensions, b.coordinate);
}

static void validate_fit(const Fit &baseline) {
    for (const auto &fold : baseline.bank) {
        for (uint32_t h = 0; h < heads; ++h) {
            const auto &bank = fold[h];
            const int limit = h < scope_heads ? coordinate_bound : 64;
            for (uint32_t i = 0; i < bank.n; ++i) {
                for (auto x : bank.point[i].coordinate) {
                    if (x < -limit || x > limit) throw std::runtime_error("baseline coordinate exceeds bank bound");
                }
                for (uint32_t j = 0; j < i; ++j) {
                    if (same_point(bank.point[i], bank.point[j])) throw std::runtime_error("duplicate baseline prototype");
                }
            }
        }
    }
}

static Side read_side(File &file, uint32_t &total_triples) {
    const uint32_t npoints = file.read<uint32_t>();
    if (npoints < 3 || npoints > max_points) throw std::runtime_error("invalid side point count");
    std::vector<Candidate> candidates;
    candidates.reserve(npoints);
    for (uint32_t p = 0; p < npoints; ++p) {
        const auto candidate = file.read<Candidate>();
        if (candidate.start >= candidate.end || candidate.end > max_position) {
            throw std::runtime_error("invalid native byte address");
        }
        for (auto x : candidate.point.coordinate) {
            if (x < -coordinate_bound || x > coordinate_bound) throw std::runtime_error("out-of-bound scope coordinate");
        }
        for (const auto &prior : candidates) {
            if (candidate.start == prior.start && candidate.end == prior.end) {
                throw std::runtime_error("repeated point byte address");
            }
        }
        candidates.push_back(candidate);
    }

    Side side;
    std::vector<uint32_t> compact(npoints, missing);
    const uint32_t ntriples = file.read<uint32_t>();
    if (ntriples < 2 || ntriples > max_triples_per_side || ntriples > max_triples_total - total_triples) {
        throw std::runtime_error("missing rival or too many physical tuples");
    }
    total_triples += ntriples;
    std::vector<uint32_t> addresses;
    addresses.reserve(ntriples);
    side.triples.reserve(ntriples);
    for (uint32_t t = 0; t < ntriples; ++t) {
        const auto triple = file.read<Triple>();
        auto compact_point = [&](uint32_t index) {
            if (compact[index] == missing) {
                compact[index] = uint32_t(side.points.size());
                side.points.push_back(candidates[index].point);
            }
            return compact[index];
        };
        if (triple.a >= npoints || triple.e >= npoints || triple.r >= npoints ||
            triple.a == triple.e || triple.a == triple.r || triple.e == triple.r) {
            throw std::runtime_error("invalid physical tuple");
        }
        addresses.push_back((triple.a * max_points + triple.e) * max_points + triple.r);
        side.triples.push_back({compact_point(triple.a), compact_point(triple.e), compact_point(triple.r)});
    }
    std::sort(addresses.begin(), addresses.end());
    if (std::adjacent_find(addresses.begin(), addresses.end()) != addresses.end()) {
        throw std::runtime_error("repeated ordered tuple address");
    }
    side.gold = file.read<uint32_t>();
    if (side.gold >= side.triples.size()) throw std::runtime_error("gold tuple outside physical proposal set");
    return side;
}

static std::vector<Pair> load_pairs(const char *path) {
    File file(path, "rb");
    if (file.read<uint32_t>() != packet_schema) throw std::runtime_error("unknown scope pair schema");
    const uint32_t count = file.read<uint32_t>();
    if (count == 0 || count > max_pairs) throw std::runtime_error("scope pair count exceeds bounds");
    std::vector<Pair> pairs;
    pairs.reserve(count);
    uint32_t total_triples = 0;
    uint32_t family_mask = 0;
    for (uint32_t i = 0; i < count; ++i) {
        const uint32_t family = file.read<uint32_t>();
        if (family >= folds - 1) throw std::runtime_error("invalid scope pair family");
        family_mask |= 1U << family;
        auto first = read_side(file, total_triples);
        auto second = read_side(file, total_triples);
        pairs.push_back({family, {std::move(first), std::move(second)}});
    }
    if (family_mask != (1U << (folds - 1)) - 1) throw std::runtime_error("missing scope pair family");
    file.end();
    return pairs;
}

static std::array<uint32_t, scope_heads> indices(Triple triple) {
    return {triple.a, triple.e, triple.r};
}

static void append_signature(std::vector<int16_t> &signature, const Side &side) {
    // Two 16-bit words avoid assuming the number of physical tuples fits i16.
    auto append_u32 = [&](uint32_t word) {
        signature.push_back(int16_t(word & 0xffff));
        signature.push_back(int16_t(word >> 16));
    };
    append_u32(uint32_t(side.points.size()));
    append_u32(uint32_t(side.triples.size()));
    append_u32(side.gold);
    for (const auto &p : side.points) {
        signature.insert(signature.end(), p.coordinate, p.coordinate + dimensions);
    }
    for (const auto triple : side.triples) {
        for (auto index : indices(triple)) signature.push_back(int16_t(index));
    }
}

static Fold filter_fold(const std::vector<Pair> &pairs, uint32_t family) {
    Fold data;
    std::map<std::vector<int16_t>, uint32_t> signatures;
    for (const auto &pair : pairs) {
        if (pair.family == family) continue;
        std::vector<int16_t> signature;
        std::array<Point, scope_heads * 2> gold{};
        for (uint32_t side = 0; side < 2; ++side) {
            const auto &row = pair.side[side];
            append_signature(signature, row);
            const auto point_indices = indices(row.triples[row.gold]);
            for (uint32_t h = 0; h < scope_heads; ++h) {
                gold[side * scope_heads + h] = row.points[point_indices[h]];
            }
        }
        data.gold_samples.push_back(gold);
        const auto [entry, new_key] = signatures.try_emplace(std::move(signature), uint32_t(data.contrasts.size()));
        if (!new_key) {
            ++data.contrasts[entry->second].weight;
            continue;
        }
        Contrast contrast{};
        contrast.weight = 1;
        for (uint32_t side = 0; side < 2; ++side) {
            const auto &row = pair.side[side];
            contrast.side[side] = {uint32_t(data.triples.size()), uint32_t(row.triples.size()), row.gold};
            const uint32_t offset = uint32_t(data.points.size());
            data.points.insert(data.points.end(), row.points.begin(), row.points.end());
            for (const auto t : row.triples) data.triples.push_back({offset + t.a, offset + t.e, offset + t.r});
        }
        data.contrasts.push_back(contrast);
    }
    return data;
}

static uint32_t mix(uint32_t value) {
    value ^= value >> 16;
    value *= 0x7feb352dU;
    value ^= value >> 15;
    value *= 0x846ca68bU;
    return value ^ (value >> 16);
}

static uint32_t slot_key(Slot slot) {
    return slot.head * capacity + slot.index;
}

static uint32_t schedule_seed(uint32_t fold, uint32_t sweep, uint32_t ordinal) {
    return mix(fit_seed ^ mix(fold) ^ mix(sweeps + sweep) ^ mix(2 * capacity + ordinal));
}

static std::vector<Move> plan_moves(const Fold &data, const Bank &bank, Slot slot, uint32_t order_seed) {
    std::vector<Move> moves;
    moves.reserve(max_moves);
    const auto &old = bank.point[slot.index];
    auto available = [&](const Point &point) {
        for (uint32_t i = 0; i < bank.n; ++i) {
            if (same_point(point, bank.point[i])) return false;
        }
        return true;
    };
    auto whole = [&](const Point &point) {
        if (!available(point)) return;
        for (const auto &prior : moves) {
            if (same_point(point, prior.point)) return;
        }
        moves.push_back({point, -1, 0});
    };
    for (uint32_t sample = 0; sample < samples; ++sample) {
        const uint32_t choice = mix(order_seed ^ sample);
        const auto &target = data.gold_samples[choice % data.gold_samples.size()]
            [(choice >> 31) * scope_heads + slot.head];
        whole(target);
        Point middle{};
        for (uint32_t d = 0; d < dimensions; ++d) {
            middle.coordinate[d] = int16_t((int(old.coordinate[d]) + int(target.coordinate[d])) / 2);
        }
        whole(middle);
    }
    for (uint32_t d = 0; d < dimensions; ++d) {
        int prior = -coordinate_bound - 1;
        for (const int step : coordinate_steps) {
            const int value = std::clamp(int(old.coordinate[d]) + step, -coordinate_bound, coordinate_bound);
            if (value == prior || value == old.coordinate[d]) continue;
            prior = value;
            auto point = old;
            point.coordinate[d] = int16_t(value);
            if (available(point)) moves.push_back({point, int(d), value});
        }
    }
    return moves;
}

struct Geometry {
    const Point *points;
    uint32_t count;
    uint16_t *slot_distances;
    uint16_t *near;
    uint16_t *without;

    __device__ uint16_t &at(uint32_t head, uint32_t slot, uint32_t point) const {
        return slot_distances[(head * capacity + slot) * count + point];
    }

    __device__ uint16_t &nearest_at(uint32_t head, uint32_t point) const {
        return near[head * count + point];
    }
};

__global__ void initialize(Geometry geometry, const Fit *fit, uint32_t fold) {
    const uint32_t p = blockIdx.x * blockDim.x + threadIdx.x;
    const uint32_t h = blockIdx.y;
    if (p >= geometry.count) return;
    const auto &bank = fit->bank[fold][h];
    uint16_t nearest = UINT16_MAX;
    for (uint32_t s = 0; s < bank.n; ++s) {
        const auto l1 = uint16_t(distance(geometry.points[p], bank.point[s]));
        geometry.at(h, s, p) = l1;
        nearest = min(nearest, l1);
    }
    geometry.nearest_at(h, p) = nearest;
}

__global__ void prepare_without(Geometry geometry, Slot slot, uint32_t count) {
    const uint32_t p = blockIdx.x * blockDim.x + threadIdx.x;
    if (p >= geometry.count) return;
    uint16_t nearest = UINT16_MAX;
    for (uint32_t s = 0; s < count; ++s) {
        if (s != slot.index) nearest = min(nearest, geometry.at(slot.head, s, p));
    }
    geometry.without[p] = nearest;
}

__global__ void prepare_terms(Geometry geometry, const Triple *triples, uint32_t count,
                              Slot slot, RivalTerm *terms) {
    const uint32_t t = blockIdx.x * blockDim.x + threadIdx.x;
    if (t >= count) return;
    const auto triple = triples[t];
    const uint32_t physical[scope_heads] = {triple.a, triple.e, triple.r};
    uint16_t fixed = 0;
    for (uint32_t h = 0; h < scope_heads; ++h) {
        if (h != slot.head) fixed += geometry.nearest_at(h, physical[h]);
    }
    terms[t] = {physical[slot.head], fixed};
}

__global__ void evaluate_whole(Geometry geometry, const Move *moves, uint16_t *scores) {
    const uint32_t p = blockIdx.x * blockDim.x + threadIdx.x;
    const uint32_t m = blockIdx.y;
    if (p < geometry.count) {
        scores[m * geometry.count + p] = uint16_t(distance(geometry.points[p], moves[m].point));
    }
}

__device__ int absolute(int value) { return value < 0 ? -value : value; }

__device__ int side_margin(Row row, Geometry geometry, const RivalTerm *terms, Slot slot,
                           const uint16_t *whole_scores, int dimension, int old_value, int value) {
    int gold = 0;
    int rival = INT32_MAX;
    for (uint32_t i = 0; i < row.triple_count; ++i) {
        const auto term = terms[row.first_triple + i];
        int nearest = geometry.nearest_at(slot.head, term.point);
        if (dimension == -1) {
            nearest = min(geometry.without[term.point], whole_scores[term.point]);
        } else if (dimension >= 0) {
            const int x = geometry.points[term.point].coordinate[dimension];
            const int changed = int(geometry.at(slot.head, slot.index, term.point))
                + absolute(x - value) - absolute(x - old_value);
            nearest = min(int(geometry.without[term.point]), changed);
        }
        const int score = int(term.fixed) + nearest;
        if (i == row.gold) gold = score;
        else rival = min(rival, score);
    }
    return rival - gold;
}

__device__ int clipped(int margin) {
    return max(-margin_clip, min(margin, margin_clip));
}

__global__ void score_moves(Geometry geometry, const RivalTerm *terms, const Contrast *pairs,
                            uint32_t count, Slot slot, const Move *moves, const Point *original,
                            const uint16_t *whole_scores, Objective *output) {
    const uint32_t p = blockIdx.x * blockDim.x + threadIdx.x;
    const uint32_t m = blockIdx.y;
    const int dimension = moves[m].dimension;
    const int value = moves[m].value;
    const int old_value = dimension >= 0 ? original->coordinate[dimension] : 0;
    const uint16_t *whole = dimension == -1 ? whole_scores + m * geometry.count : nullptr;
    Objective stats{};
    if (p < count) {
        const auto pair = pairs[p];
        const int first = side_margin(pair.side[0], geometry, terms, slot, whole, dimension, old_value, value);
        const int second = side_margin(pair.side[1], geometry, terms, slot, whole, dimension, old_value, value);
        stats.both_strict = int(first > 0 && second > 0) * int(pair.weight);
        stats.strict_sides = (int(first > 0) + int(second > 0)) * int(pair.weight);
        stats.margin = (clipped(first) + clipped(second)) * int(pair.weight);
        stats.tied_sides = (int(first == 0) + int(second == 0)) * int(pair.weight);
    }
    for (int offset = lane_width / 2; offset != 0; offset /= 2) {
        stats.both_strict += __shfl_down_sync(0xffffffffU, stats.both_strict, offset);
        stats.strict_sides += __shfl_down_sync(0xffffffffU, stats.strict_sides, offset);
        stats.margin += __shfl_down_sync(0xffffffffU, stats.margin, offset);
        stats.tied_sides += __shfl_down_sync(0xffffffffU, stats.tied_sides, offset);
    }
    if (threadIdx.x % lane_width == 0) {
        atomicAdd(&output[m].both_strict, stats.both_strict);
        atomicAdd(&output[m].strict_sides, stats.strict_sides);
        atomicAdd(&output[m].margin, stats.margin);
        atomicAdd(&output[m].tied_sides, stats.tied_sides);
    }
}

__global__ void apply_slot(Geometry geometry, Slot slot, const Point *selected) {
    const uint32_t p = blockIdx.x * blockDim.x + threadIdx.x;
    if (p >= geometry.count) return;
    const auto l1 = uint16_t(distance(geometry.points[p], *selected));
    geometry.at(slot.head, slot.index, p) = l1;
    geometry.nearest_at(slot.head, p) = min(geometry.without[p], l1);
}

static uint32_t blocks(uint32_t n) {
    return (n + threads - 1) / threads;
}

static void print_score(Objective score) {
    printf("{\"both_strict\":%d,\"strict_sides\":%d,\"clipped_margin\":%d,\"tied_sides\":%d}",
           score.both_strict, score.strict_sides, score.margin, score.tied_sides);
}

static void fit_fold(Fit &result, const Fit &baseline, const Fold &data, uint32_t fold) {
    const uint32_t points = uint32_t(data.points.size());
    const uint32_t triples = uint32_t(data.triples.size());
    const uint32_t contrasts = uint32_t(data.contrasts.size());
    if (points == 0 || triples == 0 || contrasts == 0) throw std::runtime_error("empty TRAIN fold");

    Device<Point> device_points(points);
    Device<Triple> device_triples(triples);
    Device<Contrast> device_pairs(contrasts);
    Device<Fit> device_fit(1);
    Device<uint16_t> slot_distances(size_t(points) * scope_heads * capacity);
    Device<uint16_t> near(size_t(points) * scope_heads);
    Device<uint16_t> without(points);
    Device<uint16_t> whole(size_t(points) * 2 * samples);
    Device<RivalTerm> terms(triples);
    Device<Move> device_moves(max_moves);
    Device<Point> changed_point(1);
    Device<Objective> device_scores(max_moves);
    const Geometry geometry{device_points.get(), points, slot_distances.get(), near.get(), without.get()};
    device_points.upload(data.points.data(), points);
    device_triples.upload(data.triples.data(), triples);
    device_pairs.upload(data.contrasts.data(), contrasts);
    device_fit.upload(&result, 1);
    initialize<<<dim3(blocks(points), scope_heads), threads>>>(geometry, device_fit.get(), fold);
    checked(cudaGetLastError());

    auto terms_for = [&](Slot slot) {
        prepare_terms<<<blocks(triples), threads>>>(geometry, device_triples.get(), triples, slot, terms.get());
        checked(cudaGetLastError());
    };
    auto evaluate = [&](Slot slot, const std::vector<Move> &moves) {
        const uint32_t count = uint32_t(moves.size());
        device_moves.upload(moves.data(), count);
        checked(cudaMemset(device_scores.get(), 0, count * sizeof(Objective)));
        score_moves<<<dim3(blocks(contrasts), count), threads>>>(geometry, terms.get(), device_pairs.get(),
            contrasts, slot, device_moves.get(), changed_point.get(), whole.get(), device_scores.get());
        checked(cudaGetLastError());
        std::vector<Objective> scores(count);
        device_scores.download(scores.data(), count);
        return scores;
    };
    const std::vector<Move> unchanged{{Point{}, -2, 0}};
    const Slot audit_slot{0, 0};
    terms_for(audit_slot);
    const Objective before = evaluate(audit_slot, unchanged).front();
    Objective best = before;
    std::vector<Slot> slots;
    for (uint32_t h = 0; h < scope_heads; ++h) {
        for (uint32_t s = 0; s < result.bank[fold][h].n; ++s) slots.push_back({h, s});
    }
    std::array<uint32_t, sweeps> accepted{};
    std::array<Objective, sweeps> sweep_score{};
    uint32_t tested = 0;
    for (uint32_t sweep = 0; sweep < sweeps; ++sweep) {
        std::sort(slots.begin(), slots.end(), [&](Slot a, Slot b) {
            const uint32_t a_key = slot_key(a), b_key = slot_key(b);
            const uint32_t a_rank = schedule_seed(fold, sweep, a_key), b_rank = schedule_seed(fold, sweep, b_key);
            return std::tie(a_rank, a_key) < std::tie(b_rank, b_key);
        });
        for (const Slot slot : slots) {
            auto &bank = result.bank[fold][slot.head];
            auto moves = plan_moves(data, bank, slot, schedule_seed(fold, sweep, slot_key(slot)));
            if (moves.empty()) continue;
            tested += uint32_t(moves.size());
            const auto whole_end = std::find_if(moves.begin(), moves.end(), [](const Move &move) {
                return move.dimension >= 0;
            });
            const auto whole_count = uint32_t(whole_end - moves.begin());
            prepare_without<<<blocks(points), threads>>>(geometry, slot, bank.n);
            checked(cudaGetLastError());
            terms_for(slot);
            if (whole_count != 0) {
                device_moves.upload(moves.data(), whole_count);
                evaluate_whole<<<dim3(blocks(points), whole_count), threads>>>(geometry, device_moves.get(), whole.get());
                checked(cudaGetLastError());
            }
            changed_point.upload(&bank.point[slot.index], 1);
            const auto scores = evaluate(slot, moves);
            uint32_t choice = missing;
            for (uint32_t m = 0; m < moves.size(); ++m) {
                if (scores[m].keys() > best.keys()) {
                    best = scores[m];
                    choice = m;
                }
            }
            if (choice == missing) continue;
            ++accepted[sweep];
            bank.point[slot.index] = moves[choice].point;
            changed_point.upload(&bank.point[slot.index], 1);
            apply_slot<<<blocks(points), threads>>>(geometry, slot, changed_point.get());
            checked(cudaGetLastError());
        }
        sweep_score[sweep] = best;
    }

    // Rebuild every distance from the selected stored points and rescore.
    device_fit.upload(&result, 1);
    initialize<<<dim3(blocks(points), scope_heads), threads>>>(geometry, device_fit.get(), fold);
    checked(cudaGetLastError());
    terms_for(audit_slot);
    const Objective after = evaluate(audit_slot, unchanged).front();
    if (after.keys() != best.keys() || after.tied_sides != best.tied_sides) {
        throw std::runtime_error("final native distance rescore differs from incrementally scored state");
    }
    uint32_t changed_slots[scope_heads]{}, changed_coordinates[scope_heads]{};
    for (uint32_t h = 0; h < scope_heads; ++h) {
        for (uint32_t s = 0; s < result.bank[fold][h].n; ++s) {
            const auto &after = result.bank[fold][h].point[s];
            const auto &before = baseline.bank[fold][h].point[s];
            changed_slots[h] += !same_point(before, after);
            for (uint32_t d = 0; d < dimensions; ++d) {
                changed_coordinates[h] += before.coordinate[d] != after.coordinate[d];
            }
        }
    }
    printf("{\"seed\":%u,\"fold\":%u,\"pairs\":%zu,\"unique_pair_signatures\":%u,"
           "\"compressed_points\":%u,\"compressed_tuples\":%u,\"tested_moves\":%u,"
           "\"accepted_by_sweep\":[%u,%u],\"changed_slots\":[%u,%u,%u],"
           "\"changed_coordinates\":[%u,%u,%u],\"before\":",
           fit_seed, fold, data.gold_samples.size(), contrasts, points, triples, tested,
           accepted[0], accepted[1], changed_slots[0], changed_slots[1], changed_slots[2],
           changed_coordinates[0], changed_coordinates[1], changed_coordinates[2]);
    print_score(before);
    printf(",\"after_sweep_one\":");
    print_score(sweep_score[0]);
    printf(",\"after\":");
    print_score(after);
    puts("}");
    if (fflush(stdout) != 0) throw std::runtime_error("cannot write objective log");
}

static void train(const char *baseline_path, const char *input_path, const char *output_path) {
    const Fit baseline = load_fit(baseline_path);
    validate_fit(baseline);
    const auto pairs = load_pairs(input_path);
    auto result = baseline;
    for (uint32_t fold = 0; fold < folds; ++fold) {
        fit_fold(result, baseline, filter_fold(pairs, fold), fold);
    }
    validate_fit(result);
    File output(output_path, "wbx");
    output.write(schema);
    for (const auto &fold : result.bank) {
        for (const auto &bank : fold) {
            output.write(bank.n);
            for (uint32_t i = 0; i < bank.n; ++i) {
                output.write(bank.origin[i]);
                output.write(bank.point[i]);
            }
        }
    }
    output.finish();
}

} // namespace scope_margin

int main(int argc, char **argv) {
    try {
        if (argc == 5 && argv[1] == std::string_view("fit")) {
            scope_margin::train(argv[2], argv[3], argv[4]);
        } else if (argc == 5 && argv[1] == std::string_view("rank")) {
            rank(argv[2], argv[3], argv[4]);
        } else {
            throw std::runtime_error("usage: scope-margin-device fit BASELINE PAIRS OUT | rank FIT QUERIES OUT");
        }
        return 0;
    } catch (const std::exception &error) {
        fprintf(stderr, "scope-margin-device: %s\n", error.what());
        return 1;
    }
}
