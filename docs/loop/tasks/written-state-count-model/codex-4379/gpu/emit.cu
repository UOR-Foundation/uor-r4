#include <cuda_runtime.h>

#include <charconv>
#include <cstdint>
#include <cstdio>
#include <fstream>
#include <stdexcept>
#include <string>
#include <system_error>
#include <vector>

namespace {
constexpr unsigned max_rows = 65536;
constexpr unsigned order_count = 9;
constexpr unsigned block_size = 128;

struct Row {
    uint16_t id;
    uint8_t reset;
    uint8_t mask;
};

struct Event {
    uint32_t position;
    uint16_t id;
    uint8_t order;
    uint8_t valid;
};

__global__ void emit_events(const Row *rows, unsigned count, Event *events) {
    const unsigned position = blockIdx.x * blockDim.x + threadIdx.x;
    if (position >= count) {
        return;
    }

    const Row target = rows[position];
    unsigned context_length = 0;
    if (target.mask && !target.reset) {
        while (context_length < 64 && context_length < position) {
            ++context_length;
            if (rows[position - context_length].reset) {
                break;
            }
        }
    }

    const uint8_t orders[order_count] = {0, 1, 2, 4, 8, 16, 24, 32, 64};
    for (unsigned slot = 0; slot < order_count; ++slot) {
        const uint8_t order = orders[slot];
        const bool eligible = context_length != 0 && order <= context_length;
        events[position * order_count + slot] =
            Event{position, target.id, order, static_cast<uint8_t>(eligible)};
    }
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

unsigned decimal(const char *first, const char *last, unsigned max) {
    unsigned value = 0;
    const auto parsed = std::from_chars(first, last, value);
    if (parsed.ec != std::errc() || parsed.ptr != last || value > max) {
        throw std::runtime_error("invalid input field");
    }
    return value;
}

std::vector<Row> read_rows(const char *path) {
    std::ifstream input(path);
    if (!input) {
        throw std::runtime_error("cannot open input");
    }
    std::vector<Row> rows;
    char line[10];
    while (input.getline(line, sizeof(line))) {
        const std::streamsize length = input.gcount() - (input.eof() ? 0 : 1);
        if (length < 5 || line[1] != '\t' || line[length - 2] != '\t' ||
            rows.size() == max_rows) {
            throw std::runtime_error("invalid or oversized input");
        }
        const auto reset = decimal(line, line + 1, 1);
        const auto id = decimal(line + 2, line + length - 2, UINT16_MAX);
        const auto mask = decimal(line + length - 1, line + length, 1);
        rows.push_back(Row{static_cast<uint16_t>(id), static_cast<uint8_t>(reset),
                           static_cast<uint8_t>(mask)});
    }
    if (input.bad() || !input.eof() || rows.empty() || !rows.front().reset) {
        throw std::runtime_error("input must contain complete rows beginning with reset=1");
    }
    return rows;
}

void write_events(const char *path, const std::vector<Event> &events) {
    std::FILE *output = std::fopen(path, "wx");
    if (output == nullptr) {
        throw std::runtime_error("cannot exclusively create output");
    }
    bool wrote = true;
    for (const Event event : events) {
        if (event.valid && std::fprintf(output, "%u\t%u\t%u\n",
                    static_cast<unsigned>(event.position), static_cast<unsigned>(event.order),
                    static_cast<unsigned>(event.id)) < 0) {
            wrote = false;
            break;
        }
    }
    if (std::fclose(output) != 0 || !wrote) {
        std::remove(path);
        throw std::runtime_error("cannot write output");
    }
}
}  // namespace

int main(int argc, char **argv) {
    if (argc != 3) {
        std::fputs("usage: emit INPUT.tsv OUTPUT.tsv\n", stderr);
        return 64;
    }

    try {
        const auto rows = read_rows(argv[1]);
        const unsigned count = static_cast<unsigned>(rows.size());
        std::vector<Event> events(count * order_count);
        check(cudaSetDevice(0), "cudaSetDevice");
        DeviceArray<Row> device_rows(rows.size());
        DeviceArray<Event> device_events(events.size());
        check(cudaMemcpy(device_rows.data, rows.data(), rows.size() * sizeof(Row),
                         cudaMemcpyHostToDevice), "copy input to GPU");
        emit_events<<<(count + block_size - 1) / block_size, block_size>>>(
            device_rows.data, count, device_events.data);
        check(cudaGetLastError(), "launch emit_events");
        check(cudaDeviceSynchronize(), "execute emit_events");
        check(cudaMemcpy(events.data(), device_events.data, events.size() * sizeof(Event),
                         cudaMemcpyDeviceToHost), "copy events from GPU");
        write_events(argv[2], events);
    } catch (const std::exception &error) {
        std::fprintf(stderr, "emit: %s\n", error.what());
        return 1;
    }
}
