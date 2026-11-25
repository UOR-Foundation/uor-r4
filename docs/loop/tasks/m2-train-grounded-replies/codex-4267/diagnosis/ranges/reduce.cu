// Readback-only integer diagnostic for learner/device.cu and learner/src/packet.rs.
#include <cuda_runtime.h>
#include <algorithm>
#include <array>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

constexpr unsigned WINDOW_CAP = 128, LABELS = 4, BANKS = 5, WIDTHS = 5;
constexpr uint32_t ABSENT = UINT32_MAX;
struct Feature { int16_t coordinates[32]; };
struct Projection { uint32_t length; Feature slots[1 + 4 * WINDOW_CAP]; };
struct Prototype { Feature feature; uint32_t target, votes, row, slot; };
struct Bank { uint32_t width, count, minimum_recall, correct; Prototype points[LABELS]; };
struct Score { uint32_t target, distance, votes, classes[LABELS]; };
struct Range { uint32_t start, end; };
struct Masks { Range all, edit, invariant; };
struct Request { uint32_t row, bank, low, high; Masks masks; };
struct Result { uint32_t distances[3][2]; };
static_assert(sizeof(Feature) == 64 && sizeof(Projection) == 32836 &&
              sizeof(Bank) == 336 && sizeof(Score) == 28);

using Tape = std::vector<uint32_t>;
using PairMasks = std::array<Masks, 2>;

static Range intersecting(unsigned length, unsigned width, unsigned start, unsigned end) {
    if (start == end || length < width) return {};
    return {start >= width ? start - width + 1 : 0, std::min(end, length - width + 1)};
}

static PairMasks masks(unsigned width, const std::array<Tape, 2> &tapes,
                       const std::array<unsigned, 2> &length, bool witnessed) {
    PairMasks result{};
    for (unsigned i = 0; i < 2; ++i) {
        if (length[i] >= width) result[i].all = {0, length[i] - width + 1};
    }
    if (!witnessed) return result;
    const auto &a = tapes[0];
    const auto &b = tapes[1];
    const unsigned limit = std::min(a.size(), b.size());
    unsigned prefix = 0, suffix = 0;
    while (prefix < limit && a[prefix] == b[prefix]) ++prefix;
    while (suffix < limit - prefix &&
           a[a.size() - suffix - 1] == b[b.size() - suffix - 1]) ++suffix;
    if (prefix + suffix == limit) return result;
    const auto left = intersecting(length[0], width, prefix, length[0] - suffix);
    const auto right = intersecting(length[1], width, prefix, length[1] - suffix);
    if (left.end == left.start || right.end == right.start) return result;
    result[0].edit = left;
    result[1].edit = right;
    const unsigned need = std::max(left.end - left.start, right.end - right.start) + width - 1;
    if (prefix < need && suffix < need) return result;
    for (unsigned i = 0; i < 2; ++i) {
        const unsigned first = prefix >= need ? 0 : length[i] - suffix;
        result[i].invariant = {first, first + result[i].edit.end - result[i].edit.start};
    }
    return result;
}

__device__ uint32_t distance(const Feature &left, const Feature &right) {
    uint32_t total = 0;
    for (unsigned k = 0; k < 32; ++k) {
        const int32_t delta = static_cast<int32_t>(left.coordinates[k]) - right.coordinates[k];
        total += delta < 0 ? -delta : delta;
    }
    return total;
}

__global__ void reduce(const Projection *projections, const Bank *banks, const Request *requests,
                       Result *results, unsigned count) {
    const unsigned i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    const Request &request = requests[i];
    const Bank &bank = banks[request.bank];
    const Projection &projection = projections[request.row];
    const Range ranges[] = {request.masks.all, request.masks.edit, request.masks.invariant};
    Result &out = results[i];
    for (unsigned arm = 0; arm < 3; ++arm) {
        out.distances[arm][0] = out.distances[arm][1] = ABSENT;
        for (unsigned j = 0; j < bank.count; ++j) {
            const Prototype &point = bank.points[j];
            if (point.votes == 0 || (point.target != request.low && point.target != request.high)) continue;
            uint32_t &best = out.distances[arm][point.target == request.high];
            for (unsigned slot = ranges[arm].start; slot < ranges[arm].end; ++slot) {
                const auto d = distance(point.feature, projection.slots[1 + (bank.width - 1) * WINDOW_CAP + slot]);
                if (d < best) best = d;
            }
        }
    }
}

static void check(cudaError_t err) {
    if (err != cudaSuccess) throw std::runtime_error(cudaGetErrorString(err));
}

template<class T> class Device {
    T *ptr = nullptr;
public:
    explicit Device(size_t n) { check(cudaMalloc(&ptr, n * sizeof(T))); }
    Device(const Device &) = delete;
    Device &operator=(const Device &) = delete;
    ~Device() { cudaFree(ptr); }
    T *data() const { return ptr; }
    void upload(const std::vector<T> &values) {
        check(cudaMemcpy(ptr, values.data(), values.size() * sizeof(T), cudaMemcpyHostToDevice));
    }
    void download(std::vector<T> &values) {
        check(cudaMemcpy(values.data(), ptr, values.size() * sizeof(T), cudaMemcpyDeviceToHost));
    }
};

