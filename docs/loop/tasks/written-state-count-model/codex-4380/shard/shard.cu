#include <cuda_runtime.h>

#include <array>
#include <cerrno>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>
#include <unistd.h>

namespace {
constexpr unsigned limit = 131072;
constexpr unsigned tile_shift = 8;
constexpr unsigned tile_size = 1u << tile_shift;
constexpr unsigned invalid = UINT32_MAX;
constexpr std::array<unsigned, 9> orders{0, 1, 2, 4, 8, 16, 24, 32, 64};
using Clock = std::chrono::steady_clock;

struct Row {
    uint16_t id;
    uint8_t reset;
    uint8_t mask;
};
static_assert(sizeof(Row) == 4);

__global__ void measure_depth(const Row* rows, uint8_t* depths, unsigned size) {
    const unsigned pos = blockIdx.x * blockDim.x + threadIdx.x;
    if (pos >= size) return;
    unsigned depth = 0;
    while (depth < 64 && depth < pos && !rows[pos - depth].reset) ++depth;
    depths[pos] = depth;
}

// Position breaks ties for merge ranking only. The serialized key omits it.
__device__ int compare_keys(const Row* rows, unsigned order, unsigned left, unsigned right) {
    if (left == right) return 0;
    if (left == invalid) return 1;
    if (right == invalid) return -1;
    for (unsigned i = 0; i <= order; ++i) {
        const uint16_t a = rows[left - order + i].id;
        const uint16_t b = rows[right - order + i].id;
        if (a != b) return a < b ? -1 : 1;
    }
    return 0;
}

__device__ bool precedes(const Row* rows, unsigned order, unsigned left, unsigned right) {
    const auto result = compare_keys(rows, order, left, right);
    return result < 0 || (result == 0 && left < right);
}

__global__ void sort_tiles(const Row* rows, const uint8_t* depths, unsigned* out,
                           unsigned size, unsigned order) {
    __shared__ unsigned sorted[tile_size];
    const unsigned lane = threadIdx.x;
    const unsigned pos = blockIdx.x * blockDim.x + lane;
    const bool eligible = pos < size && rows[pos].mask && !rows[pos].reset && depths[pos] >= order;
    // Padding has a unique rank so global merge destinations never collide.
    sorted[lane] = eligible ? pos : limit + pos;
    __syncthreads();
    for (unsigned width = 2; width <= tile_size; width *= 2) {
        for (unsigned stride = width / 2; stride != 0; stride /= 2) {
            const unsigned peer = lane ^ stride;
            if (lane < peer) {
                const unsigned a = sorted[lane];
                const unsigned b = sorted[peer];
                const bool increasing = (lane & width) == 0;
                const bool less = a >= limit || b >= limit ? a < b : precedes(rows, order, a, b);
                if (less != increasing) {
                    sorted[lane] = b;
                    sorted[peer] = a;
                }
            }
            __syncthreads();
        }
    }
    out[pos] = sorted[lane];
}

__global__ void merge_runs(const Row* rows, const unsigned* in, unsigned* out,
                           unsigned padded, unsigned order, unsigned shift) {
    const unsigned pos = blockIdx.x * blockDim.x + threadIdx.x;
    const unsigned width = 1u << shift;
    const unsigned run = pos >> shift;
    const unsigned pair_start = (run & ~1u) * width;
    const unsigned peer_start = (run ^ 1u) * width;
    const unsigned value = in[pos];
    unsigned low = min(peer_start, padded);
    unsigned high = min(peer_start + width, padded);
    const unsigned begin = low;
    while (low < high) {
        const unsigned mid = low + (high - low) / 2;
        const unsigned other = in[mid];
        const bool less = other >= limit || value >= limit
            ? other < value : precedes(rows, order, other, value);
        if (less) low = mid + 1;
        else high = mid;
    }
    out[pair_start + (pos & (width - 1)) + low - begin] = value;
}

__global__ void count_runs(const Row* rows, const unsigned* sorted, unsigned* counts,
                           unsigned padded, unsigned order) {
    const unsigned pos = blockIdx.x * blockDim.x + threadIdx.x;
    const unsigned index = sorted[pos];
    counts[pos] = 0;
    if (index >= limit || (pos && compare_keys(rows, order, sorted[pos - 1], index) == 0))
        return;

    // Only run heads search, and singleton heads need just one comparison.
    unsigned step = 1;
    while (pos + step < padded && sorted[pos + step] < limit &&
           compare_keys(rows, order, index, sorted[pos + step]) == 0)
        step *= 2;
    unsigned low = pos + step / 2 + 1;
    unsigned high = min(padded, pos + step);
    while (low < high) {
        const unsigned mid = low + (high - low) / 2;
        if (sorted[mid] < limit && compare_keys(rows, order, index, sorted[mid]) == 0)
            low = mid + 1;
        else
            high = mid;
    }
    counts[pos] = low - pos;
}

void check_cuda(cudaError_t result, const char* action) {
    if (result != cudaSuccess)
        throw std::runtime_error(std::string(action) + ": " + cudaGetErrorString(result));
}

void synchronize() {
    check_cuda(cudaGetLastError(), "kernel launch");
    check_cuda(cudaDeviceSynchronize(), "kernel execution");
}

template <class T>
class DeviceBuffer {
    T* ptr_ = nullptr;
public:
    explicit DeviceBuffer(unsigned size) {
        check_cuda(cudaMalloc(&ptr_, size * sizeof(T)), "allocating device buffer");
    }
    ~DeviceBuffer() { cudaFree(ptr_); }
    DeviceBuffer(const DeviceBuffer&) = delete;
    DeviceBuffer& operator=(const DeviceBuffer&) = delete;
    T* get() const { return ptr_; }
};

std::vector<Row> read_rows(const char* filename) {
    std::ifstream input(filename, std::ios::binary);
    if (!input) throw std::runtime_error("cannot open input");
    std::vector<Row> rows;
    rows.reserve(limit);
    std::array<unsigned char, 4> bytes{};
    while (input.read(reinterpret_cast<char*>(bytes.data()), bytes.size())) {
        if (rows.size() == limit) throw std::runtime_error("input exceeds 131072 rows");
        if (bytes[2] > 1 || bytes[3] > 1) throw std::runtime_error("invalid reset or mask");
        if (rows.empty() && !bytes[2]) throw std::runtime_error("first row must reset");
        const auto id = static_cast<uint16_t>(bytes[0] | (unsigned(bytes[1]) << 8));
        rows.push_back({id, bytes[2], bytes[3]});
    }
    if (!input.eof() || input.bad() || input.gcount())
        throw std::runtime_error("input read failure or incomplete row");
    if (rows.empty()) throw std::runtime_error("empty input");
    return rows;
}

class CellFile {
    std::string destination_;
    std::string temporary_;
    FILE* stream_ = nullptr;
public:
    explicit CellFile(const char* name) : destination_(name), temporary_(destination_ + ".tmp.XXXXXX") {
        const int fd = mkstemp(temporary_.data());
        if (fd < 0) throw std::runtime_error("cannot create temporary output");
        stream_ = fdopen(fd, "wb");
        if (!stream_) {
            close(fd);
            unlink(temporary_.c_str());
            throw std::runtime_error("cannot open temporary output stream");
        }
    }
    ~CellFile() {
        if (stream_) fclose(stream_);
        unlink(temporary_.c_str());
    }
    CellFile(const CellFile&) = delete;
    CellFile& operator=(const CellFile&) = delete;

