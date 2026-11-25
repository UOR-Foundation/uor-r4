// Fixed fixture exercises admission, a native opening, authenticated release,
// and the resulting writer key through its EOS.
void finite() {
    const std::vector<uint32_t> tape{11, 12, 21, 2, 13, 14, 22, 2, 31, 32, 33, 34, 35, 36, 37};
    const std::vector<uint32_t> signatures{11, 12, 13, 14};
    const std::vector<Example> examples{{0, uint32_t(tape.size()), 0, uint32_t(tape.size()), 2, 3, 4, 1}};
    std::vector<Projections> features(1);
    features[0].length = 7;
    features[0].slots[slot_base(1)].coords[0] = -1;
    features[0].slots[slot_base(1) + 4].coords[0] = 1;
    for (uint32_t slot = 2; slot < 5; ++slot) {
        features[0].slots[slot_base(3) + slot].coords[0] = 1;
    }

    std::vector<RouteWords> routes(LABELS);
    for (uint32_t i = 0; i < LABELS; ++i) {
        routes[i].key[0] = i + 5;
        routes[i].first_kind = COPY;
        routes[i].first_a = signatures[i / 2 * 2];
        routes[i].first_b = signatures[i / 2 * 2 + 1];
    }
    std::vector<Bank> banks(BANKS);
    banks[0].count = 2;
    banks[0].points[0].votes = banks[0].points[1].votes = 1;
    banks[0].points[0].feature.coords[0] = 4;
    banks[0].points[1].target = 1;
    banks[3].width = ENDING_WIDTH;
    banks[3].count = 2;
    banks[3].points[0].votes = banks[3].points[1].votes = 1;
    banks[3].points[1].target = 1;
    banks[3].points[1].feature.coords[0] = 1;

    auto row = [](int32_t coordinate, uint32_t completed, Action action) {
        Row result{};
        result.key.instruction[0] = coordinate;
        result.key.completed = completed;
        result.key.recent[0] = result.key.recent[1] = ABSENT;
        result.action = action;
        result.votes[0] = 1;
        return result;
    };
    const std::vector<Row> rows{
        row(0, 0, {COPY, 11, 12}), row(0, 1, {COPY, 13, 14}), row(0, 2, {COPY, 11, 12}),
        row(5, 3, {STOP, 0, 0}), row(6, 3, {STOP, 0, 0}),
    };
    HeaderWords h{};
    h.cases = examples.size();
    h.rows = rows.size();
    h.signatures = signatures.size() / 2;
    h.cap = CAP;

    DeviceArray<Example> d_examples(examples.size());
    DeviceArray<uint32_t> d_tape(tape.size()), d_signatures(signatures.size());
    DeviceArray<Projections> d_features(features.size());
    DeviceArray<Bank> d_banks(banks.size());
    DeviceArray<RouteWords> d_routes(routes.size());
    DeviceArray<Row> d_rows(rows.size());
    DeviceArray<Trajectory> result(1);
    DeviceArray<Slots> locations(1);
    d_examples.upload(examples);
    d_tape.upload(tape);
    d_signatures.upload(signatures);
    d_features.upload(features);
    d_banks.upload(banks);
    d_routes.upload(routes);
    d_rows.upload(rows);
    Policy policy{};
    for (uint32_t i = 0; i < 2; ++i) {
        auto &p = policy.admission.points[i];
        p.target = i;
        p.votes = 1;
        p.pair.first.words[0] = i ? -1 : 1;
        p.pair.second.words[0] = i ? 1 : -1;
        policy.role.points[i] = p;
        policy.role.points[i].target = i ? 0 : 2;
    }
    for (Entry entry : {NATIVE, ORDERED, PERMUTED}) {
        policy.entry = entry;
        for (Ending ending : {ALL, RIGHT, LEFT}) {
            policy.ending = ending;
            result.clear();
            verify<<<1, 1>>>(h, d_examples.data(), d_tape.data(), d_signatures.data(), d_features.data(),
                d_banks.data(), d_routes.data(), d_rows.data(), policy, result.data(), locations.data());
            checked(cudaGetLastError(), "launch finite window trajectory");
            const Trajectory actual = result.download()[0];
            const Slots slots = locations.download()[0];
            if (entry == PERMUTED) {
                if (actual.admitted || actual.reply.steps || actual.release_reached ||
                    slots.admission != ABSENT || actual.admission.by_target[0] != 0 ||
                    actual.admission.by_target[1] != 0) {
                    throw std::runtime_error("finite permutation must preserve the admission tie");
                }
                continue;
            }
            const uint32_t target = ending == ALL ? ABSENT : ending == RIGHT ? 1 : 0;
            const uint32_t initial = entry == NATIVE ? 0 : 5;
            const uint32_t release_key = target == ABSENT ? initial : 5 + target;
            const uint32_t slot = entry == NATIVE ? ABSENT : 0;
            if (!actual.admitted || !actual.release_reached || actual.release_route != target ||
                actual.verified_first.source != 2 || actual.verified_first.period != 3 ||
                actual.reply.outcome != 1 || actual.reply.steps != 7 ||
                actual.reply.output[5].candidate.source != 3 || actual.reply.output[6].candidate.token != 1 ||
                actual.active_key[0].coords[0] != initial || actual.active_key[6].coords[0] != release_key ||
                slots.admission != slot || slots.opening != slot ||
                slots.ending[0] != (ending == RIGHT ? 3u : 0u) ||
                slots.ending[1] != (ending == RIGHT ? 3u : ending == LEFT ? 0u : 2u)) {
                throw std::runtime_error("finite window trajectory, original slot or EOS mismatch");
            }
        }
    }
    std::puts("window finite passed for all nine entry/ending combinations");
}
