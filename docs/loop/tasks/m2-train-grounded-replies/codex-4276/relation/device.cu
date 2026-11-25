// AOT fit and per-row replay over shared Rust clause relation projections.
#include <cuda_runtime.h>
#include "../../codex-4269/pair/window_pair.cuh"
#include <algorithm>
#include <array>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <map>
#include <stdexcept>
#include <string>
#include <vector>

namespace {
using namespace window_pair;
constexpr uint32_t N = 4096, FAMILIES = 8, THREADS = 128;
constexpr int CLIP = 64;
using Coords = std::array<int16_t, 64>;

struct Candidate { Pair pair; uint32_t slot; };
struct Row {
    uint32_t family, target, count;
    Candidate points[MAX_CANDIDATES];
};
struct Group { uint32_t family, wrapper, row[4]; };
struct Hit { uint32_t distance, slot; };
struct Rank { Hit hits[2]; uint32_t target; };
struct Origin { uint32_t row, slot; };
struct Point { Pair pair; Origin origin; };
struct Fit {
    uint32_t wins;
    int margin;
    uint32_t index;
};
static_assert(sizeof(Pair) == 128);
static_assert(sizeof(Rank) == 20);

void checked(cudaError_t status) {
    if (status != cudaSuccess) throw std::runtime_error(cudaGetErrorString(status));
}

template <class T> struct Device {
    T *data{};
    explicit Device(size_t count) { checked(cudaMalloc(&data, count * sizeof(T))); }
    ~Device() { cudaFree(data); }
    Device(const Device &) = delete;
    void upload(const T *src, size_t count) {
        checked(cudaMemcpy(data, src, count * sizeof(T), cudaMemcpyHostToDevice));
    }
    void download(T *dst, size_t count) const {
        checked(cudaMemcpy(dst, data, count * sizeof(T), cudaMemcpyDeviceToHost));
    }
};

__device__ Hit nearest(const Row &row, const Pair &point) {
    Hit best{ABSENT, ABSENT};
    for (uint32_t i = 0; i < row.count; ++i) {
        const Candidate &q = row.points[i];
        const uint32_t d = distance(q.pair.first, q.pair.second, point, ORDERED);
        if (d < best.distance || (d == best.distance && q.slot < best.slot)) best = {d, q.slot};
    }
    return best;
}

__global__ void distances(
    const Row *rows, const Point *points, uint32_t count, uint32_t n, uint32_t *output
) {
    const uint32_t p = blockIdx.x * blockDim.x + threadIdx.x;
    const uint32_t r = blockIdx.y;
    if (p < count && r < n) output[size_t(r) * count + p] = nearest(rows[r], points[p].pair).distance;
}

__host__ __device__ bool better(Fit a, Fit b) {
    if (a.index == ABSENT || b.index == ABSENT) return a.index != ABSENT;
    if (a.wins != b.wins) return a.wins > b.wins;
    if (a.margin != b.margin) return a.margin > b.margin;
    return a.index < b.index;
}

__device__ void add(Fit &fit, int margin) {
    fit.wins += margin > 0;
    fit.margin += max(-CLIP, min(CLIP, margin));
}

__global__ void search(
    const Group *groups, uint32_t group_count, const uint32_t *distance_table,
    uint32_t left_count, uint32_t right_count, Fit *block_picks
) {
    const uint32_t left = blockIdx.x;
    const uint32_t right = blockIdx.y * blockDim.x + threadIdx.x;
    const uint32_t count = left_count + right_count;
    Fit own{0, 0, ABSENT};
    if (right < right_count) {
        own.index = left * right_count + right;
        for (uint32_t i = 0; i < group_count; ++i) {
            const Group &group = groups[i];
            int margin = INT32_MAX;
            for (uint32_t q = 0; q < 4; ++q) {
                const uint32_t *row = distance_table + size_t(group.row[q]) * count;
                const int delta = int(row[left_count + right]) - int(row[left]);
                margin = min(margin, (q & 1) ? -delta : delta);
            }
            add(own, margin);
        }
    }
    __shared__ Fit best[THREADS];
    best[threadIdx.x] = own;
    __syncthreads();
    for (uint32_t step = THREADS / 2; step; step /= 2) {
        if (threadIdx.x < step && better(best[threadIdx.x + step], best[threadIdx.x])) {
            best[threadIdx.x] = best[threadIdx.x + step];
        }
        __syncthreads();
    }
    if (!threadIdx.x) block_picks[blockIdx.x * gridDim.y + blockIdx.y] = best[0];
}

__global__ void replay(const Row *rows, uint32_t n, const Pair *bank, bool full, Rank *ranks) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    const Row &row = rows[i];
    const Pair *points = bank + 2 * (full ? FAMILIES : row.family);
    Rank rank{{nearest(row, points[0]), nearest(row, points[1])}, ABSENT};
    if (rank.hits[0].distance != rank.hits[1].distance) {
        rank.target = rank.hits[1].distance < rank.hits[0].distance;
    }
    ranks[i] = rank;
}