    void write(const std::vector<Row>& rows, unsigned order, unsigned pos, uint64_t count) {
        std::array<uint8_t, 1 + 2 * (64 + 1) + 8> bytes{};
        unsigned n = 0;
        bytes[n++] = static_cast<uint8_t>(order);
        for (unsigned i = pos - order; i <= pos; ++i) {
            bytes[n++] = static_cast<uint8_t>(rows[i].id);
            bytes[n++] = static_cast<uint8_t>(rows[i].id >> 8);
        }
        for (unsigned i = 0; i < 8; ++i) {
            bytes[n++] = static_cast<uint8_t>(count);
            count >>= 8;
        }
        if (fwrite(bytes.data(), 1, n, stream_) != n) throw std::runtime_error("output write failed");
    }

    void publish() {
        const int error = fclose(stream_);
        stream_ = nullptr;
        if (error != 0) throw std::runtime_error("output close failed");
        if (link(temporary_.c_str(), destination_.c_str()) != 0)
            throw std::runtime_error(std::string("cannot publish output: ") + std::strerror(errno));
    }
};

long long elapsed_us(Clock::time_point since) {
    return std::chrono::duration_cast<std::chrono::microseconds>(Clock::now() - since).count();
}

void aggregate(const char* input, const char* output) {
    const auto started = Clock::now();
    const auto rows = read_rows(input);
    const auto read_us = elapsed_us(started);
    const auto size = static_cast<unsigned>(rows.size());
    const unsigned blocks = (size + tile_size - 1) / tile_size;
    const unsigned padded = blocks * tile_size;
    CellFile destination(output);
    auto stage = Clock::now();
    const DeviceBuffer<Row> device_rows(size);
    const DeviceBuffer<uint8_t> depths(size);
    const DeviceBuffer<unsigned> first(padded), second(padded), counts(padded);
    check_cuda(cudaMemcpy(device_rows.get(), rows.data(), size * sizeof(Row), cudaMemcpyHostToDevice),
               "uploading input");
    measure_depth<<<blocks, tile_size>>>(device_rows.get(), depths.get(), size);
    synchronize();

    std::vector<unsigned> host_indices(padded), host_counts(padded);
    std::cerr << "rows=" << size << " read_us=" << read_us
              << " setup_upload_depth_us=" << elapsed_us(stage)
              << " explicit_peak_device_bytes="
              << size * (sizeof(Row) + sizeof(uint8_t)) + 3 * padded * sizeof(unsigned)
              << " per_sort_block_shared_bytes=" << tile_size * sizeof(unsigned) << '\n';
    uint64_t total_events = 0;
    uint64_t total_cells = 0;
    for (const unsigned order : orders) {
        stage = Clock::now();
        unsigned* sorted = first.get();
        unsigned* scratch = second.get();
        sort_tiles<<<blocks, tile_size>>>(device_rows.get(), depths.get(), sorted, size, order);
        for (unsigned shift = tile_shift; (1u << shift) < padded; ++shift) {
            merge_runs<<<blocks, tile_size>>>(device_rows.get(), sorted, scratch, padded, order, shift);
            std::swap(sorted, scratch);
        }
        synchronize();
        const auto sort_us = elapsed_us(stage);
        stage = Clock::now();
        count_runs<<<blocks, tile_size>>>(device_rows.get(), sorted, counts.get(), padded, order);
        synchronize();
        const auto count_us = elapsed_us(stage);
        stage = Clock::now();
        check_cuda(cudaMemcpy(host_indices.data(), sorted, padded * sizeof(unsigned), cudaMemcpyDeviceToHost),
                   "downloading sorted positions");
        check_cuda(cudaMemcpy(host_counts.data(), counts.get(), padded * sizeof(unsigned), cudaMemcpyDeviceToHost),
                   "downloading device counts");
        const auto download_us = elapsed_us(stage);
        stage = Clock::now();
        unsigned cells = 0;
        uint64_t events = 0;
        unsigned eligible = 0;
        while (eligible < padded && host_indices[eligible] < limit) {
            const unsigned pos = host_indices[eligible];
            const unsigned count = host_counts[eligible];
            if (pos >= size || pos < order || count > size)
                throw std::runtime_error("invalid device output");
            if (count) {
                destination.write(rows, order, pos, count);
                ++cells;
                events += count;
            }
            ++eligible;
        }
        if (events != eligible) throw std::runtime_error("device counts do not cover eligible rows");
        total_events += events;
        total_cells += cells;
        std::cerr << "order=" << order << " events=" << events << " cells=" << cells
                  << " sort_us=" << sort_us << " count_us=" << count_us
                  << " download_us=" << download_us << " serialize_us=" << elapsed_us(stage) << '\n';
    }
    stage = Clock::now();
    destination.publish();
    std::cerr << "events=" << total_events << " cells=" << total_cells
              << " publish_us=" << elapsed_us(stage) << " total_us=" << elapsed_us(started) << '\n';
}
} // namespace

int main(int argc, char** argv) {
    if (argc != 3) {
        std::cerr << "usage: shard INPUT.bin OUTPUT.cells\n";
        return 2;
    }
    try {
        aggregate(argv[1], argv[2]);
    } catch (const std::exception& error) {
        std::cerr << "shard: " << error.what() << '\n';
        return 1;
    }
}
