// CUDA backend for the typed integer role_action operator. device_packet.rs
// defines its little-endian packet. Each case owns its output slots.
#include <cuda_runtime.h>

#include <cerrno>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fcntl.h>
#include <fstream>
#include <limits>
#include <stdexcept>
#include <string>
#include <unistd.h>
#include <vector>

constexpr uint32_t MAGIC = 0x31414352;
constexpr uint32_t FIT = 1;
constexpr uint32_t REPLAY = 2;
constexpr uint32_t ABSENT = UINT32_MAX;
constexpr uint32_t LITERAL = 1;
constexpr uint32_t COPY = 2;
constexpr uint32_t STOP = 3;
constexpr uint32_t ADVANCE = 4;
constexpr uint32_t MAX_ROWS = 8192;
constexpr uint32_t MAX_CAP = 64;
constexpr uint32_t MAX_CASES = 65536;
constexpr uint32_t MAX_TAPE = 16 * 1024 * 1024;
constexpr uint32_t MAX_SIGNATURES = 16;
constexpr uint32_t AXIS_WORDS = 64 * 8;
constexpr uint32_t ROOT_WORDS = 16 * 8;

struct Header {
    uint32_t magic, mode, rows, cases, tape_ids, cap, vocabulary, signature_count;
};
struct Key {
    int32_t instruction[32];
    uint32_t completed, recent[2];
};
struct Action {
    uint32_t kind, a, b;
};
struct Candidate {
    Action action;
    uint32_t token, source, period;
};
struct Row {
    Key key;
    Action action;
    uint32_t votes[2];
};
struct TurnCase {
    Key key;
    uint32_t offset, length, start, end, period, other_ends[2], eos;
    Candidate target;
};
struct State {
    uint32_t completed, recent[2], cursor, period;
};
struct Step {
    Candidate candidate;
    State state;
    uint32_t distance, votes;
};
struct Replay {
    uint32_t outcome, steps;
    Step output[MAX_CAP];
};
struct Credit {
    uint32_t token, joint;
};

static_assert(sizeof(Header) == 8 * sizeof(uint32_t));
static_assert(sizeof(Row) == 40 * sizeof(uint32_t));
static_assert(sizeof(TurnCase) == 49 * sizeof(uint32_t));
static_assert(sizeof(Step) == 13 * sizeof(uint32_t));
static_assert(sizeof(Replay) == (2 + 13 * MAX_CAP) * sizeof(uint32_t));
static_assert(sizeof(Credit) == 2 * sizeof(uint32_t));

__device__ bool same_action(Action left, Action right) {
    return left.kind == right.kind && left.a == right.a && left.b == right.b;
}

__device__ bool is_boundary(uint32_t id, const TurnCase &turn) {
    return id == turn.eos || id == turn.period || id == turn.other_ends[0] || id == turn.other_ends[1];
}

__device__ bool resolve(const TurnCase &turn, const uint32_t *tape, Action action,
                        Candidate &candidate) {
    if (action.kind == LITERAL && action.a != turn.eos) {
        candidate = {action, action.a, ABSENT, ABSENT};
        return true;
    }
    if (action.kind == STOP) {
        candidate = {action, turn.eos, ABSENT, ABSENT};
        return true;
    }
    if (action.kind != COPY) {
        return false;
    }
    const uint32_t *ids = tape + turn.offset;
    uint32_t found = ABSENT;
    for (uint32_t source = turn.start + 2; source < turn.end; ++source) {
        if (ids[source - 2] != action.a || ids[source - 1] != action.b ||
            is_boundary(ids[source - 2], turn) || is_boundary(ids[source - 1], turn) ||
            is_boundary(ids[source], turn)) {
            continue;
        }
        uint32_t period = source + 1;
        while (period < turn.end && !is_boundary(ids[period], turn)) {
            ++period;
        }
        if (period == turn.end || ids[period] != turn.period) {
            continue;
        }
        if (found != ABSENT) {
            return false;
        }
        found = source;
        candidate = {action, ids[source], source, period};
    }
    return found != ABSENT;
}

