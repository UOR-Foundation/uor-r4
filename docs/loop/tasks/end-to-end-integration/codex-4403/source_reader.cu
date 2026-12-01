// Physical GPU implementation of the source_reader.rs integer feature ABI.
// Build ahead of time with nvcc. No alternative host model path.

#include <cuda_runtime.h>
#include <algorithm>
#include <array>
#include <climits>
#include <cstdio>
#include <cstdlib>
#include <fstream>
#include <stdexcept>
#include <string>
#include <vector>

namespace {
static_assert(sizeof(unsigned) == 4 && sizeof(int) == 4, "32-bit ABI");
constexpr unsigned width = 8;
constexpr unsigned site_words = 11;
constexpr unsigned max_source = 512;
constexpr unsigned max_release = 31;
constexpr unsigned proximity_radius = 16;
constexpr unsigned max_coordinate = 32;
constexpr unsigned prototype_words = 2 * width;
constexpr unsigned missing = UINT_MAX;
constexpr unsigned trace_words = 4 * (max_release + 1);
constexpr unsigned artifact_head = 72;
constexpr unsigned artifact_bytes = artifact_head + 8 * prototype_words;
constexpr unsigned threads = 128;
constexpr unsigned neighbors = 2 * prototype_words + 1;
using Prototypes = std::array<int, prototype_words>;
using Family = std::array<Prototypes, neighbors>;
using Artifact = std::array<unsigned char, artifact_bytes>;

void checked(cudaError_t code) {
    if (code != cudaSuccess) {
        throw std::runtime_error(cudaGetErrorString(code));
    }
}

template <class T>
class DeviceBuffer {
public:
    explicit DeviceBuffer(size_t count) {
        checked(cudaMalloc(&ptr_, count * sizeof(T)));
    }

    ~DeviceBuffer() { cudaFree(ptr_); }

    DeviceBuffer(const DeviceBuffer&) = delete;
    DeviceBuffer& operator=(const DeviceBuffer&) = delete;

    T* get() { return ptr_; }

    void push(const T* host, size_t count) {
        checked(cudaMemcpy(ptr_, host, count * sizeof(T), cudaMemcpyHostToDevice));
    }

