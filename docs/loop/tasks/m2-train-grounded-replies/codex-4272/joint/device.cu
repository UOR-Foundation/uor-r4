// Joint and matched independent fits over the frozen native instruction readers.
#include <cuda_runtime.h>
#include <algorithm>
#include <array>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <map>
#include <set>
#include <stdexcept>
#include <string>
#include <vector>
#include "../../codex-4269/pair/window_pair.cuh"

using window_pair::Feature;
using window_pair::Pair;
constexpr uint32_t absent = UINT32_MAX;
constexpr uint32_t families = 8, heads = 4, quota = 16;
constexpr uint32_t limit = 128, threads = 128;
constexpr int clip = 64;

struct Row {
    uint32_t family, admission, role, route, witness, first_count, third_count;
    Feature first[limit], third[limit - 2];
};
struct Origin { uint32_t row, offset; };
struct Candidate { Pair point; Origin origin; };
struct Contrast { uint32_t first, second; };
struct Hit { uint32_t distance, slot; };
struct Rank { Hit hit[2]; uint32_t target; };
struct Joint { uint32_t wins; int margin; };
struct Independent { int64_t difference, within; };
struct Selection { uint32_t index; Joint joint; Independent independent; };
struct Fit {
    std::array<Candidate, 2> chosen;
    std::array<uint32_t, 2> indices;
    uint32_t support;
    Joint objective;
};
using Fits = std::array<std::array<Fit, heads>, families + 1>;
using Pairs = std::array<std::vector<Contrast>, heads>;
using Coords = std::array<int16_t, 64>;

__host__ __device__ uint32_t target(uint32_t head, uint32_t side) {
    return head == 1 ? side * 2 : (head < 2 ? side : (head - 2) * 2 + side);
}

__device__ Hit nearest(const Row &row, const Pair &point, uint32_t head) {
    Hit best{absent, absent};
    const bool ordered = head < 2;
    const uint32_t count = ordered ? window_pair::candidate_count(row.first_count) : row.third_count;
    for (uint32_t i = 0; i < count; ++i) {
        const uint32_t slot = ordered ? window_pair::candidate_slot(row.first_count, i) : i;
        const uint32_t d = ordered
            ? window_pair::distance(row.first[slot], row.first[slot + window_pair::GAP], point,
                                    window_pair::ORDERED)
            : window_pair::l1(row.third[slot], point.first);
        if (d < best.distance) best = {d, slot};
    }
    return best;
}

__global__ void distances(const Row *rows, const Candidate *points, uint32_t count,
                          const Contrast *pairs, uint32_t head, uint32_t *output) {
    const uint32_t candidate = blockIdx.x * blockDim.x + threadIdx.x;
    const uint32_t side = blockIdx.y & 1;
    const Contrast pair = pairs[blockIdx.y / 2];
    if (candidate < count) {
        const Row &row = rows[side ? pair.second : pair.first];
        output[blockIdx.y * count + candidate] = nearest(row, points[candidate].point, head).distance;
    }
}

__device__ Joint joint_cost(const uint32_t *matrix, uint32_t points, uint32_t contrasts,
                            uint32_t left, uint32_t right) {
    Joint score{};
    for (uint32_t i = 0; i < contrasts; ++i) {
        const uint32_t *first = matrix + 2 * i * points;
        const uint32_t *second = first + points;
        const int a = int(first[right]) - int(first[left]);
        const int b = int(second[left]) - int(second[right]);
        const int margin = min(a, b);
        score.wins += uint32_t(margin > 0);
        score.margin += max(-clip, min(clip, margin));
    }
    return score;
}

__global__ void joint_costs(const uint32_t *matrix, uint32_t left_count, uint32_t right_count,
                            uint32_t contrasts, Joint *output) {
    const uint32_t right = blockIdx.x * blockDim.x + threadIdx.x;
    if (right < right_count) {
        const uint32_t left = blockIdx.y;
        output[left * right_count + right] = joint_cost(
            matrix, left_count + right_count, contrasts, left, left_count + right);
    }
}

__global__ void independent_costs(const uint32_t *matrix, uint32_t left_count, uint32_t count,
                                  uint32_t contrasts, Independent *output) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    const uint32_t side = uint32_t(i >= left_count);
    int64_t within = 0, between = 0;
    for (uint32_t pair = 0; pair < contrasts; ++pair) {
        within += matrix[(2 * pair + side) * count + i];
        between += matrix[(2 * pair + (side ^ 1)) * count + i];
    }
    output[i] = {within - between, within};
}

