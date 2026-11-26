// The build imports the pinned fitter with only its command-line entry renamed.
#include "scope-margin-library.cuh"

namespace census {
struct Row {
    uint32_t start, count, gold;
};
struct Result {
    uint32_t gold_score, nearest_wrong, rank, gold_ties, winner, top_count, top_score;
};
struct Costs {
    uint32_t bank[3];
};

__global__ void point_costs(const Fit *fit, uint32_t fold, const Point *points,
                            uint32_t count, Costs *out) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    for (uint32_t h = 0; h < 3; ++h)
        out[i].bank[h] = nearest(points[i], fit->bank[fold][h]);
}

__global__ void tuple_costs(const Costs *points, const Triple *triples,
                            uint32_t count, uint32_t *out) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    const auto t = triples[i];
    out[i] = points[t.a].bank[0] + points[t.e].bank[1] + points[t.r].bank[2];
}

__global__ void compare_addresses(const Row *rows, const uint32_t *scores,
                                  uint32_t count, Result *out) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    const auto row = rows[i];
    const auto *cost = scores + row.start;
    Result result{cost[row.gold], missing, 1, 0, missing, 0, missing};
    for (uint32_t t = 0; t < row.count; ++t) {
        const auto value = cost[t];
        if (t != row.gold && value < result.nearest_wrong) result.nearest_wrong = value;
        if (value < result.gold_score) ++result.rank;
        if (value == result.gold_score) ++result.gold_ties;
        if (value < result.top_score) {
            result.top_score = value;
            result.winner = t;
            result.top_count = 1;
        } else if (value == result.top_score) {
            ++result.top_count;
        }
    }
    out[i] = result;
}

void run(const char *banks, const char *packet) {
    const Fit fit = load_fit(banks);
    scope_margin::validate_fit(fit);
    const auto pairs = scope_margin::load_pairs(packet);
    std::vector<Point> points;
    std::vector<Triple> triples;
    std::vector<Row> rows;
    constexpr uint32_t pooled = folds - 1;
    const auto unique = scope_margin::filter_fold(pairs, pooled).contrasts.size();
    for (const auto &pair : pairs) {
        for (const auto &side : pair.side) {
            const auto offset = uint32_t(points.size());
            rows.push_back({uint32_t(triples.size()), uint32_t(side.triples.size()), side.gold});
            points.insert(points.end(), side.points.begin(), side.points.end());
            for (const auto t : side.triples)
                triples.push_back({offset + t.a, offset + t.e, offset + t.r});
        }
    }
    Device<Fit> model(1);
    Device<Point> device_points(points.size());
    Device<Triple> device_triples(triples.size());
    Device<Row> device_rows(rows.size());
    Device<Costs> costs(points.size());
    Device<uint32_t> scores(triples.size());
    Device<Result> result(rows.size());
    model.upload(&fit, 1);
    device_points.upload(points.data(), points.size());
    device_triples.upload(triples.data(), triples.size());
    device_rows.upload(rows.data(), rows.size());
    constexpr uint32_t threads = 128;
    auto blocks = [](size_t n) { return (n + threads - 1) / threads; };
    point_costs<<<blocks(points.size()), threads>>>(model.get(), pooled, device_points.get(), points.size(), costs.get());
    checked(cudaGetLastError());
    tuple_costs<<<blocks(triples.size()), threads>>>(costs.get(), device_triples.get(), triples.size(), scores.get());
    checked(cudaGetLastError());
    compare_addresses<<<blocks(rows.size()), threads>>>(device_rows.get(), scores.get(), rows.size(), result.get());
    checked(cudaGetLastError());
    std::vector<Result> outcomes(rows.size());
    result.download(outcomes.data(), rows.size());
    for (size_t i = 0; i < rows.size(); ++i) {
        const auto row = rows[i];
        const auto r = outcomes[i];
        printf("{\"pair\":%zu,\"side\":%zu,\"family\":%u,\"fold\":%u,\"unique_paired_geometries\":%zu,"
               "\"tuples\":%u,\"gold\":%u,\"gold_cost\":%u,\"rival_cost\":%u,\"gap\":%d,"
               "\"rank\":%u,\"gold_ties\":%u,\"first_minimum\":%u,\"top_count\":%u,\"top_cost\":%u}\n",
               i / 2, i % 2, pairs[i / 2].family, pooled, unique, row.count, row.gold, r.gold_score,
               r.nearest_wrong, int(r.nearest_wrong) - int(r.gold_score), r.rank, r.gold_ties,
               r.winner, r.top_count, r.top_score);
    }
    if (fflush(stdout) != 0) throw std::runtime_error("cannot write census");
}
}

int main(int argc, char **argv) {
    try {
        if (argc != 3) throw std::runtime_error("usage: source-census FIT_WORDS PAIRS");
        census::run(argv[1], argv[2]);
    } catch (const std::exception &error) {
        fprintf(stderr, "source-census: %s\n", error.what());
        return 1;
    }
    return 0;
}
