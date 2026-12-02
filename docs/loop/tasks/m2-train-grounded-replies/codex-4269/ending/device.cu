// Width-three release medoids and original-window scores on Wick CUDA.
#include <cuda_runtime.h>
#include <algorithm>
#include <cstdint>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>

constexpr uint32_t absent = UINT32_MAX;
constexpr uint32_t cap = 126;
constexpr uint32_t threads = 128;

struct Window { int16_t coords[32]; };
struct Row { uint32_t family, route, witness, count; Window windows[cap]; };
struct Point { Window window; uint32_t votes, row, offset; };
struct Bank { Point routes[4]; };
struct Range { uint32_t first, end; };
struct Hit { uint32_t distance, offset; };
struct Score { Range slots; Hit routes[4]; uint32_t target[2]; };
struct Candidate { uint32_t row, offset; };
struct Cost { uint64_t within, between; uint32_t votes; };

__host__ __device__ Range range(uint32_t count, uint32_t arm) {
    const uint32_t budget = count / 2 < 8 ? count / 2 : 8;
    if (arm == 1) return {count - budget, count};
    if (arm == 2) return {0, budget};
    return {0, count};
}

__device__ Hit nearest(const Row &row, const Window &point, uint32_t arm) {
    Hit best{absent, absent};
    const Range slots = range(row.count, arm);
    for (uint32_t s = slots.first; s < slots.end; ++s) {
        uint32_t distance = 0;
        for (uint32_t axis = 0; axis < 32; ++axis) {
            const int delta = int(point.coords[axis]) - row.windows[s].coords[axis];
            distance += delta < 0 ? -delta : delta;
        }
        if (distance < best.distance) best = {distance, s};
    }
    return best;
}

__global__ void fit_cost(const Row *rows, uint32_t count, const Candidate *candidates,
                         uint32_t total, uint32_t fold, Cost *costs) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= total) return;
    const Candidate candidate = candidates[i];
    const Row &source = rows[candidate.row];
    Cost cost{};
    if (source.family != fold) {
        for (uint32_t j = 0; j < count; ++j) {
            const Row &query = rows[j];
            if (!query.witness || query.family == fold || query.count < 2 ||
                query.route / 2 != source.route / 2) continue;
            const uint32_t d = nearest(query, source.windows[candidate.offset], 1).distance;
            if (query.route == source.route) {
                cost.within += d;
                ++cost.votes;
            } else {
                cost.between += d;
            }
        }
    }
    costs[i] = cost;
}

__device__ bool better(Cost candidate, uint32_t i, Cost best, uint32_t selected) {
    if (!candidate.votes) return false;
    if (!best.votes || candidate.within != best.within) return !best.votes || candidate.within < best.within;
    if (candidate.between != best.between) return candidate.between > best.between;
    return i < selected;
}

__global__ void choose(const Row *rows, const Candidate *candidates, const Cost *costs,
                       uint32_t count, Bank *output) {
    const uint32_t route = blockIdx.x;
    const uint32_t thread = threadIdx.x;
    __shared__ uint32_t ids[threads];
    __shared__ Cost winners[threads];
    uint32_t id = absent;
    Cost best{};
    for (uint32_t i = thread; i < count; i += threads) {
        if (rows[candidates[i].row].route == route && better(costs[i], i, best, id)) {
            id = i;
            best = costs[i];
        }
    }
    ids[thread] = id;
    winners[thread] = best;
    __syncthreads();
    for (uint32_t stride = threads / 2; stride; stride /= 2) {
        const uint32_t other = thread + stride;
        if (thread < stride && better(winners[other], ids[other], winners[thread], ids[thread])) {
            ids[thread] = ids[other];
            winners[thread] = winners[other];
        }
        __syncthreads();
    }
    if (thread == 0) {
        Point point{};
        if (ids[0] != absent) {
            const Candidate source = candidates[ids[0]];
            point = {rows[source.row].windows[source.offset], winners[0].votes, source.row, source.offset};
        }
        output->routes[route] = point;
    }
}

__global__ void rank(const Row *rows, uint32_t count, const Bank *banks,
                     uint32_t full, bool training, Score *output) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count * 3) return;
    const Row &query = rows[i / 3];
    const Bank &bank = banks[training ? query.family : full];
    Score &result = output[i];
    result.slots = range(query.count, i % 3);
    for (uint32_t route = 0; route < 4; ++route) {
        const Point &point = bank.routes[route];
        result.routes[route] = point.votes ? nearest(query, point.window, i % 3) : Hit{absent, absent};
    }
    for (uint32_t role = 0; role < 2; ++role) {
        const uint32_t left = result.routes[2 * role].distance;
        const uint32_t right = result.routes[2 * role + 1].distance;
        result.target[role] = left == right ? absent : 2 * role + uint32_t(right < left);
    }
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
        throw std::runtime_error("truncated ending packet");
    }
}

