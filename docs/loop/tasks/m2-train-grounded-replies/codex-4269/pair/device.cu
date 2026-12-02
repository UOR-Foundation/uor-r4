// Reuse the bounded CUDA buffer and exclusive evidence writer from #4265.
#define main original_learner_main
#include "../../codex-4265/learner/device.cu"
#undef main

#include "window_pair.cuh"

namespace pair_fit {
using window_pair::Bank;
using window_pair::Feature;
using window_pair::GAP;
using window_pair::LIMIT;
using window_pair::MAX_CANDIDATES;
using window_pair::Pair;
using window_pair::Prototype;
using window_pair::Score;
constexpr uint32_t MISSING = window_pair::ABSENT;
constexpr uint32_t MAX_ROWS = 4096, MAX_FAMILIES = 32;
constexpr uint32_t THREADS = 128, TARGETS = 4, MODES = 3;

struct Row { uint32_t family, admission, role, length; Feature windows[LIMIT]; };
struct Origin { Prototype point; uint32_t row, slot; };
struct Choice { int64_t contrast; uint32_t within, candidate, support; };
static_assert(sizeof(Origin) == 144);

__host__ __device__ uint32_t target_of(uint32_t index) {
    return index < 2 ? index : 2 * (index - 2);
}
__device__ uint32_t label(const Row &row, uint32_t index) {
    return index < 2 ? row.admission : row.role;
}

__global__ void read_distances(const Row *rows, uint32_t count, uint16_t *matrix) {
    const uint32_t candidate = blockIdx.x * blockDim.x + threadIdx.x;
    if (candidate >= count * MAX_CANDIDATES) return;
    const Row &source = rows[candidate / MAX_CANDIDATES];
    const Row &query = rows[blockIdx.y];
    const uint32_t index = candidate % MAX_CANDIDATES;
    uint16_t closest = UINT16_MAX;
    if (index < window_pair::candidate_count(source.length)) {
        const uint32_t slot = window_pair::candidate_slot(source.length, index);
        const Pair point{source.windows[slot], source.windows[slot + GAP]};
        for (uint32_t q = 0; q < window_pair::candidate_count(query.length); ++q) {
            const uint32_t start = window_pair::candidate_slot(query.length, q);
            const auto d = window_pair::distance(query.windows[start], query.windows[start + GAP],
                                                 point, window_pair::ORDERED);
            if (d < closest) closest = static_cast<uint16_t>(d);
        }
    }
    matrix[static_cast<size_t>(blockIdx.y) * count * MAX_CANDIDATES + candidate] = closest;
}

__device__ bool better(Choice a, Choice b) {
    if (a.candidate == MISSING) return false;
    if (b.candidate == MISSING) return true;
    if (a.contrast != b.contrast) return a.contrast < b.contrast;
    if (a.within != b.within) return a.within < b.within;
    return a.candidate < b.candidate;
}

__global__ void choose(const Row *rows, uint32_t count, const uint16_t *matrix, Origin *result) {
    const uint32_t fold = blockIdx.x;
    const uint32_t excluded = fold == 0 ? MISSING : fold - 1;
    const uint32_t target = target_of(blockIdx.y);
    __shared__ Choice bests[THREADS];
    Choice best{INT64_MAX, MISSING, MISSING, 0};
    const uint32_t columns = count * MAX_CANDIDATES;
    for (uint32_t c = threadIdx.x; c < columns; c += THREADS) {
        const Row &source = rows[c / MAX_CANDIDATES];
        if (source.family == excluded || label(source, blockIdx.y) != target ||
            c % MAX_CANDIDATES >= window_pair::candidate_count(source.length)) continue;
        uint32_t within = 0, against = 0, same_count = 0, other_count = 0;
        for (uint32_t q = 0; q < count; ++q) {
            const uint32_t y = label(rows[q], blockIdx.y);
            if (rows[q].family == excluded || y == MISSING) continue;
            const uint16_t d = matrix[static_cast<size_t>(q) * columns + c];
            if (d == UINT16_MAX) continue;
            if (y == target) {
                within += d;
                ++same_count;
            } else {
                against += d;
                ++other_count;
            }
        }
        const int64_t contrast = static_cast<int64_t>(within) * other_count
                               - static_cast<int64_t>(against) * same_count;
        const Choice choice{contrast, within, c, same_count};
        if (same_count && other_count && better(choice, best)) best = choice;
    }
    bests[threadIdx.x] = best;
    for (uint32_t stride = THREADS / 2; stride > 0; stride /= 2) {
        __syncthreads();
        if (threadIdx.x < stride && better(bests[threadIdx.x + stride], bests[threadIdx.x])) {
            bests[threadIdx.x] = bests[threadIdx.x + stride];
        }
    }
    if (threadIdx.x != 0 || bests[0].candidate == MISSING) return;
    const uint32_t row = bests[0].candidate / MAX_CANDIDATES;
    const Row &source = rows[row];
    const uint32_t slot = window_pair::candidate_slot(source.length, bests[0].candidate % MAX_CANDIDATES);
    result[fold * TARGETS + blockIdx.y] = {
        {{source.windows[slot], source.windows[slot + GAP]}, target, bests[0].support}, row, slot};
}

__global__ void predict(const Row *rows, uint32_t count, const Origin *origin,
                        bool excluded, Score *scores) {
    const uint32_t index = blockIdx.x * blockDim.x + threadIdx.x;
    if (index >= count) return;
    const Row &row = rows[index];
    const uint32_t fold = excluded ? row.family + 1 : 0;
    for (uint32_t bank = 0; bank < 2; ++bank) {
        const Origin *points = origin + fold * TARGETS + bank * 2;
        const Bank input{{points[0].point, points[1].point}};
        for (uint32_t mode = 0; mode < MODES; ++mode) {
            scores[(index * 2 + bank) * MODES + mode] =
                window_pair::score(input, row.windows, row.length, static_cast<window_pair::Mode>(mode));
        }
    }
}

std::vector<Row> input_rows(const char *path, bool fit) {
    std::ifstream input(path, std::ios::binary);
    const uint32_t count = read<uint32_t>(input, 1)[0];
    if (count == 0 || count > MAX_ROWS) throw std::runtime_error("invalid row count");
    std::vector<Row> rows(count);
    for (Row &row : rows) {
        const auto header = read<uint32_t>(input, 4);
        row.family = header[0];
        row.admission = header[1];
        row.role = header[2];
        row.length = header[3];
        if (row.length > LIMIT ||
            (fit && (row.family >= MAX_FAMILIES || row.admission > 1 ||
                (row.role != MISSING && (row.admission != 1 || (row.role != 0 && row.role != 2))))) ||
            (!fit && (row.family != MISSING || row.admission != MISSING || row.role != MISSING))) {
            throw std::runtime_error("invalid pair row");
        }
        const auto features = read<Feature>(input, row.length);
        for (size_t i = 0; i < features.size(); ++i) {
            for (const auto value : features[i].words) {
                if (value < -2 || value > 2) throw std::runtime_error("invalid width-one coordinate");
            }
            row.windows[i] = features[i];
        }
    }
    if (input.peek() != EOF) throw std::runtime_error("trailing pair packet bytes");
    return rows;
}

void run(const char *command, const char *input, const char *model, const char *output) {
    const bool fit = std::strcmp(command, "fit") == 0;
    if (!fit && std::strcmp(command, "score") != 0) throw std::runtime_error("unknown pair operation");
    const auto rows = input_rows(input, fit);
    const uint32_t count = rows.size();
    DeviceArray<Row> device_rows(count);
    device_rows.upload(rows);
    uint32_t folds = 1;
    if (fit) {
        for (const Row &row : rows) {
            if (row.family + 2 > folds) folds = row.family + 2;
        }
    }
    DeviceArray<Origin> points(folds * TARGETS);
    if (fit) {
        const uint32_t columns = count * MAX_CANDIDATES;
        DeviceArray<uint16_t> distance(static_cast<size_t>(count) * columns);
        read_distances<<<dim3((columns + THREADS - 1) / THREADS, count), THREADS>>>(
            device_rows.data(), count, distance.data());
        checked(cudaGetLastError(), "launch pair distance table");
        points.clear();
        choose<<<dim3(folds, TARGETS), THREADS>>>(device_rows.data(), count, distance.data(), points.data());
        checked(cudaGetLastError(), "launch pair medoid fit");
        const auto fitted = points.download();
        for (const Origin &origin : fitted) {
            if (origin.point.votes == 0) throw std::runtime_error("pair fold lacks target support");
        }
        write_new(model, fitted);
    } else {
        std::ifstream weights(model, std::ios::binary);
        const auto frozen = read<Origin>(weights, TARGETS);
        if (weights.peek() != EOF) throw std::runtime_error("trailing pair model bytes");
        points.upload(frozen);
    }
    DeviceArray<Score> scores(static_cast<size_t>(count) * 2 * MODES);
    predict<<<(count + THREADS - 1) / THREADS, THREADS>>>(
        device_rows.data(), count, points.data(), fit, scores.data());
    checked(cudaGetLastError(), "launch pair scoring");
    write_new(output, scores.download());
}
} // namespace pair_fit

int main(int argc, char **argv) {
    try {
        if (argc != 5) throw std::runtime_error("usage: pair-cuda fit|score INPUT MODEL SCORES");
        pair_fit::run(argv[1], argv[2], argv[3], argv[4]);
        return 0;
    } catch (const std::exception &error) {
        std::fprintf(stderr, "%s\n", error.what());
        return 1;
    }
}