__device__ bool better(Selection a, Selection b, bool joint) {
    if (a.index == absent || b.index == absent) return a.index != absent;
    if (joint) {
        if (a.joint.wins != b.joint.wins) return a.joint.wins > b.joint.wins;
        if (a.joint.margin != b.joint.margin) return a.joint.margin > b.joint.margin;
    } else {
        if (a.independent.difference != b.independent.difference) {
            return a.independent.difference < b.independent.difference;
        }
        if (a.independent.within != b.independent.within) return a.independent.within < b.independent.within;
    }
    return a.index < b.index;
}

__global__ void select(const Joint *joint, const Independent *independent, uint32_t a,
                       uint32_t b, Selection *output) {
    const uint32_t t = threadIdx.x;
    const bool joint_search = blockIdx.x == 0;
    const uint32_t start = blockIdx.x == 2 ? a : 0;
    const uint32_t count = joint_search ? a * b : (blockIdx.x == 1 ? a : b);
    __shared__ Selection best[threads];
    Selection winner{absent, {}, {}};
    for (uint32_t i = t; i < count; i += threads) {
        const uint32_t index = start + i;
        Selection candidate{index, {}, {}};
        if (joint_search) candidate.joint = joint[index];
        else candidate.independent = independent[index];
        if (better(candidate, winner, joint_search)) winner = candidate;
    }
    best[t] = winner;
    __syncthreads();
    for (uint32_t step = threads / 2; step > 0; step /= 2) {
        if (t < step && better(best[t + step], best[t], joint_search)) best[t] = best[t + step];
        __syncthreads();
    }
    if (!t) output[blockIdx.x] = best[0];
}

__global__ void read_control(const Joint *costs, uint32_t a, uint32_t b, Selection *selected) {
    selected[1].joint = costs[selected[1].index * b + selected[2].index - a];
}

__global__ void rank(const Row *rows, uint32_t count, const uint32_t *folds, const Pair *banks,
                     Rank *output) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count * heads) return;
    const uint32_t head = i % heads;
    const uint32_t row = i / heads;
    const Pair *points = banks + (folds[row] * heads + head) * 2;
    Rank answer{{nearest(rows[row], points[0], head), nearest(rows[row], points[1], head)}, absent};
    const uint32_t a = answer.hit[0].distance, b = answer.hit[1].distance;
    if (a != b) answer.target = target(head, uint32_t(b < a));
    output[i] = answer;
}

void checked(cudaError_t status) {
    if (status != cudaSuccess) throw std::runtime_error(cudaGetErrorString(status));
}

template<class T> class Device {
    T *pointer = nullptr;
public:
    explicit Device(size_t size) { checked(cudaMalloc(&pointer, sizeof(T) * size)); }
    ~Device() { cudaFree(pointer); }
    Device(const Device &) = delete;
    Device &operator=(const Device &) = delete;
    T *get() { return pointer; }
    void upload(const std::vector<T> &items) {
        checked(cudaMemcpy(pointer, items.data(), items.size() * sizeof(T), cudaMemcpyHostToDevice));
    }
    void download(std::vector<T> &items) {
        checked(cudaMemcpy(items.data(), pointer, items.size() * sizeof(T), cudaMemcpyDeviceToHost));
    }
};

template<class T> void read(std::istream &input, T &value) {
    if (!input.read(reinterpret_cast<char *>(&value), sizeof(value))) {
        throw std::runtime_error("truncated projection packet");
    }
}

void read_features(std::ifstream &file, uint32_t &count, Feature *points, uint32_t max,
                   int magnitude) {
    read(file, count);
    if (count > max) throw std::runtime_error("projection exceeds the served bound");
    for (uint32_t i = 0; i < count; ++i) {
        read(file, points[i]);
        for (int16_t x : points[i].words) {
            if (x < -magnitude || x > magnitude) throw std::runtime_error("invalid coordinate");
        }
    }
}

