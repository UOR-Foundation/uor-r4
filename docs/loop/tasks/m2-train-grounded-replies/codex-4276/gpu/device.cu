// Fit and diagnose one ordered admission bank on matched four-prompt groups.
#define main frozen_joint_device_main
#include "../../codex-4272/joint/device.cu"
#undef main

#include <chrono>

namespace quartet {
constexpr uint32_t wrappers = 2, group_width = 4;
constexpr uint32_t prompts = 4096, group_count = prompts / group_width;
constexpr uint32_t shared = wrappers;

struct Group {
    uint32_t family, wrapper;
    uint32_t rows[group_width];
};
struct Query {
    uint32_t wrapper, weight, row[group_width];
};
struct Objective {
    Joint shared_score;
    Joint by_wrapper[wrappers];
};
struct Winner {
    uint32_t index;
    Joint score;
};
struct Metrics {
    uint32_t groups, quartet, before_pair, after_pair;
    uint32_t before_defer, before_take, after_defer, after_take, ties;
    int margin;
};
struct Pool {
    std::array<std::vector<Candidate>, 2> points;
    std::array<uint32_t, 2> family_unique;
};
struct Scope {
    std::vector<uint32_t> rows;
    std::vector<Query> queries;
    std::array<uint32_t, wrappers> groups{}, distinct{};
};
struct Pick {
    std::array<Candidate, 2> points;
    Winner winner;
};
using Clock = std::chrono::steady_clock;
using Prior = std::array<std::array<Candidate, 2>, families + 1>;
using Capped = std::array<std::array<std::vector<Origin>, 2>, families + 1>;

__device__ void add(Joint &score, int margin, uint32_t weight) {
    score.wins += uint32_t(margin > 0) * weight;
    score.margin += max(-clip, min(clip, margin)) * int(weight);
}

__device__ bool better(Winner a, Winner b) {
    if (a.index == absent || b.index == absent) return a.index != absent;
    if (a.score.wins != b.score.wins) return a.score.wins > b.score.wins;
    if (a.score.margin != b.score.margin) return a.score.margin > b.score.margin;
    return a.index < b.index;
}

__device__ void reduce(Winner best[wrappers + 1][threads], uint32_t choices) {
    const uint32_t t = threadIdx.x;
    __syncthreads();
    for (uint32_t step = threads / 2; step; step /= 2) {
        if (t < step) {
            for (uint32_t i = 0; i < choices; ++i) {
                if (better(best[i][t + step], best[i][t])) best[i][t] = best[i][t + step];
            }
        }
        __syncthreads();
    }
}

__global__ void matrix(const Row *rows, const uint32_t *representatives, const Candidate *candidates,
                       uint32_t count, uint16_t *output) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < count) {
        const Row &row = rows[representatives[blockIdx.y]];
        output[size_t{blockIdx.y} * count + i] = nearest(row, candidates[i].point, 0).distance;
    }
}

__global__ void search(const uint16_t *distance, uint32_t left_count, uint32_t right_count,
                       const Query *groups, uint32_t group_count, uint32_t choices, Winner *tiles) {
    const uint32_t left = blockIdx.y;
    const uint32_t right = blockIdx.x * threads + threadIdx.x;
    const uint32_t points = left_count + right_count;
    __shared__ Winner best[wrappers + 1][threads];
    Objective score{};
    if (right < right_count) {
        for (uint32_t i = 0; i < group_count; ++i) {
            const Query group = groups[i];
            int margin = INT32_MAX;
            #pragma unroll
            for (uint32_t j = 0; j < group_width; ++j) {
                const uint16_t *row = distance + size_t{group.row[j]} * points;
                const int delta = int(row[left_count + right]) - int(row[left]);
                margin = min(margin, j & 1 ? -delta : delta);
            }
            add(score.by_wrapper[group.wrapper], margin, group.weight);
        }
        for (const Joint &s : score.by_wrapper) {
            score.shared_score.wins += s.wins;
            score.shared_score.margin += s.margin;
        }
    }
    const uint32_t index = right < right_count ? left * right_count + right : absent;
    best[0][threadIdx.x] = {index, score.shared_score};
    for (uint32_t i = 1; i < choices; ++i) {
        best[i][threadIdx.x] = {index, score.by_wrapper[i - 1]};
    }
    reduce(best, choices);
    if (!threadIdx.x) {
        const uint32_t tile = blockIdx.y * gridDim.x + blockIdx.x;
        for (uint32_t i = 0; i < choices; ++i) tiles[tile * choices + i] = best[i][0];
    }
}

