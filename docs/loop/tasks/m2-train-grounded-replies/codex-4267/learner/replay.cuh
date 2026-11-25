// Closed-loop deployment replay. No inputs describe a serving route or
// answer. The separate TRAIN anchor check forces the frozen prior route to
// authenticate the labelled release state on an original-address tape.
__device__ void set_key(Key &key, const RouteWords &route) {
    for (uint32_t i = 0; i < 32; ++i) key.instruction[i] = route.key[i];
}
__device__ bool same_first(const RouteWords &route, Action action) {
    return same_action({route.first_kind, route.first_a, route.first_b}, action);
}

__global__ void policy_replay(HeaderWords h, const Example *examples, const uint32_t *tape,
                              const uint32_t *signatures, const Projections *projected,
                              const Bank *banks, const RouteWords *routes,
                              const Row *rows, Trajectory *output) {
    const uint32_t index = blockIdx.x * blockDim.x + threadIdx.x;
    if (index >= h.cases) return;
    const Example example = examples[index];
    const TurnCase turn = frame(example);
    const Projections &features = projected[index];
    Trajectory &out = output[index];
    out.admission = h.admission ? select_bank(banks[0], features, 3) : absent_score();
    out.admitted = !h.admission || out.admission.target == 1;
    out.opening = out.release = absent_score();
    out.opening_route = out.release_route = ABSENT;
    out.reply.outcome = 2;
    for (uint32_t i = 0; i < h.signatures && !out.has_declaration; ++i) {
        Candidate candidate;
        out.has_declaration = resolve(
            turn, tape, {COPY, signatures[2 * i], signatures[2 * i + 1]}, candidate);
    }
    if (!out.admitted || !out.has_declaration) return;
    if (h.mode == WHOLE || h.mode == PHASED) {
        out.opening = h.mode == WHOLE ? whole_opening(banks[1], features)
                                      : select_bank(banks[2], features, 15);
        out.opening_route = out.opening.target;
    }
    if (h.mode == TEACHER) out.opening_route = example.category;
    Key key{};
    for (uint32_t i = 0; i < 32; ++i) key.instruction[i] = features.slots[0].coords[i];
    if (out.opening_route != ABSENT) set_key(key, routes[out.opening_route]);

    State state{0, {ABSENT, ABSENT}, ABSENT, ABSENT};
    uint32_t previous = ABSENT, previous_token = ABSENT;
    Candidate first_copy{};
    out.reply.outcome = 3;
    for (uint32_t i = 0; i < h.cap; ++i) {
        const uint32_t prior_completed = state.completed;
        const Step step = next_step(rows, h.rows, turn, tape, state, key, 0, previous, previous_token);
        if (step.candidate.action.kind == 0) {
            out.reply.outcome = 2;
            return;
        }
        if (step.candidate.action.kind == ABSENT) {
            out.reply.outcome = 4;
            return;
        }
        for (uint32_t c = 0; c < 32; ++c) out.active_key[i].coords[c] = key.instruction[c];
        out.reply.output[out.reply.steps++] = step;
        if (prior_completed == 0 && step.candidate.action.kind == COPY) first_copy = step.candidate;
        if (prior_completed == 0 && state.completed == 1) out.verified_first = first_copy;
        if (prior_completed == 2 && state.completed == 3 && out.opening_route != ABSENT &&
            same_first(routes[out.opening_route], out.verified_first.action)) {
            out.release_reached = true;
            if (h.mode == WHOLE) {
                uint32_t allowed = 0;
                for (uint32_t r = 0; r < LABELS; ++r) {
                    if (same_first(routes[r], out.verified_first.action)) allowed |= 1u << r;
                }
                out.release = select_bank(banks[1], features, allowed);
            } else if (h.mode == PHASED) {
                out.release = select_bank(banks[3 + out.opening_route / 2], features, 15);
            }
            out.release_route = out.release.target;
            if (out.release_route != ABSENT) set_key(key, routes[out.release_route]);
        }
        if (step.candidate.token == turn.eos) {
            out.reply.outcome = 1;
            return;
        }
    }
}

void replay(const HeaderWords &h, const DeviceArray<Example> &examples, const DeviceArray<uint32_t> &tape,
            const DeviceArray<uint32_t> &signatures, const DeviceArray<Projections> &projected,
            const std::vector<Bank> &banks, const std::vector<RouteWords> &routes,
            const std::vector<Row> &rows, const char *output) {
    for (const Bank &bank : banks) {
        if (bank.width >= WIDTHS || bank.count > LABELS) throw std::runtime_error("invalid replay bank");
        for (uint32_t i = 0; i < bank.count; ++i) {
            if (bank.points[i].target >= LABELS || bank.points[i].votes == 0) {
                throw std::runtime_error("invalid replay prototype");
            }
        }
    }
    DeviceArray<Bank> d_banks(banks.size());
    d_banks.upload(banks);
    DeviceArray<RouteWords> d_routes(routes.size());
    d_routes.upload(routes);
    DeviceArray<Row> d_rows(rows.size());
    d_rows.upload(rows);
    DeviceArray<Trajectory> result(h.cases);
    result.clear();
    policy_replay<<<(h.cases + THREADS - 1) / THREADS, THREADS>>>(h, examples.data(), tape.data(),
        signatures.data(), projected.data(), d_banks.data(), d_routes.data(), d_rows.data(), result.data());
    checked(cudaGetLastError(), "launch real source and policy replay");
    write_new(output, result.download());
}