std::vector<Row> load_rows(const char *pair_path, const char *ending_path, bool train) {
    std::ifstream first(pair_path, std::ios::binary), third(ending_path, std::ios::binary);
    uint32_t count, ending_count;
    read(first, count);
    read(third, ending_count);
    if (!count || count != ending_count || count > 8192) throw std::runtime_error("invalid row census");
    std::vector<Row> rows(count);
    for (Row &row : rows) {
        uint32_t ending_family;
        read(first, row.family);
        read(first, row.admission);
        read(first, row.role);
        read_features(first, row.first_count, row.first, limit, 2);
        read(third, ending_family);
        read(third, row.route);
        read(third, row.witness);
        read_features(third, row.third_count, row.third, limit - 2, 6);
        const bool bad_train = train && (row.family >= families || row.admission > 1 ||
            (row.role != 0 && row.role != 2 && row.role != absent) ||
            (row.route >= heads && row.route != absent));
        const bool bad_mask = !train && (row.family != absent || row.admission != absent ||
                                      row.role != absent || row.route != absent || row.witness != 0);
        if (row.family != ending_family || row.witness > 1 || bad_train || bad_mask) {
            throw std::runtime_error("projection metadata mismatch");
        }
    }
    const auto eof = std::char_traits<char>::eof();
    if (first.peek() != eof || third.peek() != eof) throw std::runtime_error("trailing projection data");
    return rows;
}

uint32_t label(const Row &row, uint32_t head) {
    if (head == 0) return row.admission;
    if (head == 1) return row.admission == 1 ? row.role : absent;
    return row.admission == 1 ? row.route : absent;
}

bool usable(const Row &row, uint32_t head) {
    return head < 2 ? window_pair::candidate_count(row.first_count) > 0
                    : row.witness == 1 && row.third_count > 0;
}

Pairs load_pairs(const char *path, const std::vector<Row> &rows) {
    std::ifstream file(path);
    Pairs pairs;
    std::array<std::set<uint32_t>, heads> seen;
    uint32_t head;
    Contrast p;
    while (file >> head) {
        if (!(file >> p.first >> p.second) || head >= heads || p.first >= rows.size() ||
            p.second >= rows.size() || rows[p.first].family != rows[p.second].family ||
            label(rows[p.first], head) != target(head, 0) || label(rows[p.second], head) != target(head, 1) ||
            !seen[head].insert(p.first).second || !seen[head].insert(p.second).second) {
            throw std::runtime_error("invalid or repeated contrast rows");
        }
        pairs[head].push_back(p);
    }
    if (!file.eof()) throw std::runtime_error("malformed contrast TSV");
    for (const auto &head_pairs : pairs) {
        if (head_pairs.empty()) throw std::runtime_error("missing head contrasts");
    }
    return pairs;
}

Coords key(const Pair &point) {
    Coords coords;
    std::copy_n(point.first.words, 32, coords.begin());
    std::copy_n(point.second.words, 32, coords.begin() + 32);
    return coords;
}

bool origin_order(const Candidate &a, const Candidate &b) {
    return a.origin.row != b.origin.row ? a.origin.row < b.origin.row : a.origin.offset < b.origin.offset;
}

std::vector<Candidate> collect(const std::vector<Row> &rows, const std::vector<Contrast> &contrasts,
                               uint32_t side, uint32_t head) {
    std::vector<uint32_t> ordinals;
    for (const Contrast &p : contrasts) ordinals.push_back(side ? p.second : p.first);
    std::sort(ordinals.begin(), ordinals.end());
    std::array<std::set<Coords>, families> seen;
    std::vector<Candidate> unique;
    for (uint32_t i : ordinals) {
        const Row &row = rows[i];
        const uint32_t count = head < 2 ? window_pair::candidate_count(row.first_count) : row.third_count;
        for (uint32_t j = 0; j < count; ++j) {
            const uint32_t slot = head < 2 ? window_pair::candidate_slot(row.first_count, j) : j;
            const Pair point = head < 2
                ? Pair{row.first[slot], row.first[slot + window_pair::GAP]}
                : Pair{row.third[slot], {}};
            if (seen[row.family].insert(key(point)).second) unique.push_back({point, {i, slot}});
        }
    }
    return unique;
}

void sample(const std::vector<Candidate> &input, size_t budget, std::vector<Candidate> &output) {
    const size_t count = std::min(input.size(), budget);
    for (size_t i = 0; i < count; ++i) output.push_back(input[i * input.size() / count]);
}