__global__ void select_tiles(const Winner *tiles, uint32_t count, uint32_t choices, Winner *picks) {
    __shared__ Winner best[wrappers + 1][threads];
    const uint32_t t = threadIdx.x;
    Winner winner{absent, {}};
    for (uint32_t j = t; j < count; j += threads) {
        const Winner candidate = tiles[j * choices + blockIdx.x];
        if (better(candidate, winner)) winner = candidate;
    }
    best[0][t] = winner;
    reduce(best, 1);
    if (!t) picks[blockIdx.x] = best[0][0];
}

__global__ void read_bank(const Row *rows, uint32_t count, const uint32_t *fold, const Pair *banks,
                          Rank *scores) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= count) return;
    const Pair *points = banks + 2 * (fold ? fold[i] : 0);
    Rank rank{{nearest(rows[i], points[0], 0), nearest(rows[i], points[1], 0)}, absent};
    if (rank.hit[0].distance != rank.hit[1].distance) {
        rank.target = uint32_t(rank.hit[1].distance < rank.hit[0].distance);
    }
    scores[i] = rank;
}

__device__ int signed_margin(const Rank &rank, uint32_t expected) {
    const uint32_t correct = rank.hit[expected].distance, incorrect = rank.hit[expected ^ 1].distance;
    if (correct == absent || incorrect == absent) return 0;
    return int(incorrect) - int(correct);
}

__global__ void summarize(const Rank *scores, const Group *groups, uint32_t count, Metrics *output) {
    __shared__ Metrics subtotal[threads];
    Metrics score{};
    for (uint32_t i = threadIdx.x; i < count; i += threads) {
        const Group group = groups[i];
        if (group.wrapper != blockIdx.x) continue;
        const int before_defer = signed_margin(scores[group.rows[0]], 0);
        const int before_take = signed_margin(scores[group.rows[1]], 1);
        const int after_defer = signed_margin(scores[group.rows[2]], 0);
        const int after_take = signed_margin(scores[group.rows[3]], 1);
        const int before = min(before_defer, before_take), after = min(after_defer, after_take);
        ++score.groups;
        score.quartet += before > 0 && after > 0;
        score.before_pair += before > 0;
        score.after_pair += after > 0;
        score.before_defer += before_defer > 0;
        score.before_take += before_take > 0;
        score.after_defer += after_defer > 0;
        score.after_take += after_take > 0;
        score.ties += (before_defer == 0) + (before_take == 0) + (after_defer == 0) + (after_take == 0);
        score.margin += max(-clip, min(clip, min(before, after)));
    }
    const uint32_t t = threadIdx.x;
    subtotal[t] = score;
    __syncthreads();
    for (uint32_t step = threads / 2; step; step /= 2) {
        if (t < step) {
            Metrics &a = subtotal[t];
            const Metrics b = subtotal[t + step];
            a.groups += b.groups;
            a.quartet += b.quartet;
            a.before_pair += b.before_pair;
            a.after_pair += b.after_pair;
            a.before_defer += b.before_defer;
            a.before_take += b.before_take;
            a.after_defer += b.after_defer;
            a.after_take += b.after_take;
            a.ties += b.ties;
            a.margin += b.margin;
        }
        __syncthreads();
    }
    if (!t) output[blockIdx.x] = subtotal[0];
}

std::vector<Group> load_groups(const char *path, const std::vector<Row> &rows,
                               const std::vector<Contrast> &pairs) {
    std::ifstream file(path);
    std::vector<Group> groups;
    std::set<std::pair<uint32_t, uint32_t>> physical;
    for (const Contrast p : pairs) physical.emplace(p.first, p.second);
    std::set<uint32_t> seen;
    std::array<std::array<uint32_t, wrappers>, families> counts{};
    Group g;
    while (file >> g.family) {
        if (!(file >> g.wrapper >> g.rows[0] >> g.rows[1] >> g.rows[2] >> g.rows[3]) ||
            g.family >= families || g.wrapper >= wrappers) throw std::runtime_error("invalid quartet header");
        for (uint32_t i = 0; i < group_width; ++i) {
            const uint32_t r = g.rows[i];
            if (r >= prompts || r >= rows.size() || !seen.insert(r).second ||
                rows[r].family != g.family || rows[r].admission != (i & 1) || !usable(rows[r], 0)) {
                throw std::runtime_error("quartet contains a wrong-family, wrong-label, duplicate or unsupported row");
            }
        }
        if (physical.erase({g.rows[0], g.rows[1]}) != 1 ||
            physical.erase({g.rows[2], g.rows[3]}) != 1) {
            throw std::runtime_error("quartet physical pair disagrees with frozen pairs");
        }
        groups.push_back(g);
        ++counts[g.family][g.wrapper];
    }
    if (!file.eof() || !physical.empty() || groups.size() != group_count) {
        throw std::runtime_error("quartet census disagrees with predecessor");
    }
    for (const auto &family : counts) {
        for (const uint32_t count : family) {
            if (count != 64) throw std::runtime_error("missing family/wrapper quartets");
        }
    }
    return groups;
}

