def check($condition; $reason):
    if $condition then . else error($reason) end;
def pending: .role_handoff.pending_action;
def strip_reader: del(.role_handoff.pending_action.reader_inference);
def strip_force: del(.role_handoff.pending_action.intervention);
def prefix($pass; $pair):
    [$pass.empty_read, $pass.retry_policy, $pass.first_role,
     $pass.steps[:$pair.index], $pass.reply[:$pair.index], ($pair | del(.branch)),
     $pass.instruction_carry.feature, $pass.instruction_carry.written_state];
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

$old[0] as $baseline |
$slot[0] as $native |
$yes[0] as $force_true |
$no[0] as $force_false |
$expected[0] as $labels |
check(length == 512 and
      all([$baseline,$native,$force_true,$force_false,$labels][]; length == 512);
      "historical row count differs") |
[
    range(length) as $i | .[$i] as $row |
    $labels[$i] as $label |
    check(all([$baseline,$native,$force_true,$force_false][] | .[$i];
          .id == $row.id and .prompt == $row.prompt) and $row.id == $label.id;
          "input identity differs") |
    check(all([$row,$baseline[$i],$native[$i],$force_true[$i],$force_false[$i]][];
          [.baseline.passes[].empty_read] == [false]); "new or missing pass lane") |
    $row.baseline.passes[0] as $pass |
    ($pass | pending) as $p |
    $p.reader_inference as $r |
    $p.opportunity as $pair |
    $baseline[$i].baseline.passes[0] as $bp |
    $native[$i].baseline.passes[0] as $np |
    $force_true[$i].baseline.passes[0] as $tp |
    $force_false[$i].baseline.passes[0] as $fp |
    check(($r | has("scope_evidence")) == ($arm == "pending-scope" or $arm == "pending-scope-job")
          and ($r | has("job_reference_evidence")) == ($arm == "pending-job-ref" or $arm == "pending-scope-job");
          "\($row.id): reader capabilities differ") |
    check($pair != null and $r.consumption == {index: $pair.index, consumed_bit: $r.bit}
          and $pair.first_period.index < $pair.second_period.index
          and $pair.second_period.index + 1 == $pair.index
          and ($pass | physical($row; $pair.first_period) and physical($row; $pair.second_period));
          "\($row.id): invalid second-period consumption") |
    check(all([$bp,$np,$tp,$fp][];
          prefix($pass; $pair) == prefix(.; (.|pending|.opportunity)));
          "\($row.id): prefix differs") |
    check([$p.mode,$p.bit,$p.inference] == ($np|pending|[.mode,.bit,.inference]);
          "\($row.id): legacy receipt differs") |
    check(($r.bit == null and $r.status != "job_action_bound") or
          ($r.bit != null and $r.verb != null and $r.object != null and $r.status == "job_action_bound"
           and ($r.scope_evidence == null or $r.scope_evidence.command != null)
           and ($r.job_reference_evidence == null or $r.job_reference_evidence.role != null)
           and all([$r.verb,$r.object,$r.negator,$r.count,$r.scope,$r.scope_evidence.command,
                    $r.scope_evidence.prefix,$r.scope_evidence.suffix,$r.scope_evidence.count_qualifier,
                    $r.job_reference_evidence.role][] | select(. != null); span($row; $r.clause; .)));
          "\($row.id): reader receipt lacks source evidence") |
    check(($r.bit == true and ($pass|strip_reader) == ($tp|strip_force))
          or ($r.bit == false and ($pass|strip_reader) == ($fp|strip_force))
          or ($r.bit == null and $pair.branch == "native_fallback" and ($pass|strip_reader) == $np);
          "\($row.id): branch differs from matching control") |
    ($bp | pending | .reader_inference.bit) as $old_bit |
    check($old_bit == null or $r.bit == $old_bit; "\($row.id): lost or reversed an old read") |
    {read: ($r.bit|tostring), branch: $pair.branch, wording: $label.repeat_wording, status: $r.status,
     scope: ($r.scope_evidence.status // "disabled"), job_reference: ($r.job_reference_evidence.status // "disabled"),
     correct: ($r.bit == $label.owed), counterfeit: ($r.bit != null and $r.bit != $label.owed),
     recovered: ($old_bit == null and $r.bit == $label.owed)}
] as $rows |
{arm: $arm, rows: ($rows | length), exact_prefixes: ($rows | length), control_matches: ($rows | length),
 recognized: ($rows | map(select(.correct)) | length),
 recovered: ($rows | map(select(.recovered)) | length),
 counterfeit_bits: ($rows | map(select(.counterfeit)) | length),
 decisions: ($rows | counts(.read)), branches: ($rows | counts(.branch)),
 statuses: ($rows | counts(.status)), scope: ($rows | counts(.scope)),
 job_reference: ($rows | counts(.job_reference)),
 by_wording: ($rows | group_by(.wording) | map({
    wording: first.wording, rows: length, correct: (map(select(.correct))|length), decisions: counts(.read)
 }))}