static std::vector<Result> run(const std::vector<Projection> &projections, const std::vector<Bank> &banks,
                               const std::vector<Request> &requests) {
    if (requests.empty()) throw std::runtime_error("empty reduction");
    Device<Projection> projected(projections.size());
    Device<Bank> fitted(banks.size());
    Device<Request> tasks(requests.size());
    Device<Result> results(requests.size());
    projected.upload(projections);
    fitted.upload(banks);
    tasks.upload(requests);
    reduce<<<(requests.size() + 63) / 64, 64>>>(projected.data(), fitted.data(), tasks.data(),
                                                 results.data(), requests.size());
    check(cudaGetLastError());
    std::vector<Result> output(requests.size());
    results.download(output);
    return output;
}

static void require(bool yes, const char *reason) {
    if (!yes) throw std::runtime_error(reason);
}

static bool original(const Result &result, const Score &expected, unsigned low, unsigned high) {
    return result.distances[0][0] == expected.classes[low] &&
           result.distances[0][1] == expected.classes[high];
}

static void finite() {
    auto test = [](unsigned w, Tape a, Tape b) {
        return masks(w, {a, b}, {static_cast<unsigned>(a.size()), static_cast<unsigned>(b.size())}, true);
    };
    const auto paired = test(1, {9, 1, 7}, {9, 2, 7});
    require(paired[0].edit.start == 1 && paired[0].edit.end == 2 &&
            paired[0].invariant.start == 0 && paired[0].invariant.end == 1, "positive interval");
    const auto no_witness = masks(1, {Tape{9, 1, 7}, Tape{9, 2, 7}}, {3, 3}, false);
    require(no_witness[0].all.end == 3 && no_witness[1].all.end == 3 &&
            no_witness[0].edit.end == 0 && no_witness[1].invariant.end == 0,
            "missing physical witness keeps the unrestricted checks");
    const auto same = test(1, {9, 1, 7}, {9, 1, 7});
    require(same[0].edit.end == 0 && same[1].edit.end == 0, "identical interval");
    const auto inserted = test(2, {9, 1, 7}, {9, 1, 5, 7});
    require(inserted[0].edit.end == 0 && inserted[1].edit.end == 0, "pure insertion interval");
    const auto multi = test(2, {9, 1, 42, 7, 8}, {9, 2, 42, 6, 8});
    require(multi[0].edit.start == 0 && multi[0].edit.end == 4 &&
            multi[0].invariant.end == 0, "multiple edits and unavailable control");
    const auto suffix = test(2, {1, 8, 8, 8}, {2, 3, 8, 8, 8});
    require(suffix[0].edit.start == 0 && suffix[0].edit.end == 1 &&
            suffix[1].edit.start == 0 && suffix[1].edit.end == 2 &&
            suffix[0].invariant.start == 1 && suffix[0].invariant.end == 2 &&
            suffix[1].invariant.start == 2 && suffix[1].invariant.end == 4, "suffix and clipped asymmetric control");
    std::vector<Projection> p(2);
    p[0].length = p[1].length = 3;
    p[0].slots[2].coordinates[0] = 2;
    p[1].slots[2].coordinates[0] = 8;
    Bank bank{};
    bank.width = 1;
    bank.count = 2;
    bank.points[0].votes = bank.points[1].votes = 1;
    bank.points[1].target = 2;
    bank.points[1].feature.coordinates[0] = 10;
    Bank tie = bank;
    tie.points[1].feature.coordinates[0] = 0;
    Bank missing = bank;
    missing.points[1].votes = 0;
    const auto result = run(p, {bank, tie, missing},
                            {{0,0,0,2,paired[0]}, {1,0,0,2,paired[1]}, {0,1,0,2,paired[0]}, {0,2,0,2,paired[0]}});
    require(result[0].distances[0][0] == 0 && result[0].distances[0][1] == 8 &&
            result[1].distances[0][0] == 0 && result[1].distances[0][1] == 2 &&
            result[0].distances[1][0] == 2 && result[0].distances[1][1] == 8 &&
            result[1].distances[1][0] == 8 && result[1].distances[1][1] == 2 &&
            result[0].distances[2][0] == 0 && result[0].distances[2][1] == 10 &&
            result[1].distances[2][0] == 0 && result[1].distances[2][1] == 10,
            "edited-only finite switch");
    require(result[2].distances[0][0] == 0 && result[2].distances[0][1] == 0 &&
            result[3].distances[0][1] == ABSENT, "tie and missing support");
    const Score expected{0, 0, 1, {0, ABSENT, 8, ABSENT}};
    require(original(result[0], expected, 0, 2) && !original(result[1], expected, 0, 2),
            "original score mismatch refusal");
    std::cout << "finite alignment, restricted CUDA minima, and negative comparisons passed\n";
}

