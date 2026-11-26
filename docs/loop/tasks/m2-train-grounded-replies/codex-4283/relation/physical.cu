// The measured predecessor supplies the point, fitted-state ABI and integer distance.
#define main original_rank_main
#include "codex-4278/fit/device.cu"
#undef main

namespace relation {
struct Costs { uint32_t head[3]; };
static_assert(sizeof(Costs) == 12);
constexpr uint32_t max_points = 128;
constexpr uint32_t max_total_triples = 1U << 22;
constexpr uint32_t pooled = folds - 1;

__global__ void point_costs(const Fit *fit, const Candidate *points, uint32_t count, Costs *out) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    for (uint32_t h = 0; h < 3; ++h)
        out[i].head[h] = nearest(points[i].point, fit->bank[pooled][h]);
}

__global__ void tuple_costs(const Costs *points, const Triple *triples, uint32_t count, uint32_t *out) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    const auto t = triples[i];
    out[i] = points[t.a].head[0] + points[t.e].head[1] + points[t.r].head[2];
}

void score(const char *banks, const char *geometry, const char *output) {
    const Fit fit = load_fit(banks);
    File input(geometry, "rb");
    if (input.read<uint32_t>() != 1) throw std::runtime_error("unknown diagnostic geometry");
    const auto n = input.read<uint32_t>();
    if (n == 0 || n > 512) throw std::runtime_error("invalid diagnostic row count");
    std::vector<Candidate> points;
    std::vector<Triple> tuples;
    std::vector<Slice> point_rows, tuple_rows;
    for (uint32_t i = 0; i < n; ++i) {
        const auto count = input.read<uint32_t>();
        if (count < 3 || count > max_points) throw std::runtime_error("invalid diagnostic point count");
        const auto offset = uint32_t(points.size());
        point_rows.push_back({offset, count});
        for (uint32_t p = 0; p < count; ++p) points.push_back(input.read<Candidate>());
        const auto nt = input.read<uint32_t>();
        if (nt < 2 || nt > max_total_triples - tuples.size())
            throw std::runtime_error("invalid diagnostic tuple count");
        tuple_rows.push_back({uint32_t(tuples.size()), nt});
        for (uint32_t t = 0; t < nt; ++t) {
            auto v = input.read<Triple>();
            if (v.a >= count || v.e >= count || v.r >= count)
                throw std::runtime_error("invalid diagnostic tuple index");
            tuples.push_back({offset + v.a, offset + v.e, offset + v.r});
        }
    }
    input.end();
    Device<Fit> state(1);
    Device<Candidate> device_points(points.size());
    Device<Triple> device_tuples(tuples.size());
    Device<Costs> device_points_cost(points.size());
    Device<uint32_t> device_tuples_cost(tuples.size());
    state.upload(&fit, 1);
    device_points.upload(points.data(), points.size());
    device_tuples.upload(tuples.data(), tuples.size());
    constexpr uint32_t threads = 128;
    auto blocks = [](size_t count) { return (count + threads - 1) / threads; };
    point_costs<<<blocks(points.size()), threads>>>(state.get(), device_points.get(), points.size(), device_points_cost.get());
    checked(cudaGetLastError());
    tuple_costs<<<blocks(tuples.size()), threads>>>(device_points_cost.get(), device_tuples.get(), tuples.size(), device_tuples_cost.get());
    checked(cudaGetLastError());
    std::vector<Costs> point_result(points.size());
    std::vector<uint32_t> tuple_result(tuples.size());
    device_points_cost.download(point_result.data(), points.size());
    device_tuples_cost.download(tuple_result.data(), tuples.size());
    File out(output, "wbx");
    out.write(uint32_t(1));
    out.write(n);
    for (uint32_t i = 0; i < n; ++i) {
        out.write(point_rows[i].count);
        for (uint32_t p = 0; p < point_rows[i].count; ++p)
            out.write(point_result[point_rows[i].start + p]);
        out.write(tuple_rows[i].count);
        for (uint32_t t = 0; t < tuple_rows[i].count; ++t)
            out.write(tuple_result[tuple_rows[i].start + t]);
    }
    out.finish();
}
}

int main(int argc, char **argv) {
    try {
        if (argc != 4) throw std::runtime_error("usage: governor-relation-sm89 FIT GEOMETRY COSTS");
        relation::score(argv[1], argv[2], argv[3]);
    } catch (const std::exception &error) {
        fprintf(stderr, "governor-relation-sm89: %s\n", error.what());
        return 1;
    }
    return 0;
}
