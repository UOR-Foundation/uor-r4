// Integer Cl(0,6) prototype fitting and source-addressed nearest readback.
// Input and output words are native little-endian coordinates/addresses.
#include <cuda_runtime.h>
#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <stdexcept>
#include <string_view>
#include <vector>

constexpr uint32_t missing = UINT32_MAX;
constexpr uint32_t schema = 1;
constexpr uint32_t heads = 7;
constexpr uint32_t folds = 9;
constexpr uint32_t capacity = 32;
constexpr uint32_t dimensions = 96;
constexpr uint32_t seed = 4278;
constexpr uint32_t bound = 4096;

struct Point { int16_t coordinate[dimensions]; };
struct Observation { uint32_t family, head; Point point; };
struct Bank { uint32_t n, origin[capacity]; Point point[capacity]; };
struct Fit { Bank bank[folds][heads]; };
struct Candidate { uint32_t start, end; Point point; };
struct Triple { uint32_t a, e, r; };
struct Slice { uint32_t start, count; };
struct Query { uint32_t fold, point, count, triple, n_triples, group; };
struct Trials { uint32_t word[116]; };

static_assert(sizeof(Point) == 192);
static_assert(sizeof(Observation) == 200);
static_assert(sizeof(Candidate) == 200);
static_assert(sizeof(Triple) == 12);

__device__ uint32_t distance(const Point &a, const Point &b) {
    uint32_t sum = 0;
    for (uint32_t i = 0; i < dimensions; ++i) {
        const int delta = int(a.coordinate[i]) - int(b.coordinate[i]);
        sum += static_cast<uint32_t>(delta < 0 ? -delta : delta);
    }
    return sum;
}

__device__ uint32_t priority(uint32_t index) {
    return (index ^ seed) * 2654435761U;
}

__global__ void fit_banks(const Observation *points, const uint32_t *source_indices,
                          const Slice *groups, Fit *fit) {
    const auto group = groups[blockIdx.x];
    if (threadIdx.x != 0 || group.count == 0) return;
    auto &bank = fit->bank[blockIdx.x / heads][blockIdx.x % heads];
    const auto *indices = source_indices + group.start;
    uint32_t choice = 0;
    uint32_t least_loss = missing;
    for (uint32_t p = 0; p < group.count; ++p) {
        uint32_t loss = 0;
        for (uint32_t q = 0; q < group.count; ++q) {
            loss += distance(points[indices[p]].point, points[indices[q]].point);
        }
        if (loss < least_loss || (loss == least_loss && priority(indices[p]) < priority(indices[choice]))) {
            choice = p;
            least_loss = loss;
        }
    }
    bank.n = 0;
    for (;;) {
        const auto ordinal = indices[choice];
        bank.origin[bank.n] = ordinal;
        bank.point[bank.n++] = points[ordinal].point;
        if (bank.n == capacity) break;
        uint32_t farthest = 0;
        for (uint32_t p = 0; p < group.count; ++p) {
            uint32_t nearest = missing;
            for (uint32_t j = 0; j < bank.n; ++j) {
                const auto d = distance(points[indices[p]].point, bank.point[j]);
                nearest = nearest < d ? nearest : d;
            }
            if (nearest > farthest || (nearest != 0 && nearest == farthest && priority(indices[p]) < priority(indices[choice]))) {
                farthest = nearest;
                choice = p;
            }
        }
        if (farthest == 0) break;
    }
}

__device__ uint32_t nearest(const Point &point, const Bank &bank) {
    uint32_t best = missing;
    for (uint32_t i = 0; i < bank.n; ++i) {
        const uint32_t value = distance(point, bank.point[i]);
        best = best < value ? best : value;
    }
    return best;
}

struct Rank {
    uint32_t best = missing, rival = missing, index = missing;

    __device__ void offer(uint32_t candidate, uint32_t value) {
        if (value < best) {
            rival = best;
            best = value;
            index = candidate;
        } else if (value < rival) {
            rival = value;
        }
    }

    __device__ uint32_t status() const {
        return best == missing ? 3 : (best == rival ? 2 : 1);
    }

    __device__ void write(uint32_t *out) const {
        out[0] = status();
        out[1] = best;
        out[2] = rival;
    }
};

__device__ void action(const Fit &fit, const Candidate *points, Slice group, uint32_t fold,
                       uint32_t head, uint32_t *out, uint32_t *target) {
    Rank rank;
    uint32_t witnesses[2] = {missing, missing};
    for (uint32_t class_id = 0; class_id < 2; ++class_id) {
        uint32_t best = missing;
        for (uint32_t i = 0; i < group.count; ++i) {
            const auto index = group.start + i;
            const auto d = nearest(points[index].point, fit.bank[fold][head + class_id]);
            if (d < best) {
                best = d;
                witnesses[class_id] = index;
            }
        }
        rank.offer(class_id, best);
    }
    rank.write(out);
    if (rank.status() == 1) {
        const auto p = points[witnesses[rank.index]];
        out[3] = p.start;
        out[4] = p.end;
        *target = rank.index;
    }
}