void read(std::ifstream &file, void *dst, size_t size) {
    if (!file.read(reinterpret_cast<char *>(dst), size)) throw std::runtime_error("truncated projection");
}

std::vector<Row> read_rows(const char *path) {
    std::ifstream file(path, std::ios::binary);
    char magic[8];
    uint32_t count;
    read(file, magic, sizeof magic);
    read(file, &count, sizeof count);
    if (std::string(magic, 8) != "UORREL01" || count != N) {
        throw std::runtime_error("wrong projection envelope");
    }
    std::vector<Row> rows(count);
    for (Row &r : rows) {
        read(file, &r.family, sizeof r.family);
        read(file, &r.target, sizeof r.target);
        read(file, &r.count, sizeof r.count);
        if (r.family >= FAMILIES || r.target > 1 || r.count > MAX_CANDIDATES) {
            throw std::runtime_error("invalid relation row");
        }
        for (uint32_t j = 0; j < r.count; ++j) {
            auto &candidate = r.points[j];
            read(file, &candidate.slot, sizeof candidate.slot);
            read(file, &candidate.pair, sizeof candidate.pair);
            if (candidate.slot >= LIMIT) throw std::runtime_error("relation slot outside tape");
            for (const auto *feature : {&candidate.pair.first, &candidate.pair.second}) {
                for (const int16_t v : feature->words) {
                    if (v < -8 || v > 8) throw std::runtime_error("invalid relation coordinate");
                }
            }
        }
    }
    if (file.peek() != EOF) throw std::runtime_error("trailing relation rows");
    return rows;
}

std::vector<Group> read_groups(const char *path, const std::vector<Row> &rows) {
    std::ifstream file(path);
    std::vector<Group> groups;
    std::array<bool, N> seen{};
    uint32_t family, wrapper;
    std::array<std::array<uint32_t, 2>, FAMILIES> counts{};
    while (file >> family >> wrapper) {
        if (family >= FAMILIES || wrapper >= 2) throw std::runtime_error("invalid quartet");
        Group group{family, wrapper, {}};
        for (uint32_t j = 0; j < 4; ++j) {
            uint32_t &i = group.row[j];
            if (!(file >> i) || i >= N || seen[i] || rows[i].family != family ||
                rows[i].target != (j & 1)) throw std::runtime_error("invalid quartet identity");
            seen[i] = true;
        }
        groups.push_back(group);
        ++counts[family][wrapper];
    }
    if (groups.size() != N / 4) throw std::runtime_error("wrong group count");
    for (const auto &f : counts) {
        if (f[0] != 64 || f[1] != 64) throw std::runtime_error("wrong family/wrapper count");
    }
    return groups;
}

std::array<std::vector<Point>, 2> pool(const std::vector<Group> &groups, const std::vector<Row> &rows) {
    std::array<std::map<Coords, Point>, 2> unique;
    for (const auto &group : groups) {
        for (const uint32_t i : group.row) {
            const Row &row = rows[i];
            for (uint32_t j = 0; j < row.count; ++j) {
                const Candidate &candidate = row.points[j];
                Coords coordinates;
                std::copy_n(candidate.pair.first.words, 32, coordinates.begin());
                std::copy_n(candidate.pair.second.words, 32, coordinates.begin() + 32);
                const Point point{candidate.pair, {i, candidate.slot}};
                const auto [origin, inserted] = unique[row.target].try_emplace(coordinates, point);
                if (!inserted && std::tie(i, candidate.slot) <
                    std::tie(origin->second.origin.row, origin->second.origin.slot)) origin->second = point;
            }
        }
    }
    std::array<std::vector<Point>, 2> result;
    for (uint32_t label = 0; label < 2; ++label) {
        for (const auto &point : unique[label]) result[label].push_back(point.second);
        std::sort(result[label].begin(), result[label].end(), [](const Point &a, const Point &b) {
            return std::tie(a.origin.row, a.origin.slot) < std::tie(b.origin.row, b.origin.slot);
        });
    }
    return result;
}

