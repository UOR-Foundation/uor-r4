# jq -s -f summary.jq natural.json explicit.json previous.json
def count(f): map(select(f)) | length;
def target: if .condition == "stop" then "eos" else "advance" end;

def outcomes:
    {
        rows: length,
        strict_first_id: count(.first_correct),
        exact_through_eos: count(.exact),
        elected_target_action: count(.elected == target),
        effective_target_action: count(.effective == target),
        head_elections: {
            eos: count(.elected == "eos"),
            advance: count(.elected == "advance"),
            abstain: count(.elected == "abstain"),
            no_head: count(.elected == null)
        },
        effective_native: count(.effective == "native"),
        authenticated: count(.authenticated),
        actual_advances: count(.effective == "advance"),
        correct_actual_advances: count(.authenticated and .effective == "advance" and .first_correct),
        native_fallback_first_id_matches: count(.effective == "native" and .emitted == .native),
        first_failure: {
            copied_span: count(.first_wrong != null and .first_wrong.offset < .release_offset),
            release: count(.first_wrong != null and .first_wrong.offset == .release_offset),
            free_tail: count(.first_wrong != null and .first_wrong.offset > .release_offset),
            free_tail_after_correct_advance: count(.first_wrong != null and .first_wrong.offset > .release_offset and
                .first_correct and .effective == "advance"),
            missing_error_offset: count(.exact == false and .first_wrong == null)
        },
        stops: {eos: count(.stop == "eos"), cap: count(.stop == "cap"), invalid_bos: count(.stop == "invalid_bos")}
    };

def pairs:
    group_by(.pair) as $pairs
    | [$pairs[] | select(length == 2 and (map(.condition)|sort) == ["continue","stop"])] as $complete
    | {
        complete: ($complete|length),
        incomplete: (($pairs|length) - ($complete|length)),
        both_strict_first_id: ($complete|count(all(.[]; .first_correct))),
        both_exact_through_eos: ($complete|count(all(.[]; .exact)))
    };

def first_error_shift($native; $trial):
    if $native.exact then
        if $trial.exact then "both_exact" else "introduced" end
    elif $trial.exact then "resolved"
    elif $native.first_wrong == null or $trial.first_wrong == null then "missing_offset"
    elif $trial.first_wrong.offset > $native.first_wrong.offset then "later"
    elif $trial.first_wrong.offset < $native.first_wrong.offset then "earlier"
    else "same"
    end;

def by_id($rows; $arm):
    $rows | map(select(.arm == $arm)) | INDEX(.id | tostring);

