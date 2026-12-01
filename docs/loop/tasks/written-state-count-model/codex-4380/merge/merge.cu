#include <cuda_runtime.h>

#include <algorithm>
#include <array>
#include <chrono>
#include <charconv>
#include <cstdint>
#include <cstdio>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <limits>
#include <memory>
#include <queue>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>
#include <unistd.h>
#include <sys/stat.h>

namespace fs = std::filesystem;
using Clock = std::chrono::steady_clock;

constexpr std::array<uint8_t, 9> orders{0, 1, 2, 4, 8, 16, 24, 32, 64};
constexpr size_t header_bytes = 80;
constexpr size_t fan_in = 128;
constexpr size_t max_shards = 4096;
constexpr unsigned batch_size = 65536;
// A suffix has at most 2^16 successors. The final pass flushes only
// at suffix boundaries. The contribution buffer can also flush within
// the suffix because election begins only after candidate reduction.
constexpr unsigned capacity = batch_size * 2;

void check(cudaError_t result) {
    if (result != cudaSuccess) throw std::runtime_error(cudaGetErrorString(result));
}

template<class T> struct Device {
    T* data = nullptr;
    size_t bytes;
    explicit Device(size_t n) : bytes(n * sizeof(T)) {
        check(cudaMalloc(reinterpret_cast<void**>(&data), bytes));
    }
    Device(const Device&) = delete;
    Device& operator=(const Device&) = delete;
    ~Device() { cudaFree(data); }

    void upload(const T* src, size_t n) {
        check(cudaMemcpy(data, src, n * sizeof(T), cudaMemcpyHostToDevice));
    }
    void download(T* dst, size_t n) {
        check(cudaMemcpy(dst, data, n * sizeof(T), cudaMemcpyDeviceToHost));
    }
};

__global__ void sum_counts(const uint64_t* counts, const unsigned* offsets,
                           unsigned n, uint64_t* totals, unsigned* overflow) {
    unsigned i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    uint64_t sum = 0;
    for (unsigned j = offsets[i]; j < offsets[i + 1]; ++j) {
        if (UINT64_MAX - sum < counts[j]) {
            atomicExch(overflow, 1u);
            return;
        }
        sum += counts[j];
    }
    totals[i] = sum;
}

__global__ void elect(const uint64_t* counts, const uint16_t* ids,
                      const unsigned* offsets, unsigned n, unsigned* winners) {
    unsigned i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    unsigned best = offsets[i];
    for (unsigned j = best + 1; j < offsets[i + 1]; ++j) {
        if (counts[j] > counts[best] ||
            (counts[j] == counts[best] && ids[j] < ids[best])) {
            best = j;
        }
    }
    winners[i] = best;
}

struct Key {
    uint8_t order = 0;
    std::array<uint16_t, 64> ids{};

    bool operator<(const Key& other) const {
        if (order != other.order) return order < other.order;
        return std::lexicographical_compare(ids.begin(), ids.begin() + order,
                                            other.ids.begin(), other.ids.begin() + order);
    }
    bool operator==(const Key& other) const {
        return order == other.order &&
            std::equal(ids.begin(), ids.begin() + order, other.ids.begin());
    }
};

struct Cell {
    Key key;
    uint16_t id = 0;
    uint64_t count = 0;

    bool operator<(const Cell& other) const {
        if (key == other.key) return id < other.id;
        return key < other.key;
    }
};

template<class T> void encode(char*& dst, T value) {
    for (unsigned i = 0; i < sizeof(T); ++i) *dst++ = (value >> (8 * i)) & 255;
}
template<class T> T decode(const unsigned char*& src) {
    T value = 0;
    for (unsigned i = 0; i < sizeof(T); ++i) value |= T(*src++) << (8 * i);
    return value;
}

void write_cell(std::ostream& out, const Cell& cell, bool include_order) {
    char bytes[139];
    char* pos = bytes;
    if (include_order) encode(pos, cell.key.order);
    for (unsigned i = 0; i < cell.key.order; ++i) encode(pos, cell.key.ids[i]);
    encode(pos, cell.id);
    encode(pos, cell.count);
    out.write(bytes, pos - bytes);
}