template<class T> static std::vector<T> read(std::istream &in, size_t count) {
    std::vector<T> result(count);
    require(static_cast<bool>(in.read(reinterpret_cast<char *>(result.data()), count * sizeof(T))),
            "truncated saved packet");
    return result;
}

struct Pair { std::string id, family; unsigned fold, bank, row[2], witnessed[2]; };
static Tape tape(std::istream &input) {
    std::string field;
    Tape tokens;
    require(static_cast<bool>(std::getline(input, field, '\t')), "truncated tape field");
    if (field == "-") return tokens;
    std::istringstream values(field);
    for (uint32_t value; values >> value;) tokens.push_back(value);
    require(values.eof() && !tokens.empty(), "invalid tape IDs");
    return tokens;
}

static void spent(const char *task_path, const char *projection_path, const char *fit_path) {
    constexpr unsigned FOLDS = 8, TEACHERS = 1024, PAIRS = 512;
    std::ifstream projected(projection_path, std::ios::binary), fitted(fit_path, std::ios::binary), tasks(task_path);
    require(projected && fitted && tasks, "missing spent TRAIN input");
    const auto projections = read<Projection>(projected, TEACHERS);
    const auto all_banks = read<Bank>(fitted, (FOLDS + 1) * BANKS * (1 + WIDTHS));
    const auto scores = read<Score>(fitted, TEACHERS * BANKS);
    require(projected.peek() == EOF && fitted.peek() == EOF, "unexpected packet trailer");
    std::vector<Pair> pairs;
    std::vector<Request> requests;
    std::array<std::array<unsigned, TEACHERS>, 2> used{};
    for (std::string line; std::getline(tasks, line);) {
        std::istringstream fields(line);
        Pair pair{};
        fields >> pair.id >> pair.family >> pair.fold >> pair.bank >> pair.row[0] >> pair.row[1]
               >> pair.witnessed[0] >> pair.witnessed[1];
        require(fields && fields.get() == '\t' && pair.fold < FOLDS && pair.bank >= 2 &&
                pair.bank < BANKS && pair.row[0] != pair.row[1] &&
                pair.witnessed[0] == pair.witnessed[1], "invalid pair record");
        const std::array<Tape, 2> tapes{tape(fields), tape(fields)};
        require(fields.peek() == EOF, "unexpected task trailer");
        const unsigned index = pair.fold * BANKS + pair.bank;
        const Bank &bank = all_banks[index];
        require(bank.width > 0 && bank.width < WIDTHS && bank.count <= LABELS, "invalid fixed phase bank");
        std::array<unsigned, 2> length{};
        for (unsigned side = 0; side < 2; ++side) {
            require(pair.row[side] < TEACHERS && pair.witnessed[side] <= 1 &&
                    ++used[pair.bank != 2][pair.row[side]] == 1, "invalid or duplicated TRAIN row");
            length[side] = projections[pair.row[side]].length;
            require(length[side] <= WINDOW_CAP &&
                    (tapes[side].size() == length[side]),
                    "projection length differs from independently framed TRAIN tape");
        }
        const auto ranges = masks(bank.width, tapes, length, pair.witnessed[0] && pair.witnessed[1]);
        for (unsigned side = 0; side < 2; ++side) {
            requests.push_back({pair.row[side], index, pair.bank == 4 ? 2u : 0u, pair.bank == 3 ? 1u : pair.bank == 2 ? 2u : 3u, ranges[side]});
        }
        pairs.push_back(pair);
    }
    require(pairs.size() == PAIRS, "incomplete issued pair coverage");
    const auto output = run(projections, all_banks, requests);
    for (unsigned i = 0; i < requests.size(); ++i) {
        const auto &req = requests[i];
        const auto &pair = pairs[i / 2];
        if (!original(output[i], scores[req.row * BANKS + pair.bank], req.low, req.high)) {
            throw std::runtime_error("original score differs for " + pair.id + ", TRAIN row " + std::to_string(req.row));
        }
    }
    for (unsigned i = 0; i < requests.size(); ++i) {
        const auto &req = requests[i];
        const auto &pair = pairs[i / 2];
        std::cout << pair.id << '\t' << pair.family << '\t' << (pair.bank == 2 ? "role" : "release")
                  << '\t' << i % 2 << '\t' << (pair.witnessed[0] && pair.witnessed[1])
                  << '\t' << req.row << '\t' << all_banks[req.bank].width;
        for (const Range &range : {req.masks.all, req.masks.edit, req.masks.invariant}) {
            std::cout << '\t' << range.start << '\t' << range.end;
        }
        for (const auto &distances : output[i].distances) {
            std::cout << '\t' << distances[0] << '\t' << distances[1];
        }
        std::cout << '\n';
    }
}

int main(int argc, char **argv) {
    try {
        if (argc == 2 && std::string(argv[1]) == "finite") finite();
        else if (argc == 4) spent(argv[1], argv[2], argv[3]);
        else throw std::runtime_error("usage: reduce finite | TASKS PROJECTIONS FIT_WORDS");
        return 0;
    } catch (const std::exception &e) {
        std::cerr << e.what() << '\n';
        return 1;
    }
}
