#include <cuda_runtime.h>
#include <openssl/evp.h>

#include <array>
#include <charconv>
#include <cstdint>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <unordered_set>
#include <vector>

namespace {
constexpr unsigned width = 512;
constexpr unsigned step = 3422;
constexpr unsigned max_rows = 65536;
constexpr int32_t carry_clamp = 1 << 22;
constexpr size_t max_input_bytes = max_rows * size_t{5120};
constexpr std::string_view magic = "UORREL01";
constexpr size_t header_bytes = 92;
constexpr size_t artifact_bytes = header_bytes + 2 * width * sizeof(int32_t);
using Digest = std::array<unsigned char, 32>;
using Coordinates = std::array<int32_t, 2 * width>;
using Counts = std::array<uint32_t, 2>;

struct Rows {
    std::vector<uint64_t> ids;
    std::vector<unsigned char> labels;
    std::vector<int32_t> coordinates;
};

struct NativeHead {
    Counts counts;
    Coordinates coordinates;
};

struct Score {
    uint64_t eos_distance;
    uint64_t advance_distance;
    unsigned action;
};

void cuda_check(cudaError_t status) {
    if (status != cudaSuccess) {
        throw std::runtime_error(cudaGetErrorString(status));
    }
}

template <typename T>
class DeviceBuffer {
public:
    explicit DeviceBuffer(size_t size) : bytes_(size * sizeof(T)) {
        cuda_check(cudaMalloc(&pointer_, bytes_));
    }
    DeviceBuffer(const DeviceBuffer&) = delete;
    DeviceBuffer& operator=(const DeviceBuffer&) = delete;
    ~DeviceBuffer() { cudaFree(pointer_); }

