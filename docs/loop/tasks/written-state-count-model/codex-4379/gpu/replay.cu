#include <cuda_runtime.h>

#include <charconv>
#include <cinttypes>
#include <cstdio>
#include <fstream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

namespace {
constexpr size_t header_size = 80;
constexpr unsigned tier_count = 9;
constexpr unsigned history_limit = 64;
constexpr unsigned cap_limit = 4096;
constexpr size_t table_limit = 32 * 1024 * 1024;

__device__ constexpr unsigned orders[tier_count] = {0, 1, 2, 4, 8, 16, 24, 32, 64};

struct History {
    uint16_t ids[history_limit] = {};
    unsigned length = 0;

    __host__ __device__ void push(uint16_t id) {
        if (length == history_limit) {
            for (unsigned index = 1; index < history_limit; ++index) {
                ids[index - 1] = ids[index];
            }
            --length;
        }
        ids[length++] = id;
    }
};

struct Entry {
    uint64_t count;
    uint16_t id;
    unsigned order;
};

enum class Stop { invalid, miss, eos, cap };

struct Result {
    unsigned length;
    Stop stop;
};

struct Tier {
    const uint8_t *records;
    size_t count;
    size_t stride;
};

__device__ uint16_t read_word(const uint8_t *bytes) {
    return uint16_t(bytes[0]) | (uint16_t(bytes[1]) << 8);
}

__device__ uint64_t read_count(const uint8_t *bytes) {
    uint64_t value = 0;
    for (unsigned i = 0; i < 8; ++i) {
        value |= uint64_t(bytes[i]) << (8 * i);
    }
    return value;
}

__device__ int compare_key(const uint8_t *record, const uint8_t *previous, unsigned order) {
    for (unsigned i = 0; i < order; ++i) {
        const auto first = read_word(record + 2 * i);
        const auto second = read_word(previous + 2 * i);
        if (first != second) {
            return first < second ? -1 : 1;
        }
    }
    return 0;
}

__device__ bool open_table(const uint8_t *bytes, size_t size, Tier (&tiers)[tier_count]) {
    if (size < header_size) {
        return false;
    }
    const char magic[] = "UORESC01";
    for (unsigned i = 0; i < sizeof(magic) - 1; ++i) {
        if (bytes[i] != magic[i]) {
            return false;
        }
    }

    const auto unconditional = read_count(bytes + 8);
    if (unconditional > 1) {
        return false;
    }

    size_t offset = header_size;
    for (unsigned tier = 0; tier < tier_count; ++tier) {
        const unsigned key_bytes = 2 * orders[tier];
        const size_t stride = key_bytes + 10;
        const uint64_t count = read_count(bytes + 8 + 8 * tier);
        if (count > (size - offset) / stride || (count != 0 && unconditional == 0)) {
            return false;
        }
        const auto *records = bytes + offset;
        for (size_t i = 0; i < count; ++i) {
            const auto *record = records + i * stride;
            if (read_count(record + key_bytes + 2) == 0 ||
                (i != 0 && compare_key(record, record - stride, orders[tier]) <= 0)) {
                return false;
            }
        }
        tiers[tier] = Tier{records, static_cast<size_t>(count), stride};
        offset += count * stride;
    }
    return offset == size;
}

__device__ int compare_suffix(const uint8_t *record, const uint16_t *suffix, unsigned order) {
    for (unsigned i = 0; i < order; ++i) {
        const auto id = read_word(record + 2 * i);
        if (id != suffix[i]) {
            return id < suffix[i] ? -1 : 1;
        }
    }
    return 0;
}

__device__ bool lookup(const Tier (&tiers)[tier_count], const History &history, Entry &winner) {
    for (unsigned tier = tier_count; tier != 0;) {
        --tier;
        const auto order = orders[tier];
        if (order > history.length) {
            continue;
        }
        const auto &table = tiers[tier];
        const auto *suffix = history.ids + (history.length - order);
        size_t start = 0;
        size_t end = table.count;
        while (start < end) {
            const size_t middle = start + (end - start) / 2;
            const auto *record = table.records + middle * table.stride;
            const int relation = compare_suffix(record, suffix, order);
            if (relation < 0) {
                start = middle + 1;
            } else if (relation > 0) {
                end = middle;
            } else {
                const auto *value = record + 2 * order;
                winner = Entry{read_count(value + 2), read_word(value), order};
                return true;
            }
        }
    }
    return false;
}

__global__ void replay(const uint8_t *bytes, size_t size, unsigned cap, uint16_t eos,
                       History history, Entry *trace, Result *result) {
    Tier tiers[tier_count];
    if (!open_table(bytes, size, tiers)) {
        *result = Result{0, Stop::invalid};
        return;
    }

    for (unsigned i = 0; i < cap; ++i) {
        Entry winner;
        if (!lookup(tiers, history, winner)) {
            *result = Result{i, Stop::miss};
            return;
        }
        trace[i] = winner;
        history.push(winner.id);
        if (winner.id == eos) {
            *result = Result{i + 1, Stop::eos};
            return;
        }
    }
    *result = Result{cap, Stop::cap};
}

void check(cudaError_t result, const char *operation) {
    if (result != cudaSuccess) {
        throw std::runtime_error(std::string(operation) + ": " + cudaGetErrorString(result));
    }
}

template <typename T>
class DeviceArray {
public:
    explicit DeviceArray(size_t count) {
        check(cudaMalloc(&data, count * sizeof(T)), "cudaMalloc");
    }