__device__ bool distance(const Key &query, const Key &row, uint32_t &distance_word) {
    if (query.completed != row.completed || query.recent[0] != row.recent[0] ||
        query.recent[1] != row.recent[1]) {
        return false;
    }
    distance_word = 0;
    for (uint32_t site = 0; site < 32; ++site) {
        const int32_t delta = query.instruction[site] - row.instruction[site];
        distance_word += delta >= 0 ? delta : -delta;
    }
    return true;
}

// The D11 table supplies a permutation of eight signed coordinates per phase.
// Accumulation remains local to a token's four codebook blocks and its reversed
// instruction slot. Both fitting and replay consume this recomputed key.
__global__ void role_action_project(TurnCase *turns, const uint32_t *tape,
                                    const uint32_t *packed_roots, const uint32_t *signatures,
                                    const uint32_t *axes, const int32_t *roots,
                                    uint32_t case_count, uint32_t signature_count, Key *output) {
    const uint32_t index = blockIdx.x * blockDim.x + threadIdx.x;
    if (index >= case_count) {
        return;
    }
    TurnCase &turn = turns[index];
    Key key = turn.key;
    for (uint32_t coordinate = 0; coordinate < 32; ++coordinate) {
        key.instruction[coordinate] = 0;
    }
    uint32_t start = turn.start;
    for (uint32_t signature = 0; signature < signature_count; ++signature) {
        Candidate candidate;
        const Action copy = {COPY, signatures[2 * signature], signatures[2 * signature + 1]};
        if (resolve(turn, tape, copy, candidate) && candidate.period + 1 > start) {
            start = candidate.period + 1;
        }
    }
    if (turn.end - start > 128) {
        start = turn.end - 128;
    }
    for (uint32_t slot = 0; slot < turn.end - start; ++slot) {
        const uint32_t id = tape[turn.offset + turn.end - 1 - slot];
        const uint32_t packed = packed_roots[id];
        const uint32_t phase = 1 + slot % 63;
        for (uint32_t block = 0; block < 4; ++block) {
            const uint32_t root = (packed >> (4 * block)) & 15;
            for (uint32_t axis = 0; axis < 8; ++axis) {
                const uint32_t code = axes[8 * phase + axis];
                const int32_t coordinate = roots[8 * root + (code & 7)];
                key.instruction[8 * block + axis] += (code & 8) == 0 ? coordinate : -coordinate;
            }
        }
    }
    turn.key = key;
    output[index] = key;
}

__device__ bool before(Action left, Action right) {
    if (left.kind != right.kind) {
        return left.kind < right.kind;
    }
    if (left.a != right.a) {
        return left.a < right.a;
    }
    return left.b < right.b;
}

__device__ bool prefers(Candidate candidate, uint32_t dist, uint32_t votes, const Step &best) {
    if (best.candidate.action.kind == 0 || dist != best.distance) {
        return best.candidate.action.kind == 0 || dist < best.distance;
    }
    if (votes != best.votes) {
        return votes > best.votes;
    }
    if (candidate.source != best.candidate.source) {
        return candidate.source < best.candidate.source;
    }
    return before(candidate.action, best.candidate.action);
}

__global__ void role_action_fit(const Row *rows, const TurnCase *turns, const uint32_t *tape,
                                uint32_t row_count, uint32_t case_count, Credit *output) {
    const uint32_t index = blockIdx.x * blockDim.x + threadIdx.x;
    if (index >= row_count) {
        return;
    }
    const Row &row = rows[index];
    Credit credit{};
    for (uint32_t case_index = 0; case_index < case_count; ++case_index) {
        const TurnCase &turn = turns[case_index];
        uint32_t dist;
        Candidate offer;
        if (!distance(turn.key, row.key, dist) || dist != 0 ||
            !resolve(turn, tape, row.action, offer) || offer.token != turn.target.token) {
            continue;
        }
        ++credit.token;
        if (same_action(offer.action, turn.target.action) && offer.source == turn.target.source &&
            offer.period == turn.target.period) {
            ++credit.joint;
        }
    }
    output[index] = credit;
}