class Reader {
    fs::path path;
    std::array<char, 65536> buffer;
    std::ifstream in;
    bool have_previous = false;

public:
    Cell cell;
    explicit Reader(const fs::path& source) : path(source) {
        in.rdbuf()->pubsetbuf(buffer.data(), buffer.size());
        in.open(path, std::ios::binary);
        if (!in) throw std::runtime_error("cannot open " + path.string());
    }
    bool advance() {
        int order = in.get();
        if (order == EOF && in.eof() && !in.bad()) return false;
        if (std::find(orders.begin(), orders.end(), order) == orders.end()) {
            throw std::runtime_error("invalid order in " + path.string());
        }
        unsigned char bytes[138];
        if (!in.read(reinterpret_cast<char*>(bytes), 10 + 2 * order)) {
            throw std::runtime_error("truncated record in " + path.string());
        }
        const unsigned char* pos = bytes;
        Cell next;
        next.key.order = order;
        for (int i = 0; i < order; ++i) next.key.ids[i] = decode<uint16_t>(pos);
        next.id = decode<uint16_t>(pos);
        next.count = decode<uint64_t>(pos);
        if (!next.count || (have_previous && !(cell < next))) {
            throw std::runtime_error("zero count or non-increasing record in " + path.string());
        }
        cell = next;
        have_previous = true;
        return true;
    }
};

struct Metrics {
    uint64_t source_cells = 0;
    uint64_t intermediate_cells = 0;
    uint64_t global_cells = 0;
    uint64_t global_winners = 0;
    uint64_t bytes_written = 0;
    uint64_t reduction_batches = 0;
    uint64_t election_batches = 0;
    uint64_t retained = 0;
    uint64_t artifact_bytes = 0;
    Clock::duration device_time{};
};

class Gpu {
    Device<uint64_t> counts{capacity}, totals{capacity};
    Device<unsigned> offsets{capacity + 1}, winners{capacity}, overflow{1};
    Device<uint16_t> ids{capacity};
    Metrics& metrics;

public:
    explicit Gpu(Metrics& m) : metrics(m) {}
    size_t bytes() const {
        return counts.bytes + totals.bytes + offsets.bytes + winners.bytes +
            overflow.bytes + ids.bytes;
    }
    void reduce(const std::vector<uint64_t>& contributions,
                const std::vector<unsigned>& segments, std::vector<uint64_t>& result) {
        auto start = Clock::now();
        unsigned n = segments.size() - 1;
        result.resize(n);
        counts.upload(contributions.data(), contributions.size());
        offsets.upload(segments.data(), segments.size());
        check(cudaMemset(overflow.data, 0, sizeof(unsigned)));
        sum_counts<<<(n + 255) / 256, 256>>>(counts.data, offsets.data, n,
                                              totals.data, overflow.data);
        check(cudaGetLastError());
        unsigned failure;
        overflow.download(&failure, 1);
        if (failure) throw std::runtime_error("global u64 count overflow");
        totals.download(result.data(), n);
        metrics.device_time += Clock::now() - start;
        ++metrics.reduction_batches;
    }
    void select(const std::vector<uint64_t>& supports, const std::vector<uint16_t>& targets,
                const std::vector<unsigned>& segments, std::vector<unsigned>& result) {
        auto start = Clock::now();
        unsigned n = segments.size() - 1;
        result.resize(n);
        counts.upload(supports.data(), supports.size());
        ids.upload(targets.data(), targets.size());
        offsets.upload(segments.data(), segments.size());
        elect<<<(n + 255) / 256, 256>>>(counts.data, ids.data, offsets.data, n, winners.data);
        check(cudaGetLastError());
        winners.download(result.data(), n);
        metrics.device_time += Clock::now() - start;
        ++metrics.election_batches;
    }
};

// Better rows have larger support. The smallest exact suffix wins a support tie.
// This comparator leaves the worst retained row on top of a priority queue.
struct Better {
    bool operator()(const Cell& a, const Cell& b) const {
        if (a.count != b.count) return a.count > b.count;
        return a.key < b.key;
    }
};

using TierCounts = std::array<size_t, orders.size()>;
// Frozen by the context-only census in codex-4387/evidence/context-support.json.
constexpr size_t exact_4387_budget = 20395534;
constexpr TierCounts default_4387_rows{1, 4068, 182102, 141635, 98055, 60700, 43956, 34451, 36595};
constexpr TierCounts exact_4387_rows{1, 4068, 182102, 141634, 98056, 60700, 43956, 34451, 36595};
constexpr TierCounts observed_4387{1, 4068, 364205, 283271, 196111, 121402, 87912, 68904, 36949};