std::vector<Candidate> balance(const std::vector<Row> &rows, const std::vector<Candidate> &own,
                               const std::vector<Candidate> &opposed) {
    std::set<Coords> opposite;
    for (const Candidate &candidate : opposed) opposite.insert(key(candidate.point));
    std::array<std::array<std::vector<Candidate>, 2>, families> by_family;
    for (const Candidate &candidate : own) {
        const uint32_t family = rows[candidate.origin.row].family;
        by_family[family][opposite.count(key(candidate.point))].push_back(candidate);
    }
    std::vector<Candidate> selected;
    for (const auto &groups : by_family) {
        sample(groups[0], quota, selected);
        sample(groups[1], quota - std::min<size_t>(groups[0].size(), quota), selected);
    }
    std::sort(selected.begin(), selected.end(), origin_order);
    std::set<Coords> seen;
    std::vector<Candidate> unique;
    for (const Candidate &candidate : selected) {
        if (seen.insert(key(candidate.point)).second) unique.push_back(candidate);
    }
    return unique;
}

std::ofstream create(const std::string &path) {
    if (std::ifstream(path).good()) throw std::runtime_error("output already exists: " + path);
    std::ofstream out(path);
    out.exceptions(std::ios::badbit | std::ios::failbit);
    return out;
}

void fit_head(const std::vector<Row> &rows, Device<Row> &device_rows,
              const std::vector<Contrast> &pairs, uint32_t fold, uint32_t head,
              Fit &joint, Fit &independent, std::ostream &receipt, std::ostream &pool) {
    std::vector<Contrast> eligible;
    std::array<uint32_t, families> family_support{}, family_total{};
    uint32_t unavailable = 0;
    for (const Contrast &p : pairs) {
        const uint32_t family = rows[p.first].family;
        if (family == fold) continue;
        ++family_total[family];
        if (!usable(rows[p.first], head) || !usable(rows[p.second], head)) {
            ++unavailable;
            continue;
        }
        eligible.push_back(p);
        ++family_support[family];
    }
    const uint32_t n = eligible.size();
    if (!n) throw std::runtime_error("fold has no supported contrasts");
    const auto left = collect(rows, eligible, 0, head);
    const auto right = collect(rows, eligible, 1, head);
    auto points = balance(rows, left, right);
    const auto other = balance(rows, right, left);
    const uint32_t a = points.size(), b = other.size(), all = a + b;
    if (!a || !b) throw std::runtime_error("fold has an empty class pool");
    points.insert(points.end(), other.begin(), other.end());
    for (uint32_t i = 0; i < all; ++i) {
        const Origin origin = points[i].origin;
        const bool right_class = i >= a;
        pool << fold << '\t' << head << '\t' << right_class << '\t'
             << (right_class ? i - a : i) << '\t' << origin.row << '\t' << origin.offset << '\n';
    }

    Device<Contrast> dp(n);
    Device<Candidate> dc(all);
    Device<uint32_t> dd(size_t{2} * n * all);
    Device<Joint> dj(a * b);
    Device<Independent> di(all);
    Device<Selection> picked(3);
    dp.upload(eligible);
    dc.upload(points);
    distances<<<dim3((all + threads - 1) / threads, 2 * n), threads>>>(
        device_rows.get(), dc.get(), all, dp.get(), head, dd.get());
    checked(cudaGetLastError());
    joint_costs<<<dim3((b + threads - 1) / threads, a), threads>>>(dd.get(), a, b, n, dj.get());
    checked(cudaGetLastError());
    independent_costs<<<(all + threads - 1) / threads, threads>>>(dd.get(), a, all, n, di.get());
    checked(cudaGetLastError());
    select<<<3, threads>>>(dj.get(), di.get(), a, b, picked.get());
    checked(cudaGetLastError());
    read_control<<<1, 1>>>(dj.get(), a, b, picked.get());
    checked(cudaGetLastError());
    std::vector<Selection> selections(3);
    picked.download(selections);

    const uint32_t j = selections[0].index, ia = selections[1].index, ib = selections[2].index;
    const uint32_t jl = j / b, jr = j % b;
    joint = {{points[jl], points[a + jr]}, {jl, jr}, n, selections[0].joint};
    independent = {{points[ia], points[ib]}, {ia, ib - a}, n, selections[1].joint};
    receipt << fold << '\t' << head << '\t' << n << '\t' << unavailable << '\t' << a << '\t' << b
            << '\t' << jl << '\t' << jr << '\t' << joint.objective.wins << '\t' << joint.objective.margin
            << '\t' << ia << '\t' << ib - a << '\t' << independent.objective.wins
            << '\t' << independent.objective.margin << '\t' << selections[1].independent.difference
            << '\t' << selections[2].independent.difference;
    for (uint32_t support : family_support) receipt << '\t' << support;
    for (uint32_t total : family_total) receipt << '\t' << total;
    receipt << '\n';
}