    void pull(T* host, size_t count) {
        checked(cudaMemcpy(host, ptr_, count * sizeof(T), cudaMemcpyDeviceToHost));
    }

private:
    T* ptr_ = nullptr;
};

struct Packet {
    Artifact artifact;
    std::vector<unsigned> offsets;
    std::vector<unsigned> words;
};

unsigned decode(const unsigned char* bytes) {
    return unsigned(bytes[0]) | (unsigned(bytes[1]) << 8) |
        (unsigned(bytes[2]) << 16) | (unsigned(bytes[3]) << 24);
}

Packet load(const char* path, bool training) {
    std::ifstream input(path, std::ios::binary | std::ios::ate);
    auto size = input.tellg();
    constexpr unsigned header = 8 + artifact_bytes + 4;
    // Even the maximum admitted packet has fewer than 2^31 bytes.
    if (!input || size < header || size > INT_MAX) {
        throw std::runtime_error("invalid packet size");
    }
    std::vector<unsigned char> bytes(static_cast<size_t>(size));
    input.seekg(0);
    if (!input.read(reinterpret_cast<char*>(bytes.data()), size)) {
        throw std::runtime_error("incomplete packet read");
    }
    const std::string magic(bytes.begin(), bytes.begin() + 8);
    if (magic != (training ? "UORQT002" : "UORQV002")) {
        throw std::runtime_error("packet mode mismatch");
    }

    Packet packet;
    std::copy_n(bytes.begin() + 8, artifact_bytes, packet.artifact.begin());
    if (std::string(packet.artifact.begin(), packet.artifact.begin() + 8) != "UORQR003") {
        throw std::runtime_error("invalid artifact header");
    }
    for (unsigned axis = 0; axis < 2 * prototype_words; ++axis) {
        const int weight = static_cast<int>(decode(packet.artifact.data() + artifact_head + axis * 4));
        if (weight < -int(max_coordinate) || weight > int(max_coordinate)) {
            throw std::runtime_error("invalid artifact coefficient");
        }
    }

    const unsigned rows = decode(bytes.data() + header - 4);
    const size_t body = header + size_t(rows) * 4;
    if (!rows || rows > 32768 || bytes.size() < body || (bytes.size() - body) % 4) {
        throw std::runtime_error("invalid packet row count or alignment");
    }
    packet.offsets.reserve(rows);
    for (unsigned i = 0; i < rows; ++i) {
        packet.offsets.push_back(decode(bytes.data() + header + i * 4));
    }
    packet.words.reserve((bytes.size() - body) / 4);
    for (size_t byte = body; byte < bytes.size(); byte += 4) {
        packet.words.push_back(decode(bytes.data() + byte));
    }
    unsigned expected = 0;
    for (unsigned offset : packet.offsets) {
        if (offset != expected || size_t(offset) + 3 > packet.words.size()) {
            throw std::runtime_error("invalid packet row offset");
        }
        const unsigned* row = packet.words.data() + offset;
        const unsigned n = row[0];
        if (n > max_source || size_t(offset) + 3 + size_t(n) * site_words > packet.words.size()) {
            throw std::runtime_error("invalid packet site count");
        }
        const bool unlabeled = row[1] == missing && row[2] == missing;
        const bool bounded = row[1] < row[2] && row[2] <= n && row[2] - row[1] <= max_release;
        if (!unlabeled && (!training || !bounded)) {
            throw std::runtime_error("invalid packet supervision");
        }
        unsigned preceding = 0;
        const unsigned* site = row + 3;
        for (unsigned j = 0; j < n; ++j, site += site_words) {
            if (site[1] != 1 || site[9] > 1 || site[10] != preceding) {
                throw std::runtime_error("invalid site prefix");
            }
            for (unsigned k = 2; k <= width; ++k) {
                if (site[k] > 24) {
                    throw std::runtime_error("invalid site coordinate");
                }
            }
            preceding += site[9];
        }
        expected += 3 + n * site_words;
    }
    if (expected != packet.words.size()) {
        throw std::runtime_error("unexpected end of packet");
    }
    return packet;
}

__device__ int metric(const int* weights, const int* coordinates) {
    int total = 0;
    for (unsigned axis = 0; axis < width; ++axis) {
        const int support = coordinates[axis] - weights[axis];
        const int rival = coordinates[axis] - weights[axis + width];
        total += (rival < 0 ? -rival : rival) - (support < 0 ? -support : support);
    }
    return total;
}

__device__ unsigned select_entry(const unsigned* row, const int* weights) {
    unsigned winner = missing;
    int high = 0;
    for (unsigned site = 0; site < row[0]; ++site) {
        const unsigned* words = row + 3 + site * site_words;
        int coordinates[width];
        for (unsigned axis = 0; axis < width; ++axis) {
            coordinates[axis] = int(words[axis + 1]);
        }
        const int score = metric(weights, coordinates);
        if (score > high) {
            winner = site;
            high = score;
        }
    }
    return winner;
}

__device__ unsigned select_length(const unsigned* row, unsigned start, const int* weights) {
    const unsigned n = row[0];
    const unsigned* sites = row + 3;
    const int before = int(sites[start * site_words + 10]);
    unsigned winner = 0;
    int high = INT_MIN;
    for (unsigned len = 1; len <= max_release && start + len <= n; ++len) {
        const unsigned end = start + len - 1;
        const unsigned* last = sites + end * site_words;
        const int boundary = end + 1 < n ? int(last[site_words + 9]) : 0;
        const int nearby = end + 2 < n ? int(last[2 * site_words + 9]) : 0;
        const int inside = int(last[10] + last[9]) - before;
        const int coordinates[width] = {
            int(len), inside, int(last[9]), boundary, nearby, int(end + 1 == n),
            int((len - 1) / 3), int(last[3]) - int(last[2]),
        };
        const int score = metric(weights, coordinates);
        if (score > high) {
            winner = len;
            high = score;
        }
    }
    return winner;
}

__device__ unsigned proximity(unsigned found, unsigned target) {
    if (found == missing || target == missing) {
        return 0;
    }
    const unsigned distance = found > target ? found - target : target - found;
    return distance < proximity_radius ? proximity_radius - distance : 0;
}

__global__ void score_family(const unsigned* words, const unsigned* offsets,
                             unsigned count, const int* family, bool terminal,
                             unsigned long long* scores) {
    __shared__ unsigned long long partial[threads];
    const unsigned tid = threadIdx.x;
    const unsigned index = blockIdx.x * blockDim.x + tid;
    const unsigned candidate = blockIdx.y;
    unsigned long long value = 0;
    if (index < count) {
        const unsigned* row = words + offsets[index];
        if (!terminal || row[1] != missing) {
            const int* weights = family + candidate * prototype_words;
            const unsigned target = terminal ? row[2] - row[1] : row[1];
            const unsigned found = terminal
                ? select_length(row, row[1], weights)
                : select_entry(row, weights);
            value = (static_cast<unsigned long long>(found == target) << 32)
                | proximity(found, target);
        }
    }
    partial[tid] = value;
    __syncthreads();
    for (unsigned stride = threads / 2; stride; stride /= 2) {
        if (tid < stride) {
            partial[tid] += partial[tid + stride];
        }
        __syncthreads();
    }
    if (tid == 0) {
        atomicAdd(scores + candidate, partial[0]);
    }
}

__global__ void replay(const unsigned* words, const unsigned* offsets, unsigned count,
                       const int* weights, unsigned* output) {
    const unsigned index = blockIdx.x * blockDim.x + threadIdx.x;
    if (index >= count) {
        return;
    }
    const unsigned* row = words + offsets[index];
    unsigned* trace = output + index * trace_words;
    for (unsigned i = 0; i < trace_words; ++i) {
        trace[i] = missing;
    }
    const unsigned found = select_entry(row, weights);
    if (found == missing) {
        trace[0] = 0;
        return;
    }
    const unsigned len = select_length(row, found, weights + prototype_words);
    const unsigned end = found + len;
    for (unsigned site = found; site < end; ++site, trace += 4) {
        trace[0] = 1;
        trace[1] = site;
        trace[2] = row[3 + site * site_words];
        trace[3] = site + 1;
    }
    trace[0] = 2;
    trace[1] = end;
    trace[3] = end;
}

void save(const char* path, const void* data, size_t bytes) {
    FILE* output = std::fopen(path, "wbx");
    if (!output) {
        throw std::runtime_error("could not exclusively create output");
    }
    const bool written = std::fwrite(data, 1, bytes, output) == bytes;
    const int closed = std::fclose(output);
    if (!written || closed) {
        throw std::runtime_error("incomplete output");
    }
}

unsigned total_magnitude(const Prototypes& weights) {
    unsigned total = 0;
    for (int value : weights) {
        total += std::abs(value);
    }
    return total;
}

Prototypes fit(DeviceBuffer<unsigned>& words, DeviceBuffer<unsigned>& offsets, unsigned count,
            bool terminal) {
    DeviceBuffer<int> candidate_words(neighbors * prototype_words);
    DeviceBuffer<unsigned long long> totals(neighbors);
    Prototypes weights{};
    const dim3 blocks((count + threads - 1) / threads, neighbors);
    unsigned long long score = 0;
    unsigned long long initial_score = 0;
    for (int step : {16, 8, 4, 2, 1}) {
        for (unsigned sweep = 0; sweep < prototype_words; ++sweep) {
            Family family;
            family.fill(weights);
            for (unsigned axis = 0; axis < prototype_words; ++axis) {
                family[1 + 2 * axis][axis] = std::min(int(max_coordinate), weights[axis] + step);
                family[2 + 2 * axis][axis] = std::max(-int(max_coordinate), weights[axis] - step);
            }
            std::array<int, neighbors * prototype_words> flat{};
            for (unsigned i = 0; i < neighbors; ++i) {
                std::copy(family[i].begin(), family[i].end(), flat.begin() + i * prototype_words);
            }
            candidate_words.push(flat.data(), flat.size());
            checked(cudaMemset(totals.get(), 0, neighbors * sizeof(unsigned long long)));
            score_family<<<blocks, threads>>>(words.get(), offsets.get(), count,
                candidate_words.get(), terminal, totals.get());
            checked(cudaGetLastError());
            std::array<unsigned long long, neighbors> scores{};
            totals.pull(scores.data(), scores.size());
            if (step == 16 && sweep == 0) {
                initial_score = scores[0];
            }
            unsigned best = 0;
            for (unsigned i = 1; i < neighbors; ++i) {
                if (scores[i] > scores[best] || (scores[i] == scores[best] &&
                        total_magnitude(family[i]) < total_magnitude(family[best]))) {
                    best = i;
                }
            }
            score = scores[best];
            if (best == 0) {
                break;
            }
            weights = family[best];
        }
    }
    std::printf("%s baseline_exact=%llu final_exact=%llu proximity=%u\n",
        terminal ? "terminal_gold_entry" : "entry", initial_score >> 32, score >> 32,
        unsigned(score));
    return weights;
}

Artifact fitted(const Packet& packet) {
    DeviceBuffer<unsigned> words(packet.words.size());
    DeviceBuffer<unsigned> offsets(packet.offsets.size());
    words.push(packet.words.data(), packet.words.size());
    offsets.push(packet.offsets.data(), packet.offsets.size());
    Artifact artifact = packet.artifact;
    unsigned offset = artifact_head;
    for (bool terminal : {false, true}) {
        for (int weight : fit(words, offsets, packet.offsets.size(), terminal)) {
            for (unsigned part = 0; part < 4; ++part) {
                artifact[offset++] = static_cast<unsigned>(weight) >> (8 * part);
            }
        }
    }
    return artifact;
}

std::vector<unsigned> replayed(const Packet& packet) {
    DeviceBuffer<unsigned> words(packet.words.size());
    DeviceBuffer<unsigned> offsets(packet.offsets.size());
    DeviceBuffer<int> weights(2 * prototype_words);
    std::array<int, 2 * prototype_words> host_weights{};
    for (unsigned i = 0; i < host_weights.size(); ++i) {
        host_weights[i] = static_cast<int>(decode(packet.artifact.data() + artifact_head + 4 * i));
    }
    weights.push(host_weights.data(), host_weights.size());
    words.push(packet.words.data(), packet.words.size());
    offsets.push(packet.offsets.data(), packet.offsets.size());
    std::vector<unsigned> output(packet.offsets.size() * trace_words);
    DeviceBuffer<unsigned> trace(output.size());
    const unsigned blocks = (packet.offsets.size() + threads - 1) / threads;
    replay<<<blocks, threads>>>(words.get(), offsets.get(), packet.offsets.size(), weights.get(), trace.get());
    checked(cudaGetLastError());
    trace.pull(output.data(), output.size());
    return output;
}

void finite() {
    // Tied original address contacts select ordinal zero. The next contact
    // determines release after the second token. An empty row abstains.
    Packet packet{};
    packet.offsets = {0, 3 + 3 * site_words};
    packet.words = {
        3, missing, missing,
        7, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0,
        8, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1,
        7, 1, 0, 0, 0, 0, 0, 1, 0, 1, 1,
        0, missing, missing,
    };
    packet.artifact[artifact_head + 6 * 4] = 1;
    packet.artifact[artifact_head + (prototype_words + 3) * 4] = 4;
    auto trace = replayed(packet);
    std::vector<unsigned> expected(2 * trace_words, missing);
    const unsigned first[] = {1, 0, 7, 1, 1, 1, 8, 2, 2, 2, missing, 2};
    std::copy_n(first, 12, expected.begin());
    expected[trace_words] = 0;
    if (trace != expected) {
        throw std::runtime_error("finite tied contact, variable release or abstention differs");
    }
    std::puts("finite tied contact, release, original IDs and abstention agree");
}
}  // namespace

int main(int argc, char** argv) {
    try {
        const unsigned endian = 1;
        if (*reinterpret_cast<const unsigned char*>(&endian) != 1) {
            throw std::runtime_error("the CUDA host ABI requires little-endian");
        }
        if (argc == 2 && std::string(argv[1]) == "finite") {
            finite();
            return 0;
        }
        if (argc != 4) {
            throw std::runtime_error("usage: source_reader {finite | fit TRAIN_PACKET OUT | replay REPLAY_PACKET OUT}");
        }
        const std::string mode(argv[1]);
        if (mode == "fit") {
            const auto artifact = fitted(load(argv[2], true));
            save(argv[3], artifact.data(), artifact.size());
        } else if (mode == "replay") {
            const auto trace = replayed(load(argv[2], false));
            save(argv[3], trace.data(), trace.size() * sizeof(unsigned));
        } else {
            throw std::runtime_error("unknown device action");
        }
        return 0;
    } catch (const std::exception& error) {
        std::fprintf(stderr, "%s\n", error.what());
        return 1;
    }
}