Capped load_capped(const std::string &path) {
    Capped capped;
    std::ifstream file(path);
    uint32_t fold, head, side, index;
    Origin origin{};
    while (file >> fold) {
        if (!(file >> head >> side >> index >> origin.row >> origin.offset) ||
            fold > families || head >= heads || side > 1) throw std::runtime_error("invalid prior pool");
        if (head != 0) continue;
        auto &origins = capped[fold][side];
        if (origins.size() != index) throw std::runtime_error("prior admission pool out of order");
        origins.push_back(origin);
    }
    if (!file.eof()) throw std::runtime_error("malformed prior pool");
    return capped;
}

Prior load_prior(const std::string &path, const std::vector<Row> &rows, const Capped &capped) {
    Prior prior{};
    std::ifstream file(path);
    uint32_t fold, head, side;
    Origin p{};
    std::set<std::pair<uint32_t, uint32_t>> seen;
    while (file >> fold) {
        if (!(file >> head >> side >> p.row >> p.offset) || fold > families || head >= heads ||
            side > 1 || p.row >= rows.size()) throw std::runtime_error("invalid prior origin");
        if (head != 0) continue;
        if (!seen.emplace(fold, side).second || rows[p.row].family == fold ||
            rows[p.row].admission != side ||
            std::none_of(capped[fold][side].begin(), capped[fold][side].end(), [p](Origin origin) {
                return origin.row == p.row && origin.offset == p.offset;
            })) throw std::runtime_error("prior joint origin is outside the frozen capped pool");
        const Row &row = rows[p.row];
        if (p.offset + window_pair::GAP >= row.first_count) throw std::runtime_error("invalid prior slot");
        prior[fold][side] = {Pair{row.first[p.offset], row.first[p.offset + window_pair::GAP]}, p};
    }
    if (!file.eof() || seen.size() != (families + 1) * 2) throw std::runtime_error("missing prior origin");
    return prior;
}

std::vector<Candidate> distinct(const std::vector<Candidate> &family_points) {
    std::vector<Candidate> points;
    std::set<Coords> seen;
    for (const Candidate &point : family_points) {
        if (seen.insert(key(point.point)).second) points.push_back(point);
    }
    return points;
}

std::array<Pool, 2> pools(const std::vector<Row> &rows, const std::vector<Contrast> &pairs,
                         uint32_t fold, const std::array<std::vector<Origin>, 2> &capped) {
    std::vector<Contrast> eligible;
    for (const Contrast p : pairs) {
        if (rows[p.first].family != fold && usable(rows[p.first], 0) && usable(rows[p.second], 0)) {
            eligible.push_back(p);
        }
    }
    const auto left = collect(rows, eligible, 0, 0);
    const auto right = collect(rows, eligible, 1, 0);
    const std::array<uint32_t, 2> support{uint32_t(left.size()), uint32_t(right.size())};
    std::array<Pool, 2> result{
        Pool{{balance(rows, left, right), balance(rows, right, left)}, support},
        Pool{{distinct(left), distinct(right)}, support}
    };
    for (const Pool &pool : result) {
        for (uint32_t side = 0; side < 2; ++side) {
            const auto &points = pool.points[side];
            if (points.empty() || !std::is_sorted(points.begin(), points.end(), origin_order)) {
                throw std::runtime_error("unsorted or empty candidate pool");
            }
            for (const Candidate &point : points) {
                const Row &row = rows[point.origin.row];
                if (row.family == fold || row.admission != side) {
                    throw std::runtime_error("candidate pool leaked excluded rows or labels");
                }
            }
        }
    }
    for (uint32_t side = 0; side < 2; ++side) {
        const auto &points = result[0].points[side];
        if (points.size() != capped[side].size()) throw std::runtime_error("prior capped size mismatch");
        for (uint32_t i = 0; i < points.size(); ++i) {
            if (points[i].origin.row != capped[side][i].row || points[i].origin.offset != capped[side][i].offset) {
                throw std::runtime_error("prior capped point order mismatch");
            }
        }
    }
    return result;
}

std::vector<Coords> query_key(const Row &row) {
    std::vector<Coords> coords;
    for (uint32_t j = 0; j < window_pair::candidate_count(row.first_count); ++j) {
        const uint32_t slot = window_pair::candidate_slot(row.first_count, j);
        coords.push_back(key(Pair{row.first[slot], row.first[slot + window_pair::GAP]}));
    }
    std::sort(coords.begin(), coords.end());
    coords.erase(std::unique(coords.begin(), coords.end()), coords.end());
    return coords;
}