__device__ Step next_step(const Row *rows, uint32_t row_count, const TurnCase &turn,
                          const uint32_t *tape, State &state, Key &key, uint32_t arm,
                          uint32_t &previous, uint32_t &previous_token) {
    if (state.cursor != ABSENT) {
        const uint32_t *ids = tape + turn.offset;
        const uint32_t address = state.cursor;
        if (previous < turn.start || previous >= turn.end || previous + 1 != address ||
            address > state.period || state.period >= turn.end ||
            ids[previous] != previous_token || ids[state.period] != turn.period ||
            (address != state.period && is_boundary(ids[address], turn))) {
            return {{{ABSENT, 0, 0}, 0, ABSENT, ABSENT}, state, ABSENT, 0};
        }
        const Candidate advance = {{ADVANCE, 0, 0}, ids[address], address, state.period};
        if (address == state.period) {
            state.cursor = state.period = ABSENT;
            previous = previous_token = ABSENT;
            ++state.completed;
            state.recent[0] = state.recent[1] = ABSENT;
        } else {
            ++state.cursor;
            previous = advance.source;
            previous_token = advance.token;
        }
        return {advance, state, ABSENT, 0};
    }
    key.completed = state.completed;
    key.recent[0] = state.recent[0];
    key.recent[1] = state.recent[1];
    Step best{};
    for (uint32_t index = 0; index < row_count; ++index) {
        const Row &row = rows[index];
        uint32_t dist;
        Candidate candidate;
        const uint32_t votes = row.votes[arm];
        if (votes != 0 && distance(key, row.key, dist) &&
            resolve(turn, tape, row.action, candidate) && prefers(candidate, dist, votes, best)) {
            best.candidate = candidate;
            best.distance = dist;
            best.votes = votes;
        }
    }
    if (best.candidate.action.kind == LITERAL) {
        state.recent[0] = state.recent[1];
        state.recent[1] = best.candidate.token;
    } else if (best.candidate.action.kind == COPY) {
        state.cursor = best.candidate.source + 1;
        state.period = best.candidate.period;
        previous = best.candidate.source;
        previous_token = best.candidate.token;
    }
    best.state = state;
    return best;
}

__global__ void role_action_replay(const Row *rows, const TurnCase *turns, const uint32_t *tape,
                                   const uint32_t *signatures, uint32_t signature_count,
                                   uint32_t row_count, uint32_t case_count, uint32_t cap, Replay *output) {
    const uint32_t index = blockIdx.x * blockDim.x + threadIdx.x;
    if (index >= 2 * case_count) {
        return;
    }
    const TurnCase &turn = turns[index / 2];
    Replay &reply = output[index];
    bool has_declaration = false;
    for (uint32_t signature = 0; signature < signature_count && !has_declaration; ++signature) {
        Candidate candidate;
        const Action copy = {COPY, signatures[2 * signature], signatures[2 * signature + 1]};
        has_declaration = resolve(turn, tape, copy, candidate);
    }
    if (!has_declaration) {
        reply.outcome = 2;
        return;
    }
    Key key = turn.key;
    State state = {key.completed, {key.recent[0], key.recent[1]}, ABSENT, ABSENT};
    uint32_t previous = ABSENT;
    uint32_t previous_token = ABSENT;
    reply.outcome = 3;
    for (uint32_t step_index = 0; step_index < cap; ++step_index) {
        const Step step = next_step(rows, row_count, turn, tape, state, key, index % 2,
                                    previous, previous_token);
        if (step.candidate.action.kind == 0) {
            reply.outcome = 2;
            return;
        }
        if (step.candidate.action.kind == ABSENT) {
            reply.outcome = 4;
            return;
        }
        reply.output[reply.steps++] = step;
        if (step.candidate.token == turn.eos) {
            reply.outcome = 1;
            return;
        }
    }
}