    T* get() { return pointer_; }
    void upload(const T* source) {
        cuda_check(cudaMemcpy(pointer_, source, bytes_, cudaMemcpyHostToDevice));
    }
    void download(T* target) {
        cuda_check(cudaMemcpy(target, pointer_, bytes_, cudaMemcpyDeviceToHost));
    }

private:
    T* pointer_ = nullptr;
    size_t bytes_;
};

__global__ void fit_centroids(const int32_t* rows, const unsigned char* labels,
                              unsigned count, int32_t* centers, uint32_t* counts) {
    const unsigned action = blockIdx.x;
    const unsigned coord = threadIdx.x;
    int64_t sum = 0;
    uint32_t members = 0;
    for (unsigned row = 0; row < count; ++row) {
        if (labels[row] == action) {
            sum += rows[row * width + coord];
            ++members;
        }
    }
    if (coord == 0) {
        counts[action] = members;
    }
    if (members != 0) {
        centers[action * width + coord] = int32_t(sum / int64_t(members));
    }
}

__global__ void score_rows(const int32_t* rows, const int32_t* centers, Score* scores) {
    const unsigned row = blockIdx.x;
    const unsigned coord = threadIdx.x;
    __shared__ uint64_t distances[2][width];
    for (unsigned action = 0; action < 2; ++action) {
        int64_t delta = int64_t(rows[row * width + coord]) - centers[action * width + coord];
        distances[action][coord] = uint64_t(delta < 0 ? -delta : delta);
    }
    __syncthreads();
    for (unsigned stride = width / 2; stride != 0; stride /= 2) {
        if (coord < stride) {
            distances[0][coord] += distances[0][coord + stride];
            distances[1][coord] += distances[1][coord + stride];
        }
        __syncthreads();
    }
    if (coord == 0) {
        const uint64_t eos = distances[0][0];
        const uint64_t advance = distances[1][0];
        const unsigned action = eos == advance ? 2 : unsigned(advance < eos);
        scores[row] = {eos, advance, action};
    }
}

std::string read_file(const char* path, size_t limit) {
    std::ifstream file(path, std::ios::binary | std::ios::ate);
    auto size = file.tellg();
    if (size < 0 || uint64_t(size) > limit) {
        throw std::runtime_error(std::string("unreadable or oversized input: ") + path);
    }
    std::string bytes(size_t(size), '\0');
    file.seekg(0);
    if (!file.read(bytes.data(), size) || file.peek() != std::char_traits<char>::eof()) {
        throw std::runtime_error(std::string("input changed while reading: ") + path);
    }
    return bytes;
}

Digest parse_digest(std::string_view hex) {
    Digest result;
    if (hex.size() != 2 * result.size()) {
        throw std::runtime_error("expected a 64-digit SHA-256 pin");
    }
    for (size_t i = 0; i < result.size(); ++i) {
        const char* start = hex.data() + i * 2;
        const auto parsed = std::from_chars(start, start + 2, result[i], 16);
        if (parsed.ec != std::errc() || parsed.ptr != start + 2) {
            throw std::runtime_error("invalid SHA-256 pin");
        }
    }
    return result;
}

Digest sha256(std::string_view bytes) {
    Digest result;
    unsigned size = 0;
    if (EVP_Digest(bytes.data(), bytes.size(), result.data(), &size, EVP_sha256(), nullptr) != 1
        || size != result.size()) {
        throw std::runtime_error("SHA-256 computation failed");
    }
    return result;
}

std::string_view next_field(std::string_view& line) {
    const size_t first = line.find_first_not_of(" \t\r");
    if (first == line.npos) {
        line = {};
        return {};
    }
    line.remove_prefix(first);
    const size_t end = line.find_first_of(" \t\r");
    const auto field = line.substr(0, end);
    line.remove_prefix(field.size());
    return field;
}

template <typename T>
T integer(std::string_view field) {
    T result;
    if (field.empty()) {
        throw std::runtime_error("missing integer field");
    }
    const auto parsed = std::from_chars(field.data(), field.data() + field.size(), result);
    if (parsed.ec != std::errc() || parsed.ptr != field.data() + field.size()) {
        throw std::runtime_error("invalid integer field");
    }
    return result;
}

bool valid_coordinate(int32_t coordinate) {
    return coordinate >= -carry_clamp && coordinate <= carry_clamp;
}

Rows parse_rows(std::string_view bytes, bool labeled) {
    Rows rows;
    std::unordered_set<uint64_t> ids;
    while (!bytes.empty()) {
        const size_t end = bytes.find('\n');
        auto line = bytes.substr(0, end);
        bytes.remove_prefix(end == bytes.npos ? bytes.size() : end + 1);
        if (rows.ids.size() == max_rows) {
            throw std::runtime_error("too many input rows");
        }
        try {
            uint64_t id = integer<uint64_t>(next_field(line));
            if (!ids.insert(id).second) {
                throw std::runtime_error("duplicate row ID");
            }
            if (labeled) {
                unsigned label = integer<unsigned>(next_field(line));
                if (label > 1) {
                    throw std::runtime_error("unknown action label");
                }
                rows.labels.push_back(static_cast<unsigned char>(label));
            }
            for (unsigned coord = 0; coord < width; ++coord) {
                int32_t value = integer<int32_t>(next_field(line));
                if (!valid_coordinate(value)) {
                    throw std::runtime_error("outside finalized V3 carry range");
                }
                rows.coordinates.push_back(value);
            }
            if (!next_field(line).empty()) {
                throw std::runtime_error("extra input field");
            }
            rows.ids.push_back(id);
        } catch (const std::exception& error) {
            throw std::runtime_error("row " + std::to_string(rows.ids.size() + 1) + ": " + error.what());
        }
    }
    if (rows.ids.empty()) {
        throw std::runtime_error("expected at least one input row");
    }
    return rows;
}

Rows pinned_rows(const char* path, const Digest& pin, bool labeled) {
    const std::string bytes = read_file(path, max_input_bytes);
    if (sha256(bytes) != pin) {
        throw std::runtime_error("input SHA-256 mismatch");
    }
    return parse_rows(bytes, labeled);
}

void write_word(std::string& bytes, uint32_t value) {
    for (unsigned i = 0; i < 4; ++i) {
        bytes.push_back(static_cast<char>(value >> (8 * i)));
    }
}

uint32_t read_word(std::string_view bytes, size_t offset) {
    uint32_t word = 0;
    for (unsigned i = 0; i < 4; ++i) {
        word |= uint32_t(static_cast<unsigned char>(bytes[offset + i])) << (8 * i);
    }
    return word;
}

void save_new(const char* path, std::string_view bytes) {
    FILE* file = std::fopen(path, "wbx");
    if (file == nullptr) {
        throw std::runtime_error(std::string("unable to create output: ") + path);
    }
    const auto written = std::fwrite(bytes.data(), 1, bytes.size(), file);
    const auto closed = std::fclose(file);
    if (written != bytes.size() || closed != 0) {
        throw std::runtime_error(std::string("unable to write full output: ") + path);
    }
}

std::string serialize(const NativeHead& head, const Digest& model, const Digest& train) {
    std::string bytes(magic);
    write_word(bytes, 1);
    write_word(bytes, width);
    write_word(bytes, step);
    bytes.append(reinterpret_cast<const char*>(model.data()), model.size());
    bytes.append(reinterpret_cast<const char*>(train.data()), train.size());
    for (uint32_t count : head.counts) {
        write_word(bytes, count);
    }
    for (int32_t coordinate : head.coordinates) {
        write_word(bytes, static_cast<uint32_t>(coordinate));
    }
    return bytes;
}

Coordinates load(std::string_view bytes, const Digest& model) {
    if (bytes.size() != artifact_bytes || bytes.substr(0, 8) != magic
        || read_word(bytes, 8) != 1 || read_word(bytes, 12) != width || read_word(bytes, 16) != step) {
        throw std::runtime_error("invalid V3 release head format");
    }
    if (bytes.substr(20, model.size())
        != std::string_view(reinterpret_cast<const char*>(model.data()), model.size())) {
        throw std::runtime_error("V3 release head model digest mismatch");
    }
    const uint32_t eos_count = read_word(bytes, 84);
    const uint32_t advance_count = read_word(bytes, 88);
    if (eos_count == 0 || advance_count == 0 || uint64_t(eos_count) + advance_count > max_rows) {
        throw std::runtime_error("invalid V3 release head training counts");
    }
    Coordinates coordinates;
    for (size_t index = 0; index < coordinates.size(); ++index) {
        int32_t coordinate = static_cast<int32_t>(read_word(bytes, header_bytes + 4 * index));
        if (!valid_coordinate(coordinate)) {
            throw std::runtime_error("V3 release head coordinate outside carry range");
        }
        coordinates[index] = coordinate;
    }
    return coordinates;
}

NativeHead fit(const Rows& train) {
    DeviceBuffer<int32_t> rows(train.coordinates.size());
    DeviceBuffer<unsigned char> labels(train.labels.size());
    DeviceBuffer<int32_t> centers(2 * width);
    DeviceBuffer<uint32_t> counts(2);
    rows.upload(train.coordinates.data());
    labels.upload(train.labels.data());
    fit_centroids<<<2, width>>>(rows.get(), labels.get(), train.ids.size(), centers.get(), counts.get());
    cuda_check(cudaGetLastError());
    NativeHead head;
    counts.download(head.counts.data());
    if (head.counts[0] == 0 || head.counts[1] == 0) {
        throw std::runtime_error("fit requires both action classes");
    }
    centers.download(head.coordinates.data());
    return head;
}

std::vector<Score> score(const Rows& input, const Coordinates& learned) {
    DeviceBuffer<int32_t> rows(input.coordinates.size());
    DeviceBuffer<int32_t> centers(learned.size());
    DeviceBuffer<Score> scores(input.ids.size());
    rows.upload(input.coordinates.data());
    centers.upload(learned.data());
    score_rows<<<input.ids.size(), width>>>(rows.get(), centers.get(), scores.get());
    cuda_check(cudaGetLastError());
    std::vector<Score> output(input.ids.size());
    scores.download(output.data());
    return output;
}

std::string scores_tsv(const Rows& input, const std::vector<Score>& scores) {
    std::string bytes;
    for (size_t i = 0; i < scores.size(); ++i) {
        bytes += std::to_string(input.ids[i]) + '\t';
        bytes += std::to_string(scores[i].eos_distance) + '\t';
        bytes += std::to_string(scores[i].advance_distance) + '\t';
        bytes += std::to_string(scores[i].action) + '\n';
    }
    return bytes;
}
}  // namespace

int main(int argc, char** argv) {
    try {
        if (argc == 6 && std::string_view(argv[1]) == "fit") {
            const auto model = parse_digest(argv[2]);
            const auto train_pin = parse_digest(argv[3]);
            const auto train = pinned_rows(argv[4], train_pin, true);
            save_new(argv[5], serialize(fit(train), model, train_pin));
            return 0;
        }
        if (argc == 7 && std::string_view(argv[1]) == "score") {
            const auto model = parse_digest(argv[2]);
            const auto eval_pin = parse_digest(argv[3]);
            const auto learned = load(read_file(argv[4], artifact_bytes), model);
            const auto eval = pinned_rows(argv[5], eval_pin, false);
            save_new(argv[6], scores_tsv(eval, score(eval, learned)));
            return 0;
        }
        std::cerr << "Usage: release-head-cuda fit MODEL_SHA TRAIN_SHA train.tsv head.bin\n"
                     "       release-head-cuda score MODEL_SHA EVAL_SHA head.bin eval.tsv scores.tsv\n";
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
    }
    return 1;
}