Scope compress(const std::vector<Row> &rows, const std::vector<Group> &groups) {
    Scope scope;
    std::map<std::vector<Coords>, uint32_t> row_set;
    std::map<std::array<uint32_t, group_width + 1>, uint32_t> group_set;
    for (const Group &group : groups) {
        std::array<uint32_t, group_width + 1> key{group.wrapper};
        for (uint32_t i = 0; i < group_width; ++i) {
            const uint32_t r = group.rows[i];
            auto [entry, fresh] = row_set.try_emplace(query_key(rows[r]), scope.rows.size());
            if (fresh) scope.rows.push_back(r);
            key[i + 1] = entry->second;
        }
        ++group_set[key];
        ++scope.groups[group.wrapper];
    }
    for (const auto &[key, weight] : group_set) {
        scope.queries.push_back({key[0], weight, {key[1], key[2], key[3], key[4]}});
        ++scope.distinct[key[0]];
    }
    return scope;
}

std::vector<Group> slice(const std::vector<Group> &groups, uint32_t fold, bool held) {
    std::vector<Group> scope;
    for (const Group &group : groups) {
        if ((group.family == fold) == held) scope.push_back(group);
    }
    return scope;
}

void verify_held_relabel(const std::vector<Row> &rows, const std::vector<Group> &groups,
                         const std::vector<Contrast> &pairs, uint32_t fold,
                         const Scope &original, const std::array<Pool, 2> &points,
                         const std::array<std::vector<Origin>, 2> &capped) {
    auto relabeled_rows = rows;
    auto relabeled_groups = groups;
    auto relabeled_pairs = pairs;
    for (Group &g : relabeled_groups) {
        if (g.family != fold) continue;
        for (uint32_t row : g.rows) relabeled_rows[row].admission ^= 1;
        std::swap(g.rows[0], g.rows[1]);
        std::swap(g.rows[2], g.rows[3]);
        g.wrapper ^= 1;
    }
    for (Contrast &p : relabeled_pairs) {
        if (rows[p.first].family == fold) std::swap(p.first, p.second);
    }
    const auto inputs = compress(relabeled_rows, slice(relabeled_groups, fold, false));
    const auto candidates = pools(relabeled_rows, relabeled_pairs, fold, capped);
    if (inputs.rows != original.rows || inputs.groups != original.groups ||
        inputs.distinct != original.distinct || inputs.queries.size() != original.queries.size()) {
        throw std::runtime_error("held relabel changed training query census");
    }
    for (uint32_t i = 0; i < inputs.queries.size(); ++i) {
        const Query a = inputs.queries[i], b = original.queries[i];
        if (a.wrapper != b.wrapper || a.weight != b.weight || !std::equal(a.row, a.row + group_width, b.row)) {
            throw std::runtime_error("held relabel changed a training query");
        }
    }
    for (uint32_t row : inputs.rows) {
        if (relabeled_rows[row].family == fold || query_key(relabeled_rows[row]) != query_key(rows[row])) {
            throw std::runtime_error("held relabel changed training coordinates");
        }
    }
    for (uint32_t arm = 0; arm < 2; ++arm) {
        for (uint32_t side = 0; side < 2; ++side) {
            const auto &a = candidates[arm].points[side], &b = points[arm].points[side];
            if (a.size() != b.size()) throw std::runtime_error("held relabel changed pool size");
            for (uint32_t i = 0; i < a.size(); ++i) {
                if (a[i].origin.row != b[i].origin.row || a[i].origin.offset != b[i].origin.offset ||
                    key(a[i].point) != key(b[i].point)) throw std::runtime_error("held relabel changed candidate");
            }
        }
    }
}

std::vector<Winner> run_search(Device<uint16_t> &distance, uint32_t left, uint32_t right,
                               Device<Query> &query, uint32_t count, uint32_t choices) {
    const uint32_t width = (right + threads - 1) / threads;
    const uint32_t blocks = left * width;
    Device<Winner> tiles(size_t{choices} * blocks), picked(choices);
    search<<<dim3(width, left), threads>>>(distance.get(), left, right, query.get(), count, choices, tiles.get());
    checked(cudaGetLastError());
    select_tiles<<<choices, threads>>>(tiles.get(), blocks, choices, picked.get());
    checked(cudaGetLastError());
    std::vector<Winner> result(choices);
    picked.download(result);
    return result;
}