void checked(cudaError_t status, const char *operation) {
    if (status != cudaSuccess) {
        throw std::runtime_error(std::string(operation) + ": " + cudaGetErrorString(status));
    }
}

template<class Item> class DeviceArray {
public:
    explicit DeviceArray(size_t size) : size_(size) {
        checked(cudaMalloc(&data_, size_ * sizeof(Item)), "cudaMalloc");
    }
    ~DeviceArray() { cudaFree(data_); }
    DeviceArray(const DeviceArray &) = delete;
    DeviceArray &operator=(const DeviceArray &) = delete;
    Item *data() const { return data_; }
    void clear() const { checked(cudaMemset(data_, 0, size_ * sizeof(Item)), "cudaMemset"); }
    void upload(const std::vector<Item> &input) const {
        checked(cudaMemcpy(data_, input.data(), size_ * sizeof(Item), cudaMemcpyHostToDevice), "upload");
    }
    std::vector<Item> download() const {
        std::vector<Item> result(size_);
        checked(cudaMemcpy(result.data(), data_, size_ * sizeof(Item), cudaMemcpyDeviceToHost), "download");
        return result;
    }
private:
    size_t size_;
    Item *data_ = nullptr;
};

template<class Item> std::vector<Item> read(std::ifstream &input, size_t size) {
    std::vector<Item> result(size);
    if (!input.read(reinterpret_cast<char *>(result.data()), size * sizeof(Item))) {
        throw std::runtime_error("truncated request packet");
    }
    return result;
}

template<class Item> void write_new(const char *path, const std::vector<Item> &result) {
    const int fd = open(path, O_WRONLY | O_CREAT | O_EXCL, 0600);
    if (fd < 0) {
        throw std::runtime_error(std::string(path) + ": " + std::strerror(errno));
    }
    const char *data = reinterpret_cast<const char *>(result.data());
    size_t remaining = result.size() * sizeof(Item);
    while (remaining != 0) {
        const ssize_t written = write(fd, data, remaining);
        if (written < 0 && errno == EINTR) {
            continue;
        }
        if (written <= 0) {
            close(fd);
            throw std::runtime_error("device output write failed");
        }
        data += written;
        remaining -= written;
    }
    const int synced = fsync(fd);
    const int closed = close(fd);
    if (synced < 0 || closed < 0) {
        throw std::runtime_error("device output sync failed");
    }
}

bool valid_key(const Key &key) {
    for (int32_t coordinate : key.instruction) {
        if (coordinate < INT16_MIN || coordinate > INT16_MAX) {
            return false;
        }
    }
    return true;
}

