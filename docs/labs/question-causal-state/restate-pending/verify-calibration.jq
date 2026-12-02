def check($condition; $reason):
    if $condition then . else error($reason) end;
def pending: .role_handoff.pending_action;
def strip_control: del(.role_handoff.pending_action.intervention);
def proof($row; $period):
    .steps[$period.index] as $step |
    $step.index == $period.index and $step.source == $period.source
    and $step.raw[21] == $period.source and $step.raw[22] == $step.emitted
    and $step.emitted == $row.prompt[$period.source] and $step.emitted == 16;
def identity($pair): $pair | del(.branch);
def aligned($row; $old; $pass):
    ($pass | pending) as $p |
    ($old | pending) as $n |
    ($p.opportunity // $n.opportunity) as $pair |
    check($pass.empty_read == $old.empty_read and $pass.retry_policy == $old.retry_policy
          and $pass.first_role == $old.first_role;
          "\($row.id): retry lane or opener differs") |
    if $pair == null then
        check(($pass | strip_control) == $old; "\($row.id): ungated pass changed")
    else
        check(identity($p.opportunity) == identity($n.opportunity)
              and $pass.steps[:$pair.index] == $old.steps[:$pair.index]
              and $pass.reply[:$pair.index] == $old.reply[:$pair.index];
              "\($row.id): prefix or source-period witness differs")
    end |
    if $p.bit == $forced then
        check(($pass | strip_control) == $old; "\($row.id): matching-bit pass changed")
    else . end;
def captured($row; $pass):
    ($pass | pending) as $p |
    $p.opportunity as $pair |
    check($p.mode == "inferred" and $p.inference.bit == $p.bit
          and $p.intervention.forced_bit == $forced
          and ($p.inference.status | type) == "string"; "\($row.id): bad intake receipt") |
    if $pair == null then
        check($p.intervention.consumption == null; "\($row.id): ungated consumption")
    else
        check($p.intervention.consumption == {
                  index: $pair.index, native_bit: $p.bit, consumed_bit: $forced
              }
              and $pair.first_period.index < $pair.second_period.index
              and $pair.second_period.index + 1 == $pair.index
              and ($pass | proof($row; $pair.first_period) and proof($row; $pair.second_period));
              "\($row.id): bad consumed bit or physical period") |
        if $forced then
            if $pair.order == "home_first" then
                check($pair.branch == "saved_job" and $p.opening.index == $pair.index;
                      "\($row.id): missing saved-job attempt")
            else
                check($pair.order == "job_first" and $pair.branch == "native_job" and $p.opening == null;
                      "\($row.id): missing native-job branch")
            end |
            check($p.terminal == null or ($p.repeated_period != null and
                  $p.terminal.index == $p.repeated_period.index + 1);
                  "\($row.id): true arm restored before verified repeat")
        else
            check($pair.branch == "terminal" and $p.terminal.index == $pair.index and $p.opening == null
                  and $p.reads == [] and $p.repeated_period == null;
                  "\($row.id): false arm did not attempt immediate terminal")
        end
    end;
def count_by(field): group_by(field) | map({key: (first | field), value: length}) | from_entries;

$baseline[0] as $frozen |
check(length == ($frozen | length) and length == 512; "historical row count differs") |
[
    range(length) as $i |
    .[$i] as $row |
    $frozen[$i] as $prior |
    check($row.id == $prior.id and $row.prompt == $prior.prompt
          and $row.baseline.form_route == $prior.baseline.form_route; "input or form route differs") |
    check($row.baseline.passes[0].empty_read == false
          and $prior.baseline.passes[0].empty_read == false; "\($row.id): missing initial lane") |
    $row.baseline.passes[] as $pass |
    ($prior.baseline.passes[] | select(.empty_read == $pass.empty_read)) as $old |
    check(($pass | pending | [.bit,.inference]) == ($old | pending | [.bit,.inference]);
          "\($row.id): native intake differs") |
    aligned($row; $old; $pass) |
    captured($row; $pass) |
    ($pass | pending) as $p |
    {lane: ($pass.empty_read | tostring), native: ($p.bit | tostring),
     branch: ($p.opportunity.branch // "unreached"),
     disagrees: ($p.opportunity != null and $p.bit != null and $p.bit != $forced),
     abstention_consumed: ($p.opportunity != null and $p.bit == null),
     changed: (($pass | strip_control) != $old)}
] as $paired |
[
    range(length) as $i | .[$i] as $row | $frozen[$i] as $prior |
    $row.baseline.passes[] as $pass |
    select(all($prior.baseline.passes[]; .empty_read != $pass.empty_read)) |
    check($pass.empty_read == true; "\($row.id): unexpected unmatched lane") |
    captured($row; $pass) |
    $row.id
] as $candidate_only |
[
    range(length) as $i | .[$i] as $row | $frozen[$i] as $prior |
    $prior.baseline.passes[] as $pass |
    select(all($row.baseline.passes[]; .empty_read != $pass.empty_read)) |
    check($pass.empty_read == true; "\($row.id): unexpected missing lane") |
    $row.id
] as $baseline_only |
check(($paired | any(.disagrees)) and ($paired | any(.abstention_consumed))
      and ($paired | any(.changed)); "calibration lacks an exercised counterfactual or abstention") |
{
    forced_bit: $forced, rows: length, paired_passes: ($paired | length),
    paired_lanes: ($paired | count_by(.lane)), native_bits: ($paired | count_by(.native)),
    branches: ($paired | count_by(.branch)),
    disagreements: ($paired | map(select(.disagrees)) | length),
    abstentions_consumed: ($paired | map(select(.abstention_consumed)) | length),
    changed_passes: ($paired | map(select(.changed)) | length),
    candidate_only_retry_ids: $candidate_only, baseline_only_retry_ids: $baseline_only
}
