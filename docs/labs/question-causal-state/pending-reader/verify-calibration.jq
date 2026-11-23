def check($condition; $reason):
    if $condition then . else error($reason) end;
def pending: .role_handoff.pending_action;
def strip_reader: del(.role_handoff.pending_action.reader_inference);
def strip_force: del(.role_handoff.pending_action.intervention);
def prefix($pass; $pair):
    [$pass.empty_read, $pass.retry_policy, $pass.first_role,
     $pass.steps[:$pair.index], $pass.reply[:$pair.index], ($pair | del(.branch))];
def physical($row; $period):
    .steps[$period.index] as $step |
    $step.index == $period.index and $step.source == $period.source
    and $step.raw[21] == $period.source and $step.raw[22] == 16
    and $step.emitted == $row.prompt[$period.source] and $step.emitted == 16;
def span($row; $clause; $s):
    $s.byte_start >= $clause.byte_start and $s.byte_end <= $clause.byte_end
    and $s.byte_start < $s.byte_end
    and $s.token_start >= $clause.current_user_start and $s.token_end <= $clause.current_user_end
    and $s.token_start < $s.token_end and $s.byte_first_in_token >= 0 and $s.byte_end_in_last_token > 0
    and $s.token_ids == $row.prompt[$s.token_start:$s.token_end]
    and ($clause.token_offsets | index($s.token_start)) != null
    and ($clause.token_offsets | index($s.token_end - 1)) != null;
def counts(field): group_by(field) | map({key: (first | field), value: length}) | from_entries;

$slot[0] as $old |
$yes[0] as $force_true |
$no[0] as $force_false |
$expected[0] as $labels |
check(length == 512 and length == ($old|length) and length == ($force_true|length)
      and length == ($force_false|length) and length == ($labels|length); "historical row count differs") |
[
    range(length) as $i | .[$i] as $row |
    $labels[$i] as $label |
    check($row.id == $label.id and $row.id == $old[$i].id
          and $row.id == $force_true[$i].id and $row.id == $force_false[$i].id
          and $row.prompt == $old[$i].prompt and $row.prompt == $force_true[$i].prompt
          and $row.prompt == $force_false[$i].prompt; "input identity differs") |
    check([$row.baseline.passes[].empty_read] == [false]; "($row.id): new or missing pass lane") |
    $row.baseline.passes[] as $pass |
    ($pass|pending) as $p |
    $p.reader_inference as $r |
    $p.opportunity as $pair |
    $old[$i].baseline.passes[0] as $op |
    $force_true[$i].baseline.passes[0] as $tp |
    $force_false[$i].baseline.passes[0] as $fp |
    check($pair != null and $r.consumption == {index: $pair.index, consumed_bit: $r.bit}
          and $pair.first_period.index < $pair.second_period.index
          and $pair.second_period.index + 1 == $pair.index
          and ($pass|physical($row; $pair.first_period) and physical($row; $pair.second_period));
          "($row.id): invalid second-period consumption") |
    check(all([$op,$tp,$fp][];
          prefix($pass; $pair) == prefix(.; (.|pending|.opportunity)));
          "($row.id): prefix differs") |
    check([$p.mode,$p.bit,$p.inference] == ($op|pending|[.mode,.bit,.inference]);
          "($row.id): legacy receipt differs") |
    check(($r.bit == null and $r.status != "job_action_bound") or
          ($r.bit != null and $r.verb != null and $r.object != null and $r.status == "job_action_bound"
           and all([$r.verb,$r.object,$r.negator,$r.count,$r.scope][] | select(. != null);
                   span($row; $r.clause; .)));
          "($row.id): reader receipt lacks source evidence") |
    check(($r.bit == true and ($pass|strip_reader) == ($tp|strip_force))
          or ($r.bit == false and ($pass|strip_reader) == ($fp|strip_force))
          or ($r.bit == null and $pair.branch == "native_fallback"
              and ($p.bit != null or ($pass|strip_reader) == $op));
          "($row.id): branch differs from matching control") |
    {legacy: ($p.bit|tostring), read: ($r.bit|tostring), branch: $pair.branch,
     wording: $label.repeat_wording, status: $r.status,
     correct: ($r.bit == $label.owed),
     legacy_correct: ($p.bit == $label.owed)}
] as $rows |
{
    rows: ($rows | length),
    physical_prefixes_equal: ($rows | length),
    correct_bits: ($rows | map(select(.correct)) | length),
    legacy_correct_bits: ($rows | map(select(.legacy_correct)) | length),
    reader_bits: ($rows | counts(.read)),
    legacy_bits: ($rows | counts(.legacy)),
    branches: ($rows | counts(.branch)),
    statuses: ($rows | counts(.status)),
    by_wording: ($rows | group_by(.wording) | map({
        wording: first.wording, rows: length, correct: (map(select(.correct))|length),
        legacy_correct: (map(select(.legacy_correct))|length), reader_bits: counts(.read)
    }))
}