__global__ void replay(const Fit *fit, const Query *queries, uint32_t n,
                       const Candidate *scope, const Triple *triples, const Slice *groups,
                       const Candidate *actions, Trials *output) {
    const uint32_t q = blockIdx.x * blockDim.x + threadIdx.x;
    if (q >= n) return;
    const auto row = queries[q];
    const auto *terms = scope + row.point;
    uint32_t dist[128][3];
    for (uint32_t i = 0; i < row.count; ++i) {
        for (uint32_t h = 0; h < 3; ++h) {
            dist[i][h] = nearest(terms[i].point, fit->bank[row.fold][h]);
        }
    }
    Rank rank;
    for (uint32_t i = 0; i < row.n_triples; ++i) {
        const auto t = triples[row.triple + i];
        rank.offer(i, dist[t.a][0] + dist[t.e][1] + dist[t.r][2]);
    }
    for (uint32_t mode = 0; mode < 4; ++mode) {
        uint32_t *record = output[q].word + 29 * mode;
        for (uint32_t k = 0; k < 29; ++k) record[k] = missing;
        uint32_t group = row.group + row.count;
        if (mode < 2) {
            rank.write(record);
            if (rank.status() != 1) {
                record[9] = mode == 1 ? 0 : 3;
                record[18] = mode == 1 ? 0 : 3;
                continue;
            }
            const auto t = triples[row.triple + rank.index];
            const uint32_t address[3] = {t.a, t.e, t.r};
            for (uint32_t k = 0; k < 3; ++k) {
                record[3 + 2 * k] = terms[address[k]].start;
                record[4 + 2 * k] = terms[address[k]].end;
            }
            group = row.group + t.r;
        } else {
            record[0] = 0;
        }
        if (mode == 0 || mode == 2) {
            action(*fit, actions, groups[group], row.fold, 3, record + 9, record + 27);
        } else {
            record[9] = 0;
        }
        if (mode == 0 || mode == 3) {
            action(*fit, actions, groups[group], row.fold, 5, record + 18, record + 28);
        } else {
            record[18] = 0;
        }
    }
}

static void checked(cudaError_t status) {
    if (status != cudaSuccess) throw std::runtime_error(cudaGetErrorString(status));
}

template<typename T>
class Device {
    T *ptr;
public:
    explicit Device(size_t count) : ptr(nullptr) {
        checked(cudaMalloc(&ptr, std::max<size_t>(count, 1) * sizeof(T)));
    }
    ~Device() { cudaFree(ptr); }
    Device(const Device &) = delete;
    Device &operator=(const Device &) = delete;
    T *get() const { return ptr; }
    void upload(const T *src, size_t count) {
        if (count != 0) checked(cudaMemcpy(ptr, src, count * sizeof(T), cudaMemcpyHostToDevice));
    }
    void download(T *dst, size_t count) {
        if (count != 0) checked(cudaMemcpy(dst, ptr, count * sizeof(T), cudaMemcpyDeviceToHost));
    }
};

class File {
    FILE *file;
public:
    File(const char *path, const char *mode) : file(fopen(path, mode)) {
        if (file == nullptr) throw std::runtime_error(path);
    }
    ~File() { if (file != nullptr) fclose(file); }
    File(const File &) = delete;
    File &operator=(const File &) = delete;
    template<typename T> T read() {
        T value;
        if (fread(&value, sizeof(value), 1, file) != 1) throw std::runtime_error("truncated packet");
        return value;
    }
    template<typename T> void write(const T &value) {
        if (fwrite(&value, sizeof(value), 1, file) != 1) throw std::runtime_error("cannot write device result");
    }
    void end() {
        if (fgetc(file) != EOF || ferror(file)) throw std::runtime_error("trailing packet data");
    }
    void finish() {
        FILE *opened = file;
        file = nullptr;
        if (fclose(opened) != 0) throw std::runtime_error("cannot flush device result");
    }
};

static const Fit load_fit(const char *path) {
    File in(path, "rb");
    if (in.read<uint32_t>() != schema) throw std::runtime_error("unknown fit schema");
    Fit fit{};
    for (auto &fold: fit.bank) for (auto &bank: fold) {
        bank.n = in.read<uint32_t>();
        if (bank.n == 0 || bank.n > capacity) throw std::runtime_error("fit bank exceeds bounds");
        for (uint32_t i = 0; i < bank.n; ++i) {
            bank.origin[i] = in.read<uint32_t>();
            bank.point[i] = in.read<Point>();
        }
    }
    in.end();
    return fit;
}