std::vector<Pick> optimize(Device<Row> &rows, const Scope &scope, const Pool &pool, uint32_t choices) {
    const uint32_t left = pool.points[0].size(), right = pool.points[1].size(), count = left + right;
    if (uint64_t{left} * right >= absent) throw std::runtime_error("candidate grid exceeds selection index");
    std::vector<Candidate> points = pool.points[0];
    points.insert(points.end(), pool.points[1].begin(), pool.points[1].end());
    Device<Candidate> device_points(count);
    Device<uint32_t> device_rows(scope.rows.size());
    Device<Query> device_query(scope.queries.size());
    Device<uint16_t> distance(size_t{count} * scope.rows.size());
    device_points.upload(points);
    device_rows.upload(scope.rows);
    device_query.upload(scope.queries);
    matrix<<<dim3((count + threads - 1) / threads, scope.rows.size()), threads>>>(
        rows.get(), device_rows.get(), device_points.get(), count, distance.get());
    checked(cudaGetLastError());
    std::vector<Pick> picked;
    for (const Winner winner : run_search(distance, left, right, device_query, scope.queries.size(), choices)) {
        if (winner.index >= left * right) throw std::runtime_error("invalid selected index");
        picked.push_back({{pool.points[0][winner.index / right], pool.points[1][winner.index % right]}, winner});
    }
    return picked;
}

void emit_metrics(std::ostream &out, uint32_t fold, const char *arm, const char *scope,
                  const char *decision, const std::vector<Metrics> &metrics) {
    for (uint32_t w = 0; w < wrappers; ++w) {
        const Metrics m = metrics[w];
        out << fold << '\t' << arm << '\t' << scope << '\t' << decision << '\t' << w << '\t'
            << m.groups << '\t' << m.quartet << '\t' << m.before_pair << '\t' << m.after_pair << '\t'
            << m.before_defer << '\t' << m.before_take << '\t' << m.after_defer << '\t' << m.after_take
            << '\t' << m.ties << '\t' << m.margin << '\n';
    }
}

std::vector<Metrics> evaluate(Device<Row> &rows, uint32_t count, const std::vector<Group> &groups,
                              const std::array<Candidate, 2> &bank) {
    Device<Group> query(groups.size());
    Device<Pair> points(2);
    Device<Rank> scores(count);
    Device<Metrics> metrics(wrappers);
    query.upload(groups);
    points.upload({bank[0].point, bank[1].point});
    read_bank<<<(count + threads - 1) / threads, threads>>>(rows.get(), count, nullptr, points.get(), scores.get());
    checked(cudaGetLastError());
    summarize<<<wrappers, threads>>>(scores.get(), query.get(), groups.size(), metrics.get());
    checked(cudaGetLastError());
    std::vector<Metrics> result(wrappers);
    metrics.download(result);
    return result;
}

void compare_objective(const Pick &pick, const std::vector<Metrics> &metrics, uint32_t objective) {
    Joint result{};
    for (uint32_t w = 0; w < wrappers; ++w) {
        if (objective == shared || objective == w) {
            result.wins += metrics[w].quartet;
            result.margin += metrics[w].margin;
        }
    }
    if (result.wins != pick.winner.score.wins || result.margin != pick.winner.score.margin) {
        throw std::runtime_error("exhaustive search disagrees with physical row re-read");
    }
}

void emit_pool(std::ostream &out, uint32_t fold, const char *arm, const Pool &pool,
               const std::vector<Row> &rows) {
    for (uint32_t side = 0; side < 2; ++side) {
        const auto &points = pool.points[side];
        for (uint32_t index = 0; index < points.size(); ++index) {
            const Origin origin = points[index].origin;
            out << fold << '\t' << arm << '\t' << side << '\t' << index << '\t' << rows[origin.row].family
                << '\t' << origin.row << '\t' << origin.offset << '\n';
        }
    }
}

void emit_objective(std::ostream &out, uint32_t fold, const char *arm, const char *scope_name,
                    const char *decision, const Scope &scope, const Pool &pool, const Pick &pick,
                    uint64_t milliseconds) {
    const uint32_t left = pool.points[0].size(), right = pool.points[1].size();
    out << fold << '\t' << arm << '\t' << scope_name << '\t' << decision << '\t'
        << scope.groups[0] << '\t' << scope.groups[1] << '\t'
        << scope.distinct[0] << '\t' << scope.distinct[1] << '\t' << scope.rows.size() << '\t'
        << pool.family_unique[0] << '\t' << pool.family_unique[1] << '\t'
        << left << '\t' << right << '\t' << uint64_t{left} * right << '\t'
        << pick.winner.index / right << '\t' << pick.winner.index % right << '\t'
        << pick.points[0].origin.row << '\t' << pick.points[0].origin.offset << '\t'
        << pick.points[1].origin.row << '\t' << pick.points[1].origin.offset << '\t'
        << pick.winner.score.wins << '\t' << pick.winner.score.margin << '\t' << milliseconds << '\n';
}

using ArmFits = std::array<std::array<Fit, families + 1>, 2>;
constexpr const char *arms[] = {"capped", "uncapped"};
constexpr const char *held_decisions[] = {"oracle-shared", "oracle-quoted", "oracle-negated"};