class Pack {
    const size_t budget;
    const bool exact;
    TierCounts observed{};
    std::array<std::priority_queue<Cell, std::vector<Cell>, Better>, orders.size()> tiers;

    static void header(std::ostream& out, const TierCounts& counts) {
        char bytes[header_bytes];
        std::copy_n("UORESC01", 8, bytes);
        char* pos = bytes + 8;
        for (size_t n : counts) encode(pos, uint64_t(n));
        out.write(bytes, sizeof(bytes));
    }

public:
    explicit Pack(size_t bytes, bool exact = false) : budget(bytes), exact(exact) {
        if (exact && budget != exact_4387_budget) {
            throw std::runtime_error("exact-4387 requires the frozen table budget");
        }
    }

    void offer(const Cell& cell) {
        size_t tier = std::find(orders.begin(), orders.end(), cell.key.order) - orders.begin();
        size_t cap = tier == 0 ? 1 : (budget - header_bytes) / (10 + 2 * cell.key.order);
        if (exact) ++observed[tier];
        auto& rows = tiers[tier];
        if (!cap) return;
        if (rows.size() == cap) {
            if (!Better{}(cell, rows.top())) return;
            rows.pop();
        }
        rows.push(cell);
    }

    void write(std::ostream& out, Metrics& metrics, std::ostream* exact_out = nullptr) {
        TierCounts kept{};
        kept[0] = tiers[0].size();
        size_t remaining = budget - header_bytes;
        if (remaining < kept[0] * 10) {
            throw std::runtime_error("budget too small for observed unconditional winner");
        }
        remaining -= kept[0] * 10;
        size_t share = remaining / (orders.size() - 1);
        for (size_t i = 1; i < tiers.size(); ++i) {
            size_t width = 10 + 2 * orders[i];
            kept[i] = std::min(tiers[i].size(), share / width);
            remaining -= kept[i] * width;
        }
        for (size_t i = tiers.size() - 1; i != 0; --i) {
            size_t width = 10 + 2 * orders[i];
            size_t added = std::min(tiers[i].size() - kept[i], remaining / width);
            kept[i] += added;
            remaining -= added * width;
        }

        if (exact != (exact_out != nullptr)) {
            throw std::runtime_error("inconsistent exact-4387 output");
        }
        if (exact) {
            size_t exact_bytes = header_bytes;
            for (size_t i = 0; i < tiers.size(); ++i) {
                // The last seven inventory counts are censored lower bounds.
                if ((i < 2 ? observed[i] != observed_4387[i] : observed[i] < observed_4387[i]) ||
                    tiers[i].size() < exact_4387_rows[i]) {
                    throw std::runtime_error("winner supply disagrees with the 4387 context census");
                }
                exact_bytes += exact_4387_rows[i] * (10 + 2 * orders[i]);
            }
            if (kept != default_4387_rows || exact_bytes != budget) {
                throw std::runtime_error("retention disagrees with the frozen 4387 rows or budget");
            }
            header(*exact_out, exact_4387_rows);
        }
        header(out, kept);

        for (size_t i = 0; i < tiers.size(); ++i) {
            auto& tier = tiers[i];
            size_t exact_kept = exact ? exact_4387_rows[i] : kept[i];
            size_t shared = std::min(kept[i], exact_kept);
            size_t largest = std::max(kept[i], exact_kept);
            while (tier.size() > largest) tier.pop();
            // Worst rows come out first. Record the rank boundary before sorting by key.
            std::vector<Cell> boundary;
            while (tier.size() > shared) {
                boundary.push_back(tier.top());
                tier.pop();
            }
            std::vector<Cell> rows;
            rows.reserve(shared);
            while (!tier.empty()) {
                rows.push_back(tier.top());
                tier.pop();
            }
            std::sort(rows.begin(), rows.end());
            if (largest != shared) {
                std::sort(boundary.begin(), boundary.end());
                std::ostream& larger = kept[i] > exact_kept ? out : *exact_out;
                auto main = rows.begin();
                auto extra = boundary.begin();
                while (main != rows.end() || extra != boundary.end()) {
                    if (extra == boundary.end() || (main != rows.end() && *main < *extra)) {
                        write_cell(larger, *main++, false);
                    } else {
                        write_cell(larger, *extra++, false);
                    }
                }
                std::ostream& smaller = kept[i] < exact_kept ? out : *exact_out;
                for (const Cell& row : rows) write_cell(smaller, row, false);
            } else {
                for (const Cell& row : rows) {
                    write_cell(out, row, false);
                    if (exact_out) write_cell(*exact_out, row, false);
                }
            }
            metrics.retained += kept[i];
        }
        metrics.artifact_bytes = budget - remaining;
    }
};