void finite_objective() {
    constexpr uint32_t a = 3, b = 3, n = 3, all = a + b;
    Device<uint32_t> dm(2 * n * all);
    Device<Joint> dj(a * b);
    Device<Independent> di(all);
    Device<Selection> selected(3);
    auto check = [&](const std::vector<uint32_t> &matrix, uint32_t row_major_joint,
                     uint32_t left, uint32_t right, Joint joint, Joint control) {
        dm.upload(matrix);
        joint_costs<<<dim3(1, a), threads>>>(dm.get(), a, b, n, dj.get());
        checked(cudaGetLastError());
        independent_costs<<<1, threads>>>(dm.get(), a, all, n, di.get());
        checked(cudaGetLastError());
        select<<<3, threads>>>(dj.get(), di.get(), a, b, selected.get());
        checked(cudaGetLastError());
        read_control<<<1, 1>>>(dj.get(), a, b, selected.get());
        checked(cudaGetLastError());
        std::vector<Selection> result(3);
        selected.download(result);
        if (result[0].index != row_major_joint || result[1].index != left || result[2].index != right ||
            result[0].joint.wins != joint.wins || result[0].joint.margin != joint.margin ||
            result[1].joint.wins != control.wins || result[1].joint.margin != control.margin) {
            throw std::runtime_error("finite joint, control, clipping or tie check failed");
        }
    };
    // The joint candidate wins twice despite a lower clipped sum. The single
    // independent win includes an exact zero margin and misses another side.
    check({
        199, 142, 113, 160, 21, 20,
        71, 111, 116, 159, 82, 195,
        163, 16, 51, 51, 2, 82,
        103, 2, 91, 57, 197, 17,
        21, 8, 45, 77, 157, 46,
        189, 26, 187, 103, 10, 39,
    }, 8, 2, 3, {2, -32}, {1, -11});
    check(std::vector<uint32_t>(2 * n * all, 0), 0, 0, 3, {}, {});
}

void feature(std::ostream &out, const Feature &point) {
    out << '[';
    for (uint32_t i = 0; i < 32; ++i) {
        if (i) out << ',';
        out << point.words[i];
    }
    out << ']';
}

void entry(std::ostream &out, const Fit &fit, uint32_t head) {
    out << "{\"points\":[";
    for (uint32_t side = 0; side < 2; ++side) {
        if (side) out << ',';
        out << "{\"target\":" << target(head, side) << ",\"votes\":" << fit.support
            << ",\"pair\":{\"first\":";
        feature(out, fit.chosen[side].point.first);
        out << ",\"second\":";
        feature(out, fit.chosen[side].point.second);
        out << "}}";
    }
    out << "]}";
}