int main(int argc, char **argv) {
    try {
        if (argc != 4) {
            throw std::runtime_error("usage: role-action-device REQUEST NEW_DEVICE_WORDS NEW_PROJECTED_WORDS");
        }
        const uint16_t endian = 1;
        if (*reinterpret_cast<const uint8_t *>(&endian) != 1) {
            throw std::runtime_error("device packet requires a little-endian host");
        }
        std::ifstream input(argv[1], std::ios::binary);
        const Header header = read<Header>(input, 1)[0];
        if (header.magic != MAGIC || (header.mode != FIT && header.mode != REPLAY) ||
            header.rows == 0 || header.rows > MAX_ROWS || header.cases == 0 ||
            header.cases > MAX_CASES || header.tape_ids == 0 || header.tape_ids > MAX_TAPE ||
            header.cap == 0 || header.cap > MAX_CAP || header.vocabulary < 2 ||
            header.vocabulary > 1024 * 1024 || header.signature_count == 0 ||
            header.signature_count > MAX_SIGNATURES) {
            throw std::runtime_error("invalid device packet header");
        }
        const auto rows = read<Row>(input, header.rows);
        const auto turns = read<TurnCase>(input, header.cases);
        const auto tape = read<uint32_t>(input, header.tape_ids);
        const auto packed_roots = read<uint32_t>(input, header.vocabulary);
        const auto signatures = read<uint32_t>(input, 2 * header.signature_count);
        const auto axes = read<uint32_t>(input, AXIS_WORDS);
        const auto roots = read<int32_t>(input, ROOT_WORDS);
        if (input.peek() != std::ifstream::traits_type::eof()) {
            throw std::runtime_error("trailing device packet words");
        }
        for (const Row &row : rows) {
            if (!valid_key(row.key) || row.action.kind < LITERAL || row.action.kind > STOP ||
                (row.action.kind == LITERAL && row.action.b != 0) ||
                (row.action.kind == STOP && (row.action.a != 0 || row.action.b != 0))) {
                throw std::runtime_error("invalid device table row");
            }
        }
        for (const TurnCase &turn : turns) {
            if (!valid_key(turn.key) || turn.offset > header.tape_ids ||
                turn.length > header.tape_ids - turn.offset || turn.start > turn.end ||
                turn.end > turn.length) {
                throw std::runtime_error("invalid device turn range");
            }
        }
        for (uint32_t id : tape) {
            if (id >= header.vocabulary) {
                throw std::runtime_error("device tape ID is outside the signed codebook");
            }
        }
        for (const uint32_t code : axes) {
            if (code >= 16) {
                throw std::runtime_error("invalid signed axis code");
            }
        }
        for (const int32_t coordinate : roots) {
            if (coordinate < -2 || coordinate > 2) {
                throw std::runtime_error("invalid coordinate in signed root table");
            }
        }
        const DeviceArray<Row> device_rows(rows.size());
        const DeviceArray<TurnCase> device_turns(turns.size());
        const DeviceArray<uint32_t> device_tape(tape.size());
        const DeviceArray<uint32_t> device_packed_roots(packed_roots.size());
        const DeviceArray<uint32_t> device_signatures(signatures.size());
        const DeviceArray<uint32_t> device_axes(axes.size());
        const DeviceArray<int32_t> device_roots(roots.size());
        const DeviceArray<Key> projected(turns.size());
        device_rows.upload(rows);
        device_turns.upload(turns);
        device_tape.upload(tape);
        device_packed_roots.upload(packed_roots);
        device_signatures.upload(signatures);
        device_axes.upload(axes);
        device_roots.upload(roots);
        constexpr uint32_t threads = 64;
        role_action_project<<<(header.cases + threads - 1) / threads, threads>>>(
            device_turns.data(), device_tape.data(), device_packed_roots.data(), device_signatures.data(),
            device_axes.data(), device_roots.data(), header.cases, header.signature_count, projected.data());
        checked(cudaGetLastError(), "launch role_action_project");
        const std::vector<Key> device_keys = projected.download();
        write_new(argv[3], device_keys);
        for (size_t i = 0; i < device_keys.size(); ++i) {
            if (std::memcmp(&device_keys[i], &turns[i].key, sizeof(Key)) != 0) {
                throw std::runtime_error("device instruction projection differs at case " + std::to_string(i));
            }
        }
        if (header.mode == FIT) {
            const DeviceArray<Credit> output(rows.size());
            role_action_fit<<<(header.rows + threads - 1) / threads, threads>>>(
                device_rows.data(), device_turns.data(), device_tape.data(), header.rows,
                header.cases, output.data());
            checked(cudaGetLastError(), "launch role_action_fit");
            write_new(argv[2], output.download());
        } else {
            const DeviceArray<Replay> output(2 * turns.size());
            output.clear();
            role_action_replay<<<(2 * header.cases + threads - 1) / threads, threads>>>(
                device_rows.data(), device_turns.data(), device_tape.data(), device_signatures.data(),
                header.signature_count, header.rows, header.cases, header.cap, output.data());
            checked(cudaGetLastError(), "launch role_action_replay");
            write_new(argv[2], output.download());
        }
        return EXIT_SUCCESS;
    } catch (const std::exception &error) {
        std::fprintf(stderr, "%s\n", error.what());
        return EXIT_FAILURE;
    }
}