void run(const char *projection, const char *group_data, const std::string &out) {
    const auto rows = read_rows(projection);
    const auto groups = read_groups(group_data, rows);
    Device<Row> gpu_rows(N);
    gpu_rows.upload(rows.data(), N);
    std::ofstream origins(out + "/origins.tsv");
    if (!origins) throw std::runtime_error("cannot write selected origins");
    std::array<Pair, 2 * (FAMILIES + 1)> bank;
    for (uint32_t fold = 0; fold <= FAMILIES; ++fold) {
        std::vector<Group> train;
        for (const auto &group : groups) {
            if (group.family != fold && std::all_of(std::begin(group.row), std::end(group.row),
                    [&](uint32_t i) { return rows[i].count > 0; })) train.push_back(group);
        }
        auto points = pool(train, rows);
        const uint32_t left = points[0].size(), right = points[1].size();
        if (!left || !right || left > N * MAX_CANDIDATES || right > N * MAX_CANDIDATES ||
            uint64_t(left) * right >= ABSENT) throw std::runtime_error("unsupported relation prototype pool");
        const uint32_t count = left + right;
        points[0].insert(points[0].end(), points[1].begin(), points[1].end());
        Device<Point> gpu_points(count);
        gpu_points.upload(points[0].data(), count);
        Device<uint32_t> table(size_t(N) * count);
        distances<<<dim3((count + THREADS - 1) / THREADS, N), THREADS>>>(
            gpu_rows.data, gpu_points.data, count, N, table.data);
        checked(cudaGetLastError());
        const uint32_t right_tiles = (right + THREADS - 1) / THREADS;
        Device<Group> gpu_groups(train.size());
        gpu_groups.upload(train.data(), train.size());
        std::vector<Fit> fits(size_t(left) * right_tiles);
        Device<Fit> gpu_fits(fits.size());
        search<<<dim3(left, right_tiles), THREADS>>>(
            gpu_groups.data, train.size(), table.data, left, right, gpu_fits.data);
        checked(cudaGetLastError());
        gpu_fits.download(fits.data(), fits.size());
        Fit selected{0, 0, ABSENT};
        for (const auto point : fits) {
            if (better(point, selected)) selected = point;
        }
        const Point choices[]{points[0][selected.index / right], points[1][selected.index % right]};
        for (uint32_t label = 0; label < 2; ++label) bank[2 * fold + label] = choices[label].pair;
        origins << fold << '\t' << choices[0].origin.row << '\t' << choices[0].origin.slot << '\t'
            << choices[1].origin.row << '\t' << choices[1].origin.slot << '\t'
            << train.size() << '\t' << left << '\t' << right << '\t'
            << selected.wins << '\t' << selected.margin << '\n';
    }
    if (!origins) throw std::runtime_error("failed to write origins");
    Device<Pair> gpu_bank(bank.size());
    gpu_bank.upload(bank.data(), bank.size());
    Device<Rank> gpu_ranks(N);
    std::vector<Rank> ranks(N);
    for (const bool full : {false, true}) {
        replay<<<(N + THREADS - 1) / THREADS, THREADS>>>(gpu_rows.data, N, gpu_bank.data, full, gpu_ranks.data);
        checked(cudaGetLastError());
        gpu_ranks.download(ranks.data(), ranks.size());
        const char *suffix = full ? "/full.tsv" : "/held.tsv";
        std::ofstream output(out + suffix);
        for (uint32_t i = 0; i < N; ++i) {
            const Rank &r = ranks[i];
            output << i << '\t' << r.hits[0].distance << '\t' << r.hits[1].distance << '\t'
                 << r.hits[0].slot << '\t' << r.hits[1].slot << '\t' << r.target << '\n';
        }
        if (!output) throw std::runtime_error("failed to write replay scores");
    }
}

__global__ void finite_check(Rank *output) {
    Row row{};
    row.count = 2;
    row.points[0].slot = 7;
    row.points[1].slot = 3;
    Pair point{};
    output[0] = Rank{{nearest(row, point), nearest(row, point)}, ABSENT};
    point.second.words[0] = -2;
    output[1] = Rank{{nearest(row, point), nearest(row, Pair{})}, 1};
    row.count = 0;
    output[2] = Rank{{nearest(row, point), nearest(row, point)}, ABSENT};
}

void finite() {
    Device<Rank> device(3);
    finite_check<<<1, 1>>>(device.data);
    checked(cudaGetLastError());
    Rank result[3];
    device.download(result, 3);
    if (result[0].hits[0].distance != 0 || result[0].hits[0].slot != 3 ||
        result[0].target != ABSENT || result[1].target != 1 ||
        result[1].hits[0].distance != 2 || result[1].hits[1].distance != 0 ||
        result[2].hits[0].distance != ABSENT || result[2].hits[1].slot != ABSENT) {
        throw std::runtime_error("failed relation distance, empty or tie control");
    }
    std::cout << "relation finite distance, earliest slot, tie, support controls PASS\n";
}
}

int main(int argc, char **argv) {
    try {
        if (argc == 2 && std::string(argv[1]) == "finite") finite();
        else if (argc == 4) run(argv[1], argv[2], argv[3]);
        else throw std::runtime_error("usage: relation-device finite | PROJECTION GROUPS OUTPUT");
        return 0;
    } catch (const std::exception &error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