std::vector<Row> read_rows(const char *path, bool training, uint32_t &families) {
    std::ifstream input(path, std::ios::binary);
    uint32_t count;
    read(input, count);
    if (count == 0 || count > 4096) throw std::runtime_error("invalid ending row count");
    std::vector<Row> rows(count);
    for (Row &row : rows) {
        read(input, row.family);
        read(input, row.route);
        read(input, row.witness);
        read(input, row.count);
        if (row.count > cap || (row.route >= 4 && row.route != absent) ||
            row.witness > 1 || (row.witness && row.route == absent) ||
            (training ? row.family >= 32 :
                        row.family != absent || row.route != absent || row.witness != 0)) {
            throw std::runtime_error("invalid ending row fields");
        }
        for (uint32_t offset = 0; offset < row.count; ++offset) {
            read(input, row.windows[offset]);
            for (const int16_t coordinate : row.windows[offset].coords) {
                if (coordinate < -6 || coordinate > 6) {
                    throw std::runtime_error("invalid width-three coordinate");
                }
            }
        }
        if (training) families = std::max(families, row.family + 1);
    }
    if (input.peek() != std::char_traits<char>::eof()) throw std::runtime_error("trailing ending input");
    return rows;
}

std::ofstream new_output(const std::string &path) {
    if (std::ifstream(path).good()) throw std::runtime_error("ending output already exists");
    std::ofstream output(path, std::ios::binary);
    if (!output) throw std::runtime_error("cannot create ending output");
    output.exceptions(std::ios::badbit | std::ios::failbit);
    return output;
}

void save_fit(const char *path, const std::vector<Bank> &banks) {
    std::ofstream words = new_output(std::string(path) + ".words");
    const uint32_t count = banks.size();
    words.write(reinterpret_cast<const char *>(&count), sizeof(count));
    words.write(reinterpret_cast<const char *>(banks.data()), sizeof(Bank) * count);

    std::ofstream json = new_output(path);
    json << "[\n";
    for (uint32_t fold = 0; fold < count; ++fold) {
        if (fold) json << ",\n";
        json << "{\"fold\":" << fold << ",\"banks\":[";
        for (uint32_t role = 0; role < 2; ++role) {
            if (role) json << ',';
            json << "{\"width\":3,\"prototypes\":[";
            for (uint32_t pattern = 0; pattern < 2; ++pattern) {
                const uint32_t route = role * 2 + pattern;
                const Point &point = banks[fold].routes[route];
                if (pattern) json << ',';
                json << "{\"target\":" << route << ",\"votes\":" << point.votes << ",\"feature\":[";
                for (uint32_t axis = 0; axis < 32; ++axis) {
                    if (axis) json << ',';
                    json << point.window.coords[axis];
                }
                json << "]}";
            }
            json << "]}";
        }
        json << "],\"fit_witnesses\":[";
        for (uint32_t route = 0; route < 4; ++route) {
            if (route) json << ',';
            const Point &point = banks[fold].routes[route];
            json << '[' << point.row << ',' << point.offset << ']';
        }
        json << "]}";
    }
    json << "\n]\n";
}

std::vector<Bank> load_fit(const char *path) {
    std::ifstream words(std::string(path) + ".words", std::ios::binary);
    uint32_t count;
    read(words, count);
    if (count < 3 || count > 33) throw std::runtime_error("invalid ending fit fold count");
    std::vector<Bank> banks(count);
    for (Bank &bank : banks) read(words, bank);
    if (words.peek() != std::char_traits<char>::eof()) throw std::runtime_error("trailing fit words");
    return banks;
}

void save_scores(const char *path, const std::vector<Row> &rows,
                 const std::vector<Score> &scores, uint32_t full, bool training) {
    std::ofstream out = new_output(path);
    const char *arm_names[] = {"unrestricted", "end", "start"};
    for (uint32_t row = 0; row < rows.size(); ++row) {
        out << "{\"row\":" << row << ",\"fold\":" << (training ? rows[row].family : full);
        for (uint32_t arm = 0; arm < 3; ++arm) {
            const Score &score = scores[row * 3 + arm];
            const Range slots = score.slots;
            out << ",\"" << arm_names[arm] << "\":{\"range\":[" << slots.first << ',' << slots.end
                << "],\"distance\":[";
            for (uint32_t route = 0; route < 4; ++route) {
                if (route) out << ',';
                out << score.routes[route].distance;
            }
            out << "],\"offset\":[";
            for (uint32_t route = 0; route < 4; ++route) {
                if (route) out << ',';
                out << score.routes[route].offset;
            }
            out << "],\"target\":[";
            for (uint32_t role = 0; role < 2; ++role) {
                if (role) out << ',';
                out << score.target[role];
            }
            out << "]}";
        }
        out << "}\n";
    }
}