    DeviceArray(const DeviceArray &) = delete;
    DeviceArray &operator=(const DeviceArray &) = delete;

    ~DeviceArray() { cudaFree(data); }

    T *data = nullptr;
};

unsigned decimal(std::string_view text, unsigned maximum) {
    if (text.empty()) {
        throw std::runtime_error("empty decimal field");
    }
    unsigned value = 0;
    const auto *end = text.data() + text.size();
    const auto parsed = std::from_chars(text.data(), end, value);
    if (parsed.ec != std::errc() || parsed.ptr != end || value > maximum) {
        throw std::runtime_error("invalid or out-of-range decimal field");
    }
    return value;
}

History prompt_history(std::string_view prompt) {
    History history;
    if (!prompt.empty()) {
        while (true) {
            const auto comma = prompt.find(',');
            history.push(static_cast<uint16_t>(decimal(prompt.substr(0, comma), UINT16_MAX)));
            if (comma == std::string_view::npos) {
                break;
            }
            prompt.remove_prefix(comma + 1);
        }
    }
    return history;
}

std::vector<uint8_t> read_bytes(const char *path) {
    std::ifstream input(path, std::ios::binary | std::ios::ate);
    const auto length = input.tellg();
    if (length < 0 || length > static_cast<std::streamoff>(table_limit)) {
        throw std::runtime_error("cannot read table or table exceeds finite byte limit");
    }
    std::vector<uint8_t> bytes(static_cast<size_t>(length));
    if (!input.seekg(0) || !input.read(reinterpret_cast<char *>(bytes.data()), length)) {
        throw std::runtime_error("cannot read table");
    }
    return bytes;
}

const char *stop_name(Stop stop) {
    switch (stop) {
        case Stop::miss: return "miss";
        case Stop::eos: return "eos";
        case Stop::cap: return "cap";
        case Stop::invalid: throw std::runtime_error("invalid packed table");
    }
    throw std::runtime_error("invalid CUDA stop");
}

void run(const char *table, unsigned cap, uint16_t eos, History history) {
    const auto bytes = read_bytes(table);
    check(cudaSetDevice(0), "cudaSetDevice");
    DeviceArray<uint8_t> device_bytes(bytes.empty() ? 1 : bytes.size());
    DeviceArray<Entry> device_trace(cap == 0 ? 1 : cap);
    DeviceArray<Result> device_result(1);

    if (!bytes.empty()) {
        check(cudaMemcpy(device_bytes.data, bytes.data(), bytes.size(), cudaMemcpyHostToDevice),
              "copy packed table to GPU");
    }
    replay<<<1, 1>>>(device_bytes.data, bytes.size(), cap, eos, history, device_trace.data,
                      device_result.data);
    check(cudaGetLastError(), "launch replay");
    check(cudaDeviceSynchronize(), "execute replay");
    Result result;
    check(cudaMemcpy(&result, device_result.data, sizeof(Result), cudaMemcpyDeviceToHost),
          "copy replay result from GPU");
    const char *terminal = stop_name(result.stop);
    if (result.length > cap) {
        throw std::runtime_error("invalid CUDA trace length");
    }
    std::vector<Entry> trace(result.length);
    if (!trace.empty()) {
        check(cudaMemcpy(trace.data(), device_trace.data, trace.size() * sizeof(Entry),
                         cudaMemcpyDeviceToHost), "copy trace from GPU");
    }
    for (unsigned step = 0; step < trace.size(); ++step) {
        const auto &winner = trace[step];
        if (std::printf("%u\t%u\t%u\t%" PRIu64 "\n",
                        step, winner.order, static_cast<unsigned>(winner.id), winner.count) < 0) {
            throw std::runtime_error("cannot write trace");
        }
    }
    if (std::printf("stop\t%s\n", terminal) < 0 || std::fflush(stdout) != 0) {
        throw std::runtime_error("cannot write stop");
    }
}
}  // namespace

int main(int argc, char **argv) {
    if (argc != 6 || std::string_view(argv[1]) != "read") {
        std::fputs("usage: replay read TABLE.bin CAP EOS_ID PROMPT_IDS_CSV\n", stderr);
        return 64;
    }
    try {
        run(argv[2], decimal(argv[3], cap_limit),
            static_cast<uint16_t>(decimal(argv[4], UINT16_MAX)), prompt_history(argv[5]));
    } catch (const std::exception &error) {
        std::fprintf(stderr, "replay: %s\n", error.what());
        return 1;
    }
}
