#include <algorithm>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <vector>

#ifdef __CUDACC__
#include <cuda_runtime.h>
#define SHARED __host__ __device__
#else
#define SHARED
#endif

constexpr int Radius = 64;
constexpr int Width = 2 * Radius + 1;
constexpr int LossFloor = -32768;

struct Row {
    int site_start, site_end, anchor_start, anchor_end, gold, partner;
};

struct Fit {
    int wins;
    long long margin;
};

SHARED int magnitude(int value) {
    return value < 0 ? -value : value;
}

SHARED int score(Row row, const int *anchors, int site, int offset) {
    int best = LossFloor;
    for (int a = row.anchor_start; a < row.anchor_end; ++a) {
        const int candidate = -magnitude(site - anchors[a] - offset);
        if (candidate > best) best = candidate;
    }
    return best;
}

SHARED Fit measure(const Row *rows, const int *sites, const int *anchors,
                   int count, int offset, bool exchanged, unsigned *separable) {
    Fit out{};
    for (int r = 0; r < count; ++r) {
        const Row row = rows[r];
        const int target = exchanged ? row.partner : row.gold;
        const int foil = exchanged ? row.gold : row.partner;
        if (target < 0) continue;
        const int correct = score(row, anchors, sites[target], offset);
        const int partner = score(row, anchors, sites[foil], offset);
        int third = LossFloor;
        for (int i = row.site_start; i < row.site_end; ++i) {
            if (i == target || i == foil) continue;
            const int candidate = score(row, anchors, sites[i], offset);
            if (candidate > third) third = candidate;
        }
        const int strongest = third > partner ? third : partner;
        if (correct > strongest) {
            const unsigned arm = exchanged ? 2u : 1u;
#ifdef __CUDA_ARCH__
            atomicOr(&separable[r], arm);
#else
            separable[r] |= arm;
#endif
        }
        out.wins += correct > strongest;
        out.margin += correct - strongest;
    }
    return out;
}

#ifdef __CUDACC__
__global__ void fit_kernel(const Row *rows, const int *sites, const int *anchors,
                           int count, Fit *grid, unsigned *separable) {
    const int i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < 2 * Width)
        grid[i] = measure(rows, sites, anchors, count, i % Width - Radius, i >= Width, separable);
}

__global__ void score_kernel(const Row *rows, const int *sites, const int *anchors,
                             int count, int offset, int *output) {
    const int r = blockIdx.x * blockDim.x + threadIdx.x;
    if (r >= count) return;
    const Row row = rows[r];
    for (int i = row.site_start; i < row.site_end; ++i)
        output[i] = score(row, anchors, sites[i], offset);
}

void check(cudaError_t result) {
    if (result != cudaSuccess) {
        std::cerr << cudaGetErrorString(result) << '\n';
        std::exit(1);
    }
}

template<class T> T *transfer(const std::vector<T> &values) {
    T *device = nullptr;
    check(cudaMalloc(&device, std::max<size_t>(1, values.size()) * sizeof(T)));
    if (!values.empty())
        check(cudaMemcpy(device, values.data(), values.size() * sizeof(T), cudaMemcpyHostToDevice));
    return device;
}
#endif

int main(int argc, char **argv) {
    if (argc != 4) return 2;
    const std::string mode(argv[1]);
    const int offset = std::stoi(argv[3]);
    if ((mode != "fit" && mode != "score") || magnitude(offset) > Radius) return 2;
    std::ifstream input(argv[2]);
    int nr, ns, na;
    if (!(input >> nr >> ns >> na) || nr < 1 || nr > 4096
        || ns < 1 || ns > nr * 4096 || na < 0 || na > nr * 64) return 2;
    std::vector<Row> rows(nr);
    std::vector<int> sites(ns), anchors(na);
    int site_end = 0, anchor_end = 0;
    for (auto &row : rows) {
        if (!(input >> row.site_start >> row.site_end >> row.anchor_start >> row.anchor_end
                    >> row.gold >> row.partner)) return 2;
        if (row.site_start != site_end || row.site_end <= site_end || row.site_end > ns
            || row.site_end - site_end > 4096 || row.anchor_start != anchor_end
            || row.anchor_end < anchor_end || row.anchor_end > na || row.anchor_end - anchor_end > 64)
            return 2;
        site_end = row.site_end;
        anchor_end = row.anchor_end;
        const auto valid_site = [&](int i) { return i >= row.site_start && i < site_end; };
        if (mode == "fit" && (!valid_site(row.gold) || !valid_site(row.partner)
                             || row.gold == row.partner || row.site_end - row.site_start < 3))
            return 2;
        if (mode == "score" && (row.gold != -1 || row.partner != -1)) return 2;
    }
    if (site_end != ns || anchor_end != na) return 2;
    for (int &value : sites) if (!(input >> value) || value < 0 || value > 16384) return 2;
    for (int &value : anchors) if (!(input >> value) || value < 0 || value > 16384) return 2;
    std::string trailing;
    if (input >> trailing) return 2;
#ifdef __CUDACC__
    auto d_rows = transfer(rows);
    auto d_sites = transfer(sites);
    auto d_anchors = transfer(anchors);
#endif
    if (mode == "fit") {
        std::vector<Fit> grid(2 * Width);
        std::vector<unsigned> separable(nr);
#ifdef __CUDACC__
        auto device = transfer(grid);
        auto d_separable = transfer(separable);
        fit_kernel<<<(2 * Width + 127) / 128, 128>>>(d_rows, d_sites, d_anchors, nr, device, d_separable);
        check(cudaGetLastError());
        check(cudaMemcpy(grid.data(), device, grid.size() * sizeof(Fit), cudaMemcpyDeviceToHost));
        check(cudaMemcpy(separable.data(), d_separable, separable.size() * sizeof(unsigned), cudaMemcpyDeviceToHost));
        check(cudaFree(d_separable));
        check(cudaFree(device));
#else
        for (int i = 0; i < 2 * Width; ++i)
            grid[i] = measure(rows.data(), sites.data(), anchors.data(), nr, i % Width - Radius, i >= Width, separable.data());
#endif
        for (const auto cell : grid) std::cout << cell.wins << ' ' << cell.margin << '\n';
        for (const auto arms : separable) std::cout << "row " << arms << '\n';
    } else {
        std::vector<int> scores(ns);
#ifdef __CUDACC__
        auto device = transfer(scores);
        score_kernel<<<(nr + 127) / 128, 128>>>(d_rows, d_sites, d_anchors, nr, offset, device);
        check(cudaGetLastError());
        check(cudaMemcpy(scores.data(), device, scores.size() * sizeof(int), cudaMemcpyDeviceToHost));
        check(cudaFree(device));
#else
        for (const Row row : rows)
            for (int i = row.site_start; i < row.site_end; ++i)
                scores[i] = score(row, anchors.data(), sites[i], offset);
#endif
        for (const int value : scores) std::cout << value << '\n';
    }
#ifdef __CUDACC__
    check(cudaFree(d_rows));
    check(cudaFree(d_sites));
    check(cudaFree(d_anchors));
#endif
}