class Batch {
    Gpu& gpu;
    Pack* pack;
    std::ostream* candidate_output;
    Metrics& metrics;
    std::vector<Cell> candidates, election;
    std::vector<uint64_t> contributions, totals, supports;
    std::vector<uint16_t> ids;
    std::vector<unsigned> candidate_offsets, suffix_offsets, winners;

public:
    Batch(Gpu& gpu, Pack* pack, std::ostream* candidate_output, Metrics& metrics)
        : gpu(gpu), pack(pack), candidate_output(candidate_output), metrics(metrics) {
        contributions.reserve(capacity);
        candidates.reserve(capacity);
        if (pack) election.reserve(capacity);
    }

    void flush_election() {
        if (election.empty()) return;
        supports.clear();
        ids.clear();
        suffix_offsets.clear();
        for (unsigned i = 0; i < election.size(); ++i) {
            if (i == 0 || !(election[i - 1].key == election[i].key)) suffix_offsets.push_back(i);
            supports.push_back(election[i].count);
            ids.push_back(election[i].id);
        }
        suffix_offsets.push_back(election.size());
        gpu.select(supports, ids, suffix_offsets, winners);
        for (unsigned winner : winners) pack->offer(election[winner]);
        metrics.global_winners += winners.size();
        election.clear();
    }

    void flush_reduction() {
        if (candidates.empty()) return;
        candidate_offsets.push_back(contributions.size());
        gpu.reduce(contributions, candidate_offsets, totals);
        for (unsigned i = 0; i < candidates.size(); ++i) {
            Cell& row = candidates[i];
            row.count = totals[i];
            if (pack && !election.empty() && election.size() >= batch_size &&
                !(election.back().key == row.key)) {
                flush_election();
            }
            if (pack) election.push_back(row);
            if (candidate_output) {
                write_cell(*candidate_output, row, true);
                metrics.bytes_written += 11 + 2 * row.key.order;
            }
        }
        if (pack) metrics.global_cells += candidates.size();
        candidate_offsets.clear();
        candidates.clear();
        contributions.clear();
    }

    void append(const Cell& row) {
        if (candidates.empty() || candidates.back() < row) {
            if (contributions.size() >= batch_size) flush_reduction();
            candidate_offsets.push_back(contributions.size());
            candidates.push_back(row);
        }
        contributions.push_back(row.count);
    }

    void finish() {
        flush_reduction();
        if (pack) flush_election();
    }
};

struct Earlier {
    bool operator()(const Reader* a, const Reader* b) const { return b->cell < a->cell; }
};

void merge_group(const std::vector<fs::path>& paths, Gpu& gpu, Pack* pack,
                 std::ostream* candidate_output, Metrics& metrics, bool originals) {
    std::vector<std::unique_ptr<Reader>> readers;
    std::priority_queue<Reader*, std::vector<Reader*>, Earlier> sorted;
    Batch batch(gpu, pack, candidate_output, metrics);
    for (const auto& path : paths) {
        readers.push_back(std::make_unique<Reader>(path));
        if (readers.back()->advance()) sorted.push(readers.back().get());
    }
    while (!sorted.empty()) {
        Reader* reader = sorted.top();
        sorted.pop();
        batch.append(reader->cell);
        ++(originals ? metrics.source_cells : metrics.intermediate_cells);
        if (reader->advance()) sorted.push(reader);
    }
    batch.finish();
}

