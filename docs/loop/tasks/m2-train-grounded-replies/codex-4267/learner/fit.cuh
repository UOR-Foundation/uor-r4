// Included within instruction:: after the typed projection and L1 operators.
// Only the in-fold examples contribute medoid scores, fit support or width rank.
struct FitTask { uint32_t fold, bank; };
struct CandidateLoss {
    int64_t balance;
    uint32_t own_sum, candidate, support;
};

__host__ __device__ uint32_t labels_for(uint32_t bank) {
    return bank == 1 || bank == 2 ? 4 : 2;
}
__device__ uint32_t medoid_label(uint32_t bank, const Example &row) {
    if (bank == 0) return row.take;
    if (row.take == 0 || !row.witnessed) return ABSENT;
    if (bank <= 2) return row.category;
    return row.category / 2 == bank - 3 ? row.category % 2 : ABSENT;
}
__device__ uint32_t comparison_label(uint32_t bank, uint32_t label) {
    if (label == ABSENT) return ABSENT;
    return bank == 2 ? label / 2 : label;
}
__device__ uint32_t deployed_label(uint32_t bank, uint32_t label) {
    if (label == ABSENT) return ABSENT;
    switch (bank) {
        case 2: return label & ~1u;
        case 4: return label + 2;
        default: return label;
    }
}

__global__ void distance_table(const Slot *slots, uint32_t slot_count, const uint32_t *active,
                               uint32_t active_count, const Projections *projected, uint32_t width,
                               uint16_t *distances) {
    const uint32_t candidate = blockIdx.x * blockDim.x + threadIdx.x;
    const uint32_t query = blockIdx.y;
    if (candidate >= slot_count) return;
    const Slot slot = slots[candidate];
    const auto point = projected[slot.index].slots[slot_base(width) + slot.relative];
    const uint32_t d = nearest(point, projected[active[query]], width);
    distances[static_cast<size_t>(query) * slot_count + candidate] =
        d == ABSENT ? UINT16_MAX : static_cast<uint16_t>(d);
}

__device__ bool better(CandidateLoss left, CandidateLoss right, const Slot *slots,
                       const Projections *projection, uint32_t width) {
    if (left.candidate == ABSENT) return false;
    if (right.candidate == ABSENT) return true;
    if (left.balance != right.balance) return left.balance < right.balance;
    if (left.own_sum != right.own_sum) return left.own_sum < right.own_sum;
    const Slot a = slots[left.candidate], b = slots[right.candidate];
    const Feature &fa = projection[a.index].slots[slot_base(width) + a.relative];
    const Feature &fb = projection[b.index].slots[slot_base(width) + b.relative];
    for (uint32_t i = 0; i < 32; ++i) {
        if (fa.coords[i] != fb.coords[i]) return fa.coords[i] < fb.coords[i];
    }
    return left.candidate < right.candidate;
}