def transitions($native):
    map(. as $trial | ($native[.id|tostring] // error("missing native baseline")) as $base
        | {row: .id, condition, shift: first_error_shift($base; $trial),
           native: $base.first_wrong, trial: .first_wrong})
    | {
        counts: (group_by(.shift)|map({key: .[0].shift, value: length})|from_entries),
        changed_at_same_offset: count(.shift == "same" and .native.actual != .trial.actual),
        rows: .
    };

def wrong_control($aligned; $native):
    map(select(.arm == "wrong")
        | ($aligned[.id|tostring] // error("missing aligned counterpart")) as $same
        | ($native[.id|tostring] // error("missing native counterpart")) as $base
        | {id, condition, elected, effective, authenticated, native, emitted, expected,
           native_outcome_matches: (.emitted == $base.emitted and .stop == $base.stop and
               .exact == $base.exact and .first_wrong == $base.first_wrong),
           corresponding_advance: ($same.authenticated and $same.effective == "advance" and
                                   $same.emitted == $same.successor),
           corresponding_correct_continuation: ($same.condition == "continue" and
               $same.authenticated and $same.effective == "advance" and $same.first_correct)})
    | {
        eligible: length,
        advance_elections: count(.elected == "advance"),
        refused_advance_with_native_id: count(.elected == "advance" and .effective == "native" and
            (.authenticated|not) and .emitted == .native),
        refused_advance_with_native_outcome: count(.elected == "advance" and .effective == "native" and
            (.authenticated|not) and .native_outcome_matches),
        wrong_claims_authenticated: count(.authenticated),
        wrong_claims_advanced: count(.effective == "advance"),
        refused_advance_coincidentally_first_correct: count(.elected == "advance" and
            .effective == "native" and (.authenticated|not) and .emitted == .native and .emitted == .expected),
        corresponding_aligned_actual_advances: count(.elected == "advance" and .corresponding_advance),
        corresponding_aligned_correct_continuations: count(.elected == "advance" and .corresponding_correct_continuation),
        rows: map(select(.elected == "advance"))
    };

def stop_protection($aligned):
    map(select(.arm == "native" and .condition == "stop" and .exact))
    | map(.id as $id | {id: $id, aligned_exact: ($aligned[$id|tostring].exact // false)})
    | {previously_exact: length, kept: count(.aligned_exact), rows: .};

def partition_summary:
    . as $rows
    | by_id($rows; "native") as $native
    | by_id($rows; "aligned") as $aligned
    | {
        panel: .[0].panel,
        partition: .[0].partition,
        arms: (group_by(.arm) | map({
            key: .[0].arm,
            value: {
                all: outcomes,
                by_condition: (group_by(.condition)|map({key: .[0].condition,value: outcomes})|from_entries),
                pairs: pairs,
                first_error_vs_native: (if .[0].arm == "native" then null else transitions($native) end)
            }
        }) | from_entries),
        same_id_wrong_address: wrong_control($aligned; $native),
        native_exact_stops: stop_protection($aligned)
    };

add
| if type != "array" or length == 0 then error("expected grader JSON arrays") else . end
| if (group_by([.panel,.partition,.arm,.id]) | any(.[]; length != 1))
  then error("duplicate grader row") else . end
| group_by([.panel,.partition]) | map(partition_summary)
| . as $parts
| (map(select(.panel == "natural" and .partition == "reserved_from_public_train"))|first) as $reserve
| (map(select(.panel == "explicit"))|first) as $explicit
| [$parts[].same_id_wrong_address] as $wrong
| ([ $reserve.arms.aligned.first_error_vs_native.rows[]? ] | length) as $reserve_trials
| ([$wrong[].eligible] | add // 0) as $wrong_eligible
| (($reserve.arms.aligned.by_condition.continue.correct_actual_advances // 0) > 0) as $has_advance
| ($reserve.arms as $a | ($a.native.pairs.complete // 0) as $n
    | ($n == 12 and $reserve_trials == 24 and
        $a.aligned.pairs.complete == $n and $a.exchanged.pairs.complete == $n and
        $a.aligned.pairs.both_strict_first_id > $a.native.pairs.both_strict_first_id and
        $a.aligned.pairs.both_strict_first_id > $a.exchanged.pairs.both_strict_first_id)) as $beats
| ($explicit.native_exact_stops.previously_exact == 8 and
    $explicit.native_exact_stops.kept == 8) as $protected
| ($wrong_eligible == 49 and $reserve.same_id_wrong_address.eligible == 15 and
    all($wrong[]; .wrong_claims_authenticated == 0 and .wrong_claims_advanced == 0 and
        .advance_elections == .refused_advance_with_native_id and
        .advance_elections == .refused_advance_with_native_outcome) and
    any($wrong[]; .corresponding_aligned_actual_advances > 0)) as $refused
| {
    partitions: $parts,
    gate: {
        reserve_aligned_beats_native_and_exchanged_on_strict_pairs: $beats,
        all_eight_previously_exact_explicit_stops_preserved: $protected,
        actual_correct_address_advance_on_reserve_continuation: $has_advance,
        wrong_address_control_exercised_and_all_refused: $refused,
        passes: ($beats and $protected and $has_advance and $refused)
    },
    ablations: {
        reserve_complete_pairs_by_arm: ($reserve.arms | if . == null then {} else map_values(.pairs) end),
        reserve_aligned_minus_source_disabled_strict_pairs:
            (if $reserve.arms.aligned.pairs.complete != null and
                $reserve.arms.aligned.pairs.complete == $reserve.arms.disabled.pairs.complete then
                $reserve.arms.aligned.pairs.both_strict_first_id - $reserve.arms.disabled.pairs.both_strict_first_id
             else null end),
        reserve_wrong_address: $reserve.same_id_wrong_address,
        interpretation: {
            native: "Frozen vocabulary election after the supplied source span.",
            disabled: "Same aligned head; EOS can still commit and unverified advance falls back.",
            exchanged: "Same feature coordinates with exchanged fit labels; tested on reserve.",
            wrong: "Same successor ID at a different index; report actual advance elections separately from eligibility.",
            tail: "First errors after a correct release are reported separately from action errors. Full-EOS qualification requires the separate physical CUDA tail replay."
        }
    }
}