void write_fit(const std::string &output, const std::array<Fit, families + 1> &bank) {
    auto origins = create(output + "/origins.tsv");
    for (uint32_t fold = 0; fold <= families; ++fold) {
        const auto path = fold == families ? "/admission.json" : "/fold-" + std::to_string(fold) + "-admission.json";
        auto out = create(output + path);
        entry(out, bank[fold], 0);
        out << '\n';
        for (uint32_t side = 0; side < 2; ++side) {
            const Origin origin = bank[fold].chosen[side].origin;
            origins << fold << "\t0\t" << side << '\t' << origin.row << '\t' << origin.offset << '\n';
        }
    }
}

void write_ranks(const std::string &output, Device<Row> &rows, const std::vector<Row> &host_rows,
                 const std::array<Fit, families + 1> &bank, bool full) {
    std::vector<Pair> points;
    for (const Fit &fit : bank) {
        points.push_back(fit.chosen[0].point);
        points.push_back(fit.chosen[1].point);
    }
    std::vector<uint32_t> folds;
    for (const Row &row : host_rows) folds.push_back(full ? families : row.family);
    const uint32_t count = host_rows.size();
    Device<Pair> db(points.size());
    Device<uint32_t> df(count);
    Device<Rank> result(count);
    db.upload(points);
    df.upload(folds);
    read_bank<<<(count + threads - 1) / threads, threads>>>(rows.get(), count, df.get(), db.get(), result.get());
    checked(cudaGetLastError());
    std::vector<Rank> scores(count);
    result.download(scores);
    auto out = create(output);
    for (uint32_t i = 0; i < count; ++i) {
        const Rank s = scores[i];
        out << i << '\t' << folds[i] << "\t0\t" << s.target;
        for (const Hit h : s.hit) out << '\t' << h.distance << '\t' << h.slot;
        out << '\n';
    }
}

void finite_search() {
    // All rows use distance 64 to the single defer point. Supply physical,
    // class-signed margins for the take points, including swapped classes.
    constexpr uint32_t left = 1, right = 5, rows = 16, count = left + right;
    const int fixture[right][rows] = {
        { 4, 4, -4, 4, -4, 4, 4, 4, 0, 4, 4, 4, -4, 4, 4, 4 },
        { 5, 5, 5, 5, 0, 5, 0, 5, -9, 9, -9, 9, -9, 9, -9, 9 },
        { 5, 5, 5, 5, 0, 5, 0, 5, -9, 9, -9, 9, -9, 9, -9, 9 },
        { -5, -5, -5, -5, 0, -5, 0, -5, 9, -9, 9, -9, 9, -9, 9, -9 },
        { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 32, 32, 0, 0, 32, 32 },
    };
    std::vector<uint16_t> values(rows * count, 64);
    for (uint32_t i = 0; i < rows; ++i) {
        for (uint32_t j = 0; j < right; ++j) {
            values[i * count + j + left] = 64 + (i & 1 ? -fixture[j][i] : fixture[j][i]);
        }
    }
    const std::vector<Query> groups{{0, 1, {0, 1, 2, 3}}, {0, 1, {4, 5, 6, 7}},
                                    {1, 1, {8, 9, 10, 11}}, {1, 1, {12, 13, 14, 15}}};
    Device<uint16_t> distances(values.size());
    Device<Query> queries(groups.size());
    distances.upload(values);
    queries.upload(groups);
    const auto winner = run_search(distances, left, right, queries, groups.size(), 3);
    if (winner[0].index != 1 || winner[0].score.wins != 1 || winner[0].score.margin != -13 ||
        winner[1].index != 1 || winner[1].score.wins != 1 || winner[1].score.margin != 5 ||
        winner[2].index != 4 || winner[2].score.wins || winner[2].score.margin) {
        for (const Winner w : winner) std::cerr << w.index << ',' << w.score.wins << ',' << w.score.margin << '\n';
        throw std::runtime_error("finite strict quartet, disjoint placements, wrapper control or origin tie failed");
    }
    const std::vector<Group> physical{{0, 0, {0, 1, 2, 3}}, {0, 0, {4, 5, 6, 7}},
                                     {0, 1, {8, 9, 10, 11}}, {0, 1, {12, 13, 14, 15}}};
    std::vector<Rank> ranks;
    for (uint32_t i = 0; i < rows; ++i) {
        ranks.push_back({{{64, 0}, {values[i * count + left], 0}}, absent});
    }
    Device<Rank> device_ranks(rows);
    Device<Group> device_groups(groups.size());
    Device<Metrics> device_metrics(wrappers);
    device_ranks.upload(ranks);
    device_groups.upload(physical);
    summarize<<<wrappers, threads>>>(device_ranks.get(), device_groups.get(), groups.size(), device_metrics.get());
    checked(cudaGetLastError());
    std::vector<Metrics> metrics(wrappers);
    device_metrics.download(metrics);
    if (metrics[0].quartet || metrics[0].before_pair != 1 || metrics[0].after_pair != 1 ||
        metrics[1].quartet || metrics[1].before_pair || metrics[1].after_pair != 2 || metrics[1].ties != 1) {
        throw std::runtime_error("finite disjoint placements or physical tie failed");
    }

    // A train-only quartets test with duplicated group weight and clipping.
    distances.upload({
        64, 240, 65, 65, 64, 64,
        240, 64, 239, 239, 240, 240,
        64, 240, 65, 65, 64, 64,
        240, 64, 239, 239, 240, 240,
    });
    queries.upload({{1, 2, {0, 1, 2, 3}}});
    const auto clipped = run_search(distances, left, right, queries, 1, 1);
    if (clipped[0].index != 0 || clipped[0].score.wins != 2 || clipped[0].score.margin != 128) {
        throw std::runtime_error("finite weighted clipping failed");
    }
}