std::vector<fs::path> read_paths(const fs::path& list) {
    std::ifstream in(list);
    if (!in) throw std::runtime_error("cannot open shard list");
    std::vector<fs::path> paths;
    // Verify identity once up front, including hardlink aliases.
    std::vector<std::pair<dev_t, ino_t>> identities;
    std::string line;
    while (std::getline(in, line)) {
        if (line.empty() || line.find('\0') != std::string::npos || paths.size() == max_shards) {
            throw std::runtime_error("empty, invalid or excessive shard list");
        }
        struct stat status {};
        if (stat(line.c_str(), &status) != 0 || !S_ISREG(status.st_mode)) {
            throw std::runtime_error("missing or non-regular shard " + line);
        }
        auto identity = std::make_pair(status.st_dev, status.st_ino);
        if (std::find(identities.begin(), identities.end(), identity) != identities.end()) {
            throw std::runtime_error("duplicate shard " + line);
        }
        identities.push_back(identity);
        paths.push_back(std::move(line));
    }
    if (in.bad() || paths.empty()) throw std::runtime_error("empty or unreadable shard list");
    return paths;
}

class Scratch {
    fs::path root;
public:
    explicit Scratch(const fs::path& output) {
        std::string pattern = output.string() + ".merge.XXXXXX";
        if (!mkdtemp(pattern.data())) throw std::runtime_error("cannot create merge scratch");
        root = std::move(pattern);
    }
    ~Scratch() {
        std::error_code ec;
        fs::remove_all(root, ec);
    }
    fs::path file(const std::string& name) const { return root / name; }
};

std::ofstream open_output(const fs::path& path) {
    std::ofstream out;
    out.exceptions(std::ios::failbit | std::ios::badbit);
    out.open(path, std::ios::binary);
    return out;
}

void run(size_t budget, const fs::path& output, const fs::path& list,
         const fs::path& global_output, const fs::path& exact_output) {
    auto start = Clock::now();
    Pack pack(budget, !exact_output.empty());
    auto paths = read_paths(list);
    size_t shard_count = paths.size();
    if (fs::exists(output) || (!global_output.empty() &&
        (fs::exists(global_output) || fs::absolute(global_output).lexically_normal() ==
            fs::absolute(output).lexically_normal()))) {
        throw std::runtime_error("merge output already exists or aliases global output");
    }
    if (!exact_output.empty() &&
        (fs::exists(exact_output) || fs::absolute(exact_output).lexically_normal() ==
            fs::absolute(output).lexically_normal() || fs::absolute(exact_output).lexically_normal() ==
            fs::absolute(global_output).lexically_normal())) {
        throw std::runtime_error("exact output already exists or aliases another output");
    }
    Scratch scratch(output);
    cudaDeviceProp properties{};
    check(cudaGetDeviceProperties(&properties, 0));
    check(cudaSetDevice(0));
    size_t start_free, total_memory, free_after;
    check(cudaMemGetInfo(&start_free, &total_memory));
    Metrics metrics;
    Gpu gpu(metrics);
    bool originals = true;
    unsigned level = 0;
    while (paths.size() > fan_in) {
        std::vector<fs::path> next;
        for (size_t begin = 0; begin < paths.size(); begin += fan_in) {
            size_t end = std::min(begin + fan_in, paths.size());
            fs::path path = scratch.file(std::to_string(level) + "-" + std::to_string(begin));
            auto out = open_output(path);
            merge_group({paths.begin() + begin, paths.begin() + end}, gpu, nullptr, &out,
                        metrics, originals);
            out.close();
            next.push_back(path);
        }
        if (!originals) for (const auto& path : paths) fs::remove(path);
        paths = std::move(next);
        originals = false;
        ++level;
    }
    std::ofstream global_stream;
    fs::path staged_global = scratch.file("global.cells");
    if (!global_output.empty()) global_stream = open_output(staged_global);
    merge_group(paths, gpu, &pack, global_output.empty() ? nullptr : &global_stream,
                metrics, originals);
    if (!global_output.empty()) global_stream.close();
    fs::path artifact = scratch.file("artifact.bin");
    auto out = open_output(artifact);
    fs::path staged_exact = scratch.file("exact.bin");
    std::ofstream exact_stream;
    if (!exact_output.empty()) exact_stream = open_output(staged_exact);
    pack.write(out, metrics, exact_output.empty() ? nullptr : &exact_stream);
    if (!exact_output.empty()) exact_stream.close();
    out.close();

    check(cudaMemGetInfo(&free_after, &total_memory));
    // A hard link publishes the completed artifact without replacing a concurrent output.
    if (!global_output.empty()) fs::create_hard_link(staged_global, global_output);
    if (!exact_output.empty()) fs::create_hard_link(staged_exact, exact_output);
    fs::create_hard_link(artifact, output);
    uint64_t wall_us = std::chrono::duration_cast<std::chrono::microseconds>(
        Clock::now() - start).count();
    uint64_t device_us = std::chrono::duration_cast<std::chrono::microseconds>(
        metrics.device_time).count();
    std::cerr << "stage=merge device=\"" << properties.name << "\""
              << " shard_files=" << shard_count << " merge_levels=" << level + 1
              << " fan_in=" << fan_in << " source_cells=" << metrics.source_cells
              << " intermediate_cells=" << metrics.intermediate_cells
              << " global_cells=" << metrics.global_cells
              << " global_winners=" << metrics.global_winners
              << " reduction_batches=" << metrics.reduction_batches
              << " election_batches=" << metrics.election_batches
              << " retained=" << metrics.retained
              << " artifact_bytes=" << metrics.artifact_bytes
              << " working_output_bytes=" << metrics.bytes_written
              << " gpu_allocated_bytes=" << gpu.bytes()
              << " gpu_free_before_bytes=" << start_free
              << " gpu_free_after_bytes=" << free_after
              << " gpu_total_bytes=" << total_memory
              << " wall_us=" << wall_us << " device_transfer_and_compute_us=" << device_us << '\n';
}