void finite() {
    std::vector<Row> rows(5);
    const uint32_t counts[] = {0, 1, 4, 5, 23};
    for (uint32_t i = 0; i < rows.size(); ++i) {
        Row &row = rows[i];
        row.count = counts[i];
        for (uint32_t slot = 0; slot < row.count; ++slot) {
            for (int16_t &coordinate : row.windows[slot].coords) {
                coordinate = slot < row.count / 2 ? 0 : 2;
            }
        }
    }
    std::vector<Bank> banks(1);
    banks[0].routes[0].votes = 1;
    banks[0].routes[1].votes = 1;
    for (int16_t &coordinate : banks[0].routes[1].window.coords) coordinate = 2;

    Device<Row> d_rows(rows.size());
    d_rows.upload(rows);
    Device<Bank> d_banks(banks.size());
    d_banks.upload(banks);
    std::vector<Score> scores(rows.size() * 3);
    Device<Score> d_scores(scores.size());
    rank<<<1, threads>>>(d_rows.get(), rows.size(), d_banks.get(), 0, false, d_scores.get());
    checked(cudaGetLastError());
    d_scores.download(scores);
    const uint32_t budgets[] = {0, 0, 2, 2, 8};
    for (uint32_t i = 0; i < rows.size(); ++i) {
        const Score &all = scores[i * 3];
        const Score &end = scores[i * 3 + 1];
        const Score &start = scores[i * 3 + 2];
        const uint32_t budget = budgets[i];
        const uint32_t right = counts[i] - budget;
        if (all.slots.first != 0 || all.slots.end != counts[i] ||
            end.slots.first != right || end.slots.end != counts[i] ||
            start.slots.first != 0 || start.slots.end != budget ||
            end.target[0] != (budget ? 1 : absent) ||
            start.target[0] != (budget ? 0 : absent) ||
            end.routes[1].offset != (budget ? right : absent) ||
            start.routes[0].offset != (budget ? 0 : absent) ||
            all.target[0] != (i == 1 ? 1 : absent) ||
            all.target[1] != absent || start.target[1] != absent || end.target[1] != absent) {
            throw std::runtime_error("ending finite device mismatch");
        }
    }
    std::cout << "{\"finite\":\"pass\",\"rows\":5,\"arms\":3}\n";
}

int main(int argc, char **argv) {
    try {
        if (argc == 2 && std::string(argv[1]) == "finite") {
            finite();
            return 0;
        }
        if (argc != 5 || (std::string(argv[1]) != "fit" && std::string(argv[1]) != "score")) {
            throw std::runtime_error("usage: ending finite | ending {fit|score} INPUT FIT_JSON SCORE_JSONL");
        }
        const bool training = std::string(argv[1]) == "fit";
        uint32_t full = 0;
        const auto rows = read_rows(argv[2], training, full);
        Device<Row> d_rows(rows.size());
        d_rows.upload(rows);
        std::vector<Bank> banks;
        if (training) {
            if (full < 2) throw std::runtime_error("ending fit requires multiple families");
            std::vector<Candidate> candidates;
            for (uint32_t i = 0; i < rows.size(); ++i) {
                if (!rows[i].witness) continue;
                const Range slots = range(rows[i].count, 1);
                for (uint32_t offset = slots.first; offset < slots.end; ++offset) candidates.push_back({i, offset});
            }
            if (candidates.empty()) throw std::runtime_error("ending fit has no eligible windows");
            Device<Candidate> d_candidates(candidates.size());
            d_candidates.upload(candidates);
            Device<Cost> d_cost(candidates.size());
            Device<Bank> d_fit(full + 1);
            for (uint32_t fold = 0; fold <= full; ++fold) {
                fit_cost<<<(candidates.size() + threads - 1) / threads, threads>>>(
                    d_rows.get(), rows.size(), d_candidates.get(), candidates.size(), fold, d_cost.get());
                checked(cudaGetLastError());
                choose<<<4, threads>>>(d_rows.get(), d_candidates.get(), d_cost.get(), candidates.size(), d_fit.get() + fold);
                checked(cudaGetLastError());
            }
            banks.resize(full + 1);
            d_fit.download(banks);
            for (const Bank &bank : banks) {
                for (const Point &point : bank.routes) {
                    if (!point.votes) throw std::runtime_error("unsupported ending route in a training fold");
                }
            }
            save_fit(argv[3], banks);
        } else {
            banks = load_fit(argv[3]);
            full = banks.size() - 1;
        }
        Device<Bank> d_banks(banks.size());
        d_banks.upload(banks);
        std::vector<Score> scores(rows.size() * 3);
        Device<Score> d_scores(scores.size());
        rank<<<(scores.size() + threads - 1) / threads, threads>>>(
            d_rows.get(), rows.size(), d_banks.get(), full, training, d_scores.get());
        checked(cudaGetLastError());
        d_scores.download(scores);
        save_scores(argv[4], rows, scores, full, training);
    } catch (const std::exception &error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