__global__ void swap_check(uint32_t *passed) {
    Feature windows[5]{};
    windows[0].words[0] = 2;
    windows[4].words[0] = -2;
    const Pair correct{windows[0], windows[4]}, swapped{windows[4], windows[0]};
    const window_pair::Bank a{{{correct, 0, 1}, {swapped, 1, 1}}};
    const auto normal = window_pair::score(a, windows, 5, window_pair::ORDERED);
    const auto wrong = window_pair::score(a, windows, 5, window_pair::SWAPPED);
    const auto tie = window_pair::score(a, windows, 5, window_pair::PERMUTED);
    *passed = normal.target == 0 && wrong.target == 1 && tie.target == absent &&
        normal.distance == 0 && wrong.distance == 0 && normal.slot == 0 && wrong.slot == 0;
}

void finite() {
    finite_search();
    Device<uint32_t> actual(1);
    swap_check<<<1, 1>>>(actual.get());
    checked(cudaGetLastError());
    std::vector<uint32_t> readback(1);
    actual.download(readback);
    if (readback[0] != 1) throw std::runtime_error("finite swapped ordered-reader check failed");
    std::cout << "finite checks passed: four-way objective, disjoint placement wins, signed clipping, "
                 "duplicate weight, strict distance ties, origin ties and negative swapped reader\n";
}

