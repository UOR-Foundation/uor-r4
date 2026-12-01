def demand(condition; message):
    if condition then . else error(message) end;

def active_routes:
    [
        .[] | .routes[5] | to_entries[]
        | .key as $head | .value as $route
        | range(4) as $slot
        | {head: $head, slot: $route.slots[$slot], weight: $route.weights_q15[$slot], raw: $route.raw_q15[$slot]}
    ] as $active
    | [
        [$active[] | select(.raw > 0) | (.head * 16 + ((.slot / 16) | floor))],
        [$active[] | select(.raw > 0) | (.head * 16 + (.slot % 16))],
        [$active[] | select(.weight > 0) | (.head * 256 + .slot)]
    ]
    | map(unique);

def protected:
    [.id, .prefix_u16le_sha256, .carry_i32le_sha256, .shift_hist_i32le_sha256,
     .routes[0:5], .tail.query, .tail.rotor, .tail.ffn];

def differences(path):
    [range(15) as $i | select(($base[$i] | path) != ($child[$i] | path))] | length;

demand(
    ($base | length) == 15 and ($child | length) == 15 and ($requests | length) == 15
    and ([$base[].id] == [$requests[].id]) and ([$base[].id] == [range(15)])
    and ($fit | length) == 1 and $fit[0].supervised_original_ids == 15
    and $base_parity[0].physical_sha256 == $parent_sha
    and $child_parity[0].physical_sha256 == $cold_sha
    and $base_parity[0].requests_sha256 == $request_sha
    and $child_parity[0].requests_sha256 == $request_sha
    and $base_parity[0].checkpoint_sha256 == $fit[0].parent_sha256
    and $child_parity[0].checkpoint_sha256 == $fit[0].checkpoint_sha256
    and $base_parity[0].original_id_carry_shift_match == true
    and $child_parity[0].original_id_carry_shift_match == true;
    "expected both exact one-update synthetic captures and their parity receipts"
)
| demand(($base | map(protected)) == ($child | map(protected)); "optimizer child changed protected state")
| ($base | active_routes) as $active
| $fit[0].nonzero_gradient_rows_key_a_key_b_values as $gradients
| $fit[0].effective_delta_rows_key_a_key_b_values as $deltas
| $fit[0].effective_delta_words_key_a_key_b_values as $delta_words
| demand(
    all(range(3); . as $i
        | ($deltas[$i] | length) > 0
        and ($gradients[$i] | unique | length) == ($gradients[$i] | length)
        and ($deltas[$i] | unique | length) == ($deltas[$i] | length)
        and ($gradients[$i] - $active[$i] | length) == 0
        and ($deltas[$i] - $gradients[$i] | length) == 0
        and $delta_words[$i] >= ($deltas[$i] | length));
    "unselected, duplicate or ineffective final-bank optimizer rows"
)
| demand(differences(.tail.read) > 0; "optimizer checkpoint did not change the live PKM read")
| {
    schema: "uor-r4.4409-tail-pkm-optimizer-support/1",
    requests_sha256: $request_sha,
    fitter_finite_summary_sha256: $fit_sha,
    parent_capture_sha256: $parent_sha,
    cold_child_capture_sha256: $cold_sha,
    rows: 15,
    active_rows_key_a_key_b_values: ($active | map(length)),
    nonzero_gradient_rows_key_a_key_b_values: ($gradients | map(length)),
    effective_delta_rows_key_a_key_b_values: ($deltas | map(length)),
    effective_delta_words_key_a_key_b_values: $delta_words,
    all_effective_rows_have_gradient_and_were_active: true,
    protected_pre_pkm_and_recurrent_words_match: true,
    boundaries_with_changed_final_routes_or_weights: differences(.routes[5]),
    boundaries_with_changed_final_slots: differences(.routes[5] | map(.slots)),
    boundaries_with_changed_final_read: differences(.tail.read),
    boundaries_with_changed_original_id_winner: differences(.winner),
}