static void fit(const char *input, const char *output) {
    File file(input, "rb");
    if (file.read<uint32_t>() != schema) throw std::runtime_error("unknown observation schema");
    const uint32_t n = file.read<uint32_t>();
    if (n == 0 || n > bound) throw std::runtime_error("observation count exceeds bounds");
    std::vector<Observation> points;
    points.reserve(n);
    for (uint32_t i = 0; i < n; ++i) {
        const auto p = file.read<Observation>();
        if (p.family >= folds - 1 || p.head >= heads) throw std::runtime_error("invalid observation");
        for (auto x: p.point.coordinate) if (x < -64 || x > 64) throw std::runtime_error("invalid coordinate");
        points.push_back(p);
    }
    file.end();
    std::array<Slice, folds * heads> groups{};
    std::vector<uint32_t> indices;
    for (uint32_t fold = 0; fold < folds; ++fold) for (uint32_t head = 0; head < heads; ++head) {
        const auto start = uint32_t(indices.size());
        for (uint32_t i = 0; i < n; ++i) {
            if (points[i].family != fold && points[i].head == head) indices.push_back(i);
        }
        if (indices.size() == start) throw std::runtime_error("missing training class after family exclusion");
        groups[fold * heads + head] = {start, uint32_t(indices.size()) - start};
    }
    Device<Observation> device_points(points.size());
    Device<uint32_t> device_indices(indices.size());
    Device<Slice> device_groups(groups.size());
    Device<Fit> device_fit(1);
    device_points.upload(points.data(), points.size());
    device_indices.upload(indices.data(), indices.size());
    device_groups.upload(groups.data(), groups.size());
    fit_banks<<<folds * heads, 1>>>(device_points.get(), device_indices.get(), device_groups.get(), device_fit.get());
    checked(cudaGetLastError());
    Fit result{};
    device_fit.download(&result, 1);
    File out(output, "wbx");
    out.write(schema);
    for (const auto &fold : result.bank) for (const auto &bank : fold) {
        out.write(bank.n);
        for (uint32_t i = 0; i < bank.n; ++i) {
            out.write(bank.origin[i]);
            out.write(bank.point[i]);
        }
    }
    out.finish();
}

static void rank(const char *fit_file, const char *input, const char *output) {
    const Fit trained = load_fit(fit_file);
    File file(input, "rb");
    if (file.read<uint32_t>() != schema) throw std::runtime_error("unknown replay schema");
    const uint32_t n = file.read<uint32_t>();
    if (n == 0 || n > 640) throw std::runtime_error("query count exceeds bounds");
    std::vector<Query> queries;
    std::vector<Candidate> scope, actions;
    std::vector<Triple> triples;
    std::vector<Slice> groups;
    for (uint32_t i = 0; i < n; ++i) {
        const auto fold = file.read<uint32_t>();
        const auto count = file.read<uint32_t>();
        if (fold >= folds || count > 128) throw std::runtime_error("invalid query fold or scope point count");
        const auto start = uint32_t(scope.size());
        for (uint32_t p = 0; p < count; ++p) scope.push_back(file.read<Candidate>());
        const auto n_triples = file.read<uint32_t>();
        if (n_triples > 2 * 128 * 128 * 128) throw std::runtime_error("too many physical scope triples");
        const auto triple_start = uint32_t(triples.size());
        for (uint32_t t = 0; t < n_triples; ++t) {
            const auto triple = file.read<Triple>();
            if (triple.a >= count || triple.e >= count || triple.r >= count) throw std::runtime_error("scope candidate out of range");
            triples.push_back(triple);
        }
        queries.push_back({fold, start, count, triple_start, n_triples, uint32_t(groups.size())});
        for (uint32_t g = 0; g <= count; ++g) {
            const auto length = file.read<uint32_t>();
            if (length > 128) throw std::runtime_error("too many post-heading clauses");
            groups.push_back({uint32_t(actions.size()), length});
            for (uint32_t c = 0; c < length; ++c) actions.push_back(file.read<Candidate>());
        }
    }
    file.end();
    Device<Fit> device_fit(1);
    Device<Query> device_queries(queries.size());
    Device<Candidate> device_scope(scope.size()), device_actions(actions.size());
    Device<Triple> device_triples(triples.size());
    Device<Slice> device_groups(groups.size());
    Device<Trials> device_trials(n);
    device_fit.upload(&trained, 1);
    device_queries.upload(queries.data(), queries.size());
    device_scope.upload(scope.data(), scope.size());
    device_actions.upload(actions.data(), actions.size());
    device_triples.upload(triples.data(), triples.size());
    device_groups.upload(groups.data(), groups.size());
    replay<<<(n + 31) / 32, 32>>>(device_fit.get(), device_queries.get(), n,
        device_scope.get(), device_triples.get(), device_groups.get(), device_actions.get(), device_trials.get());
    checked(cudaGetLastError());
    std::vector<Trials> result(n);
    device_trials.download(result.data(), result.size());
    File out(output, "wbx");
    for (const auto &row : result) out.write(row);
    out.finish();
}

int main(int argc, char **argv) {
    try {
        if (argc == 4 && argv[1] == std::string_view("fit")) {
            fit(argv[2], argv[3]);
        } else if (argc == 5 && argv[1] == std::string_view("rank")) {
            rank(argv[2], argv[3], argv[4]);
        } else {
            throw std::runtime_error("usage: bound-device fit OBSERVATIONS OUTPUT | rank FIT QUERIES OUTPUT");
        }
        return 0;
    } catch (const std::exception &e) {
        fprintf(stderr, "bound-device: %s\n", e.what());
        return 1;
    }
}