// Exercise the production serializer at its frozen counts without initializing CUDA.
void finite_pack(const fs::path& dir) {
    if (!fs::create_directory(dir)) throw std::runtime_error("finite pack directory must be new");
    Pack legacy(exact_4387_budget);
    Pack dual(exact_4387_budget, true);
    Pack short_supply(exact_4387_budget, true);
    auto global = open_output(dir / "global.cells");
    for (size_t tier = 0; tier < orders.size(); ++tier) {
        for (size_t index = 0; index < observed_4387[tier]; ++index) {
            Cell cell;
            cell.key.order = orders[tier];
            if (tier != 0) cell.key.ids[0] = tier == 1 ? index : index / 1024;
            if (tier >= 2) cell.key.ids[1] = index % 1024;
            cell.id = 100;
            cell.count = 1 + index % 7;
            write_cell(global, cell, true);
            // The higher successor ID ties on support and must lose.
            Cell tied = cell;
            ++tied.id;
            write_cell(global, tied, true);
            legacy.offer(cell);
            dual.offer(cell);
            if (tier != 1) short_supply.offer(cell);
        }
    }
    global.close();
    Metrics metrics;
    bool rejected = false;
    try {
        std::ostringstream out, exact;
        short_supply.write(out, metrics, &exact);
    } catch (const std::runtime_error& error) {
        rejected = std::string(error.what()) == "winner supply disagrees with the 4387 context census";
    }
    if (!rejected) throw std::runtime_error("finite pack accepted deficient winner supply");
    auto legacy_out = open_output(dir / "legacy.bin");
    legacy.write(legacy_out, metrics);
    legacy_out.close();
    auto default_out = open_output(dir / "default.bin");
    auto exact_out = open_output(dir / "exact.bin");
    dual.write(default_out, metrics, &exact_out);
    default_out.close();
    exact_out.close();
}

int main(int argc, char** argv) {
    try {
        if (argc == 3 && std::string(argv[1]) == "--finite-pack") {
            finite_pack(argv[2]);
            return 0;
        }
        bool exact = argc == 7 && std::string(argv[5]) == "--exact-4387" && argv[6][0] != '\0' &&
                     argv[4][0] != '\0';
        if (argc != 4 && argc != 5 && !exact) {
            throw std::runtime_error("usage: merge MAX_TABLE_BYTES OUTPUT.bin SHARDS.list [GLOBAL.cells [--exact-4387 EXACT.bin]]");
        }
        size_t budget = 0;
        std::string text(argv[1]);
        auto result = std::from_chars(text.data(), text.data() + text.size(), budget);
        if (result.ec != std::errc{} || result.ptr != text.data() + text.size() ||
            budget < header_bytes) {
            throw std::runtime_error("invalid table budget");
        }
        run(budget, argv[2], argv[3], argc >= 5 ? argv[4] : "", exact ? argv[6] : "");
        return 0;
    } catch (const std::exception& e) {
        std::cerr << "merge: " << e.what() << '\n';
        return 1;
    }
}