void write_banks(const std::string &out, const Fits &fits) {
    auto witnesses = create(out + "/origins.tsv");
    auto endings = create(out + "/ending.json");
    auto ending_words = create(out + "/ending.json.words");
    const uint32_t folds = fits.size();
    ending_words.write(reinterpret_cast<const char *>(&folds), sizeof(folds));
    endings << '[';
    for (uint32_t fold = 0; fold < fits.size(); ++fold) {
        const auto &heads_fit = fits[fold];
        auto banks = create(out + (fold == families ? "/banks.json" : "/fold-" + std::to_string(fold) + "-banks.json"));
        banks << "{\"admission\":";
        entry(banks, heads_fit[0], 0);
        banks << ",\"role\":";
        entry(banks, heads_fit[1], 1);
        banks << "}\n";
        if (fold) endings << ',';
        endings << "\n{\"fold\":" << fold << ",\"banks\":[";
        for (uint32_t head = 2; head < heads; ++head) {
            if (head != 2) endings << ',';
            const Fit &fit = heads_fit[head];
            endings << "{\"width\":3,\"prototypes\":[";
            for (uint32_t side = 0; side < 2; ++side) {
                if (side) endings << ',';
                endings << "{\"target\":" << target(head, side) << ",\"votes\":" << fit.support << ",\"feature\":";
                const Candidate &candidate = fit.chosen[side];
                feature(endings, candidate.point.first);
                endings << '}';
                ending_words.write(reinterpret_cast<const char *>(&candidate.point.first), sizeof(Feature));
                const uint32_t suffix[] = {fit.support, candidate.origin.row, candidate.origin.offset};
                ending_words.write(reinterpret_cast<const char *>(suffix), sizeof(suffix));
            }
            endings << "]}";
        }
        endings << "],\"fit_witnesses\":[";
        for (uint32_t head = 0; head < heads; ++head) {
            const Fit &fit = heads_fit[head];
            for (uint32_t side = 0; side < 2; ++side) {
                const Origin p = fit.chosen[side].origin;
                witnesses << fold << '\t' << head << '\t' << side << '\t' << p.row << '\t' << p.offset << '\n';
                if (head < 2) continue;
                if (head != 2 || side) endings << ',';
                endings << '[' << p.row << ',' << p.offset << ']';
            }
        }
        endings << "]}";
    }
    endings << "\n]\n";
}

void score_rows(const std::vector<Row> &rows, Device<Row> &device_rows, const Fits &fits,
                const std::string &output, bool train) {
    std::vector<Pair> points;
    for (const auto &fold : fits) for (const Fit &fit : fold) {
        for (const Candidate &candidate : fit.chosen) points.push_back(candidate.point);
    }
    std::vector<uint32_t> folds;
    for (const Row &row : rows) folds.push_back(train ? row.family : families);
    const uint32_t count = rows.size();
    Device<uint32_t> df(count);
    Device<Pair> db(points.size());
    Device<Rank> result(count * heads);
    df.upload(folds);
    db.upload(points);
    rank<<<(count * heads + threads - 1) / threads, threads>>>(
        device_rows.get(), count, df.get(), db.get(), result.get());
    checked(cudaGetLastError());
    std::vector<Rank> scores(count * heads);
    result.download(scores);
    auto out = create(output);
    for (uint32_t i = 0; i < count; ++i) {
        for (uint32_t head = 0; head < heads; ++head) {
            const Rank &s = scores[i * heads + head];
            out << i << '\t' << folds[i] << '\t' << head << '\t' << s.target;
            for (Hit h : s.hit) out << '\t' << h.distance << '\t' << h.slot;
            out << '\n';
        }
    }
}

void train(const char *first, const char *third, const char *contrasts, const std::string &out) {
    const auto rows = load_rows(first, third, true);
    const auto pairs = load_pairs(contrasts, rows);
    finite_objective();
    std::cout << "finite objective: signed clipping, strict wins, independent control, and ties passed" << std::endl;
    Device<Row> device_rows(rows.size());
    device_rows.upload(rows);
    Fits joint, independent;
    auto receipt = create(out + "/objectives.tsv");
    auto pool = create(out + "/candidate-pools.tsv");
    for (uint32_t fold = 0; fold <= families; ++fold) {
        for (uint32_t head = 0; head < heads; ++head) {
            fit_head(rows, device_rows, pairs[head], fold, head,
                     joint[fold][head], independent[fold][head], receipt, pool);
        }
        std::cout << "fit fold " << fold << std::endl;
    }
    for (const auto &[arm, fits] : {std::pair{"joint", &joint}, std::pair{"independent", &independent}}) {
        auto path = out + '/' + arm;
        write_banks(path, *fits);
        score_rows(rows, device_rows, *fits, path + "/scores.tsv", true);
        score_rows(rows, device_rows, *fits, path + "/train-full-scores.tsv", false);
    }
}

int main(int argc, char **argv) {
    try {
        if (argc == 6 && std::string(argv[1]) == "fit") {
            train(argv[2], argv[3], argv[4], argv[5]);
        } else {
            throw std::runtime_error("usage: joint-device fit PAIR.bin ENDING.bin PAIRS.tsv OUT");
        }
    } catch (const std::exception &e) {
        std::cerr << e.what() << '\n';
        return 1;
    }
}