__global__ void choose_prototype(const FitTask *tasks, const Slot *slots, uint32_t slot_count,
                                 const uint32_t *active, uint32_t active_count,
                                 const Example *examples, const Projections *projection,
                                 const uint16_t *distances, uint32_t width, Bank *fitted) {
    const FitTask task = tasks[blockIdx.x];
    const uint32_t label = blockIdx.y;
    if (label >= labels_for(task.bank)) return;
    __shared__ CandidateLoss bests[THREADS];
    CandidateLoss best{INT64_MAX, ABSENT, ABSENT, 0};
    for (uint32_t c = threadIdx.x; c < slot_count; c += blockDim.x) {
        const Example source = examples[slots[c].index];
        if (source.family == task.fold || medoid_label(task.bank, source) != label) continue;
        uint32_t same = 0, opposite = 0, same_count = 0, opposite_count = 0, support = 0;
        const uint32_t class_label = comparison_label(task.bank, label);
        for (uint32_t q = 0; q < active_count; ++q) {
            const Example query = examples[active[q]];
            if (query.family == task.fold) continue;
            const uint32_t medoid = medoid_label(task.bank, query);
            if (medoid == ABSENT) continue;
            const uint16_t d = distances[static_cast<size_t>(q) * slot_count + c];
            // An instruction shorter than this window cannot match any prototype.
            // Omit that class-independent miss from this width's medoid objective.
            if (d == UINT16_MAX) continue;
            if (comparison_label(task.bank, medoid) == class_label) {
                same += d * query.weight;
                same_count += query.weight;
                if (medoid == label) support += query.weight;
            } else {
                opposite += d * query.weight;
                opposite_count += query.weight;
            }
        }
        // Exact comparison of mean within/against-target distance for candidates
        // of the same label. The common denominator is fixed within this fit.
        const CandidateLoss current{
            static_cast<int64_t>(same) * opposite_count -
                static_cast<int64_t>(opposite) * same_count,
            same, c, support};
        if (same_count != 0 && opposite_count != 0 && better(current, best, slots, projection, width)) {
            best = current;
        }
    }
    bests[threadIdx.x] = best;
    for (uint32_t stride = THREADS / 2; stride != 0; stride /= 2) {
        __syncthreads();
        if (threadIdx.x < stride &&
            better(bests[threadIdx.x + stride], bests[threadIdx.x], slots, projection, width)) {
            bests[threadIdx.x] = bests[threadIdx.x + stride];
        }
    }
    if (threadIdx.x == 0 && bests[0].candidate != ABSENT) {
        const Slot winner = slots[bests[0].candidate];
        fitted[blockIdx.x].points[label] = {
            projection[winner.index].slots[slot_base(width) + winner.relative],
            deployed_label(task.bank, label), bests[0].support, winner.index, winner.relative};
    }
}

__global__ void measure_width(const FitTask *tasks, uint32_t task_count, const uint32_t *active,
                               uint32_t active_count, const Example *examples,
                               const Projections *projected, uint32_t width, Bank *fitted) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= task_count) return;
    const FitTask task = tasks[i];
    Bank &bank = fitted[i];
    bank.width = width;
    if ((task.bank == 1 && width != 0) || (task.bank >= 2 && width == 0)) return;
    bank.count = labels_for(task.bank);
    for (uint32_t p = 0; p < bank.count; ++p) {
        if (bank.points[p].votes == 0) {
            bank.count = 0;
            return;
        }
    }
    uint32_t counts[LABELS]{}, correct[LABELS]{};
    for (uint32_t q = 0; q < active_count; ++q) {
        const uint32_t source = active[q];
        const Example e = examples[source];
        if (e.family == task.fold) continue;
        const uint32_t target = deployed_label(task.bank, medoid_label(task.bank, e));
        if (target == ABSENT) continue;
        counts[target] += e.weight;
        const uint32_t chosen = select_bank(bank, projected[source], 15).target;
        if (chosen == target) correct[target] += e.weight;
    }
    bank.minimum_recall = 4096;
    for (uint32_t label = 0; label < LABELS; ++label) {
        if (counts[label] == 0) continue;
        const uint32_t recall = 4096 * correct[label] / counts[label];
        if (recall < bank.minimum_recall) bank.minimum_recall = recall;
        bank.correct += correct[label];
    }
}

__global__ void choose_width(const Bank *options, uint32_t task_count, Bank *selected) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= task_count) return;
    Bank winner{};
    for (uint32_t width = 0; width < WIDTHS; ++width) {
        const Bank &option = options[width * task_count + i];
        if (option.count != 0 &&
            (winner.count == 0 || option.minimum_recall > winner.minimum_recall ||
             (option.minimum_recall == winner.minimum_recall && option.correct > winner.correct))) {
            winner = option;
        }
    }
    selected[i] = winner;
}

__global__ void oof_score(const Example *examples, const Projections *projected,
                           uint32_t case_count, const Bank *fitted, Score *result) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= case_count * BANKS) return;
    const uint32_t row = i / BANKS;
    const uint32_t bank = i % BANKS;
    const Bank &selected = fitted[examples[row].family * BANKS + bank];
    result[i] = bank == 1 ? whole_opening(selected, projected[row]) : select_bank(selected, projected[row], 15);
}