void run(const char *first, const char *ending, const char *pairs_file, const char *groups_file,
         const std::string &prior_dir, const std::string &out, bool layout) {
    const auto rows = load_rows(first, ending, true);
    const auto pairs = load_pairs(pairs_file, rows);
    const auto groups = load_groups(groups_file, rows, pairs[0]);
    const auto capped = load_capped(prior_dir + "/candidate-pools.tsv");
    const auto prior = load_prior(prior_dir + "/joint/origins.tsv", rows, capped);
    if (layout) {
        for (uint32_t fold = 0; fold <= families; ++fold) {
            const auto points = pools(rows, pairs[0], fold, capped[fold]);
            const auto training = compress(rows, slice(groups, fold, false));
            const auto held = compress(rows, slice(groups, fold, true));
            if (fold < families) verify_held_relabel(rows, groups, pairs[0], fold, training, points, capped[fold]);
            std::cout << fold << "\tcapped\t" << points[0].points[0].size() << '\t' << points[0].points[1].size()
                      << "\tuncapped\t" << points[1].points[0].size() << '\t' << points[1].points[1].size()
                      << "\ttrain groups/rows\t" << training.queries.size() << '\t' << training.rows.size()
                      << "\theld groups/rows\t" << held.queries.size() << '\t' << held.rows.size()
                      << (fold < families ? "\theld relabel kept training inputs identical" : "") << '\n';
        }
        return;
    }

    finite();
    Device<Row> device_rows(rows.size());
    device_rows.upload(rows);
    auto metrics = create(out + "/metrics.tsv");
    auto fitted_objective = create(out + "/fit-objectives.tsv");
    auto oracle_objective = create(out + "/oracle-objectives.tsv");
    auto origins = create(out + "/pools.tsv");
    metrics << "fold\tarm\tscope\tdecision\twrapper\tgroups\tquartets\tbefore_pairs\tafter_pairs\t"
               "before_defer\tbefore_take\tafter_defer\tafter_take\tties\tclipped_margin\n";
    const char *header = "fold\tarm\tscope\tdecision\tquote_groups\tnegated_groups\tquote_unique_groups\t"
                         "negated_unique_groups\tunique_query_sets\tdefer_per_family_unique\ttake_per_family_unique\t"
                         "defer_candidates\ttake_candidates\texhausted_pairs\tdefer_index\ttake_index\t"
                         "defer_row\tdefer_start\ttake_row\ttake_start\twins\tclipped_margin\tmilliseconds\n";
    fitted_objective << header;
    oracle_objective << header;
    origins << "fold\tarm\tside\tindex\torigin_family\torigin_row\torigin_start\n";
    ArmFits fits{};
    std::array<Fit, families + 1> prior_fits{};
    for (uint32_t f = 0; f <= families; ++f) prior_fits[f].chosen = prior[f];
    write_ranks(out + "/prior-scores.tsv", device_rows, rows, prior_fits, false);
    write_ranks(out + "/prior-train-full-scores.tsv", device_rows, rows, prior_fits, true);
    for (uint32_t fold = 0; fold <= families; ++fold) {
        const auto candidates = pools(rows, pairs[0], fold, capped[fold]);
        const auto train_groups = slice(groups, fold, false);
        const auto held_groups = slice(groups, fold, true);
        const auto train = compress(rows, train_groups);
        const auto held = compress(rows, held_groups);
        const uint32_t count = rows.size();
        const auto &prior_scope = fold == families ? train_groups : held_groups;
        emit_metrics(metrics, fold, "prior-joint", fold == families ? "train" : "held", "selected",
                     evaluate(device_rows, count, prior_scope, prior[fold]));

        for (uint32_t arm = 0; arm < 2; ++arm) {
            const char *name = arms[arm];
            const Pool &pool = candidates[arm];
            emit_pool(origins, fold, name, pool, rows);
            // Use only training query sets and in-fold candidates to fit;
            // neither held labels nor held distance caches enter this search.
            auto start = Clock::now();
            const Pick trained = optimize(device_rows, train, pool, 1)[0];
            auto duration = std::chrono::duration_cast<std::chrono::milliseconds>(Clock::now() - start).count();
            const auto train_metrics = evaluate(device_rows, count, train_groups, trained.points);
            compare_objective(trained, train_metrics, shared);
            emit_metrics(metrics, fold, name, "train", "fit", train_metrics);
            emit_objective(fitted_objective, fold, name, "train", "fit", train, pool, trained, duration);
            fits[arm][fold] = {trained.points,
                              {trained.winner.index / uint32_t(pool.points[1].size()),
                               trained.winner.index % uint32_t(pool.points[1].size())},
                              uint32_t(2 * train_groups.size()), trained.winner.score};
            if (fold != families) {
                emit_metrics(metrics, fold, name, "held", "fit",
                             evaluate(device_rows, count, held_groups, trained.points));
                start = Clock::now();
                const auto oracles = optimize(device_rows, held, pool, wrappers + 1);
                duration = std::chrono::duration_cast<std::chrono::milliseconds>(Clock::now() - start).count();
                for (uint32_t i = 0; i < oracles.size(); ++i) {
                    const auto result = evaluate(device_rows, count, held_groups, oracles[i].points);
                    compare_objective(oracles[i], result, i == 0 ? shared : i - 1);
                    emit_metrics(metrics, fold, name, "held", held_decisions[i], result);
                    emit_objective(oracle_objective, fold, name, "held", held_decisions[i], held, pool, oracles[i], duration);
                }
            }
            metrics.flush();
            fitted_objective.flush();
            oracle_objective.flush();
            origins.flush();
            std::cout << "completed fold " << fold << " arm " << name << std::endl;
        }
    }
    for (uint32_t arm = 0; arm < 2; ++arm) {
        const std::string output = out + '/' + arms[arm];
        write_fit(output, fits[arm]);
        write_ranks(output + "/scores.tsv", device_rows, rows, fits[arm], false);
        write_ranks(output + "/train-full-scores.tsv", device_rows, rows, fits[arm], true);
    }
}
} // namespace quartet

int main(int argc, char **argv) {
    try {
        const std::string mode = argc > 1 ? argv[1] : "";
        if (argc == 2 && mode == "finite") {
            quartet::finite();
        } else if (argc == 7 && mode == "layout") {
            quartet::run(argv[2], argv[3], argv[4], argv[5], argv[6], "", true);
        } else if (argc == 8 && mode == "run") {
            quartet::run(argv[2], argv[3], argv[4], argv[5], argv[6], argv[7], false);
        } else {
            throw std::runtime_error("usage: quartet-device finite | layout PAIR.bin ENDING.bin PAIRS.tsv GROUPS.tsv PRIOR_FIT | run PAIR.bin ENDING.bin PAIRS.tsv GROUPS.tsv PRIOR_FIT OUT");
        }
    } catch (const std::exception &e) {
        std::cerr << e.what() << '\n';
        return 1;
    }
}