void train(const HeaderWords &h, const std::vector<Example> &cases,
           const std::vector<uint32_t> &active, const std::vector<Projections> &projected_words,
           const DeviceArray<Example> &examples, const DeviceArray<Projections> &projected,
           const char *output) {
    for (uint32_t i = 0; i < active.size(); ++i) {
        if (active[i] >= cases.size() || cases[active[i]].active != i) {
            throw std::runtime_error("invalid sparse representative index");
        }
    }
    for (size_t i = 0; i < cases.size(); ++i) {
        const Example &e = cases[i];
        const uint32_t source = active[e.active];
        const Example &rep = cases[source];
        if (rep.family != e.family || rep.category != e.category || rep.take != e.take || rep.witnessed != e.witnessed ||
            std::memcmp(&projected_words[i], &projected_words[source], sizeof(Projections)) != 0) {
            throw std::runtime_error("sparse representative crosses a label, family or projected tape");
        }
    }
    std::vector<FitTask> tasks;
    for (uint32_t fold = 0; fold <= h.families; ++fold) {
        for (uint32_t bank = 0; bank < BANKS; ++bank) tasks.push_back({fold, bank});
    }
    DeviceArray<uint32_t> active_rows(active.size());
    active_rows.upload(active);
    DeviceArray<FitTask> d_tasks(tasks.size());
    d_tasks.upload(tasks);
    DeviceArray<Bank> width_models(WIDTHS * tasks.size());
    width_models.clear();
    for (uint32_t width = 0; width < WIDTHS; ++width) {
        std::vector<Slot> slots;
        for (uint32_t p : active) {
            const uint32_t count = count_slots(projected_words[p].length, width);
            for (uint32_t i = 0; i < count; ++i) slots.push_back({p, i});
        }
        if (slots.empty()) continue;
        DeviceArray<Slot> points(slots.size());
        points.upload(slots);
        DeviceArray<uint16_t> distances(slots.size() * active.size());
        distance_table<<<dim3((slots.size() + THREADS - 1) / THREADS, active.size()), THREADS>>>(
            points.data(), slots.size(), active_rows.data(), active.size(), projected.data(),
            width, distances.data());
        checked(cudaGetLastError(), "launch bounded L1 support");
        Bank *out = width_models.data() + width * tasks.size();
        choose_prototype<<<dim3(tasks.size(), LABELS), THREADS>>>(d_tasks.data(), points.data(),
            slots.size(), active_rows.data(), active.size(), examples.data(), projected.data(),
            distances.data(), width, out);
        checked(cudaGetLastError(), "launch exact balanced medoid fit");
        measure_width<<<(tasks.size() + THREADS - 1) / THREADS, THREADS>>>(
            d_tasks.data(), tasks.size(), active_rows.data(), active.size(), examples.data(),
            projected.data(), width, out);
        checked(cudaGetLastError(), "launch in-fold width comparison");
        checked(cudaDeviceSynchronize(), "complete fit width");
    }
    DeviceArray<Bank> selected(tasks.size());
    choose_width<<<(tasks.size() + THREADS - 1) / THREADS, THREADS>>>(
        width_models.data(), tasks.size(), selected.data());
    checked(cudaGetLastError(), "launch in-fold width selection");
    DeviceArray<Score> prediction(cases.size() * BANKS);
    oof_score<<<(cases.size() * BANKS + THREADS - 1) / THREADS, THREADS>>>(
        examples.data(), projected.data(), cases.size(), selected.data(), prediction.data());
    checked(cudaGetLastError(), "launch excluded-family prediction");
    const auto full = selected.download();
    const auto options = width_models.download();
    const auto results = prediction.download();
    std::vector<uint8_t> words;
    const auto append = [&words](const auto &source) {
        const auto *first = reinterpret_cast<const uint8_t *>(source.data());
        words.insert(words.end(), first, first + source.size() * sizeof(source[0]));
    };
    append(full);
    append(options);
    append(results);
    write_new(output, words);
}
