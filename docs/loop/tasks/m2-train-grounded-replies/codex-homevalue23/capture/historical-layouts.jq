def need($ok; $message): if $ok then . else error($message) end;
def layout: [.conditions.terminal_pair, .terminal_action] | join(":");
def shape:
  del(.id, .turns, .job_value, .home_value, .question, .conditions.id);
def predecessor_class:
  .rows.baseline[-1] as $native
  | .rows.auth[-1] as $auth
  | if .terminal == "stop" and $native.physical_exact and $auth.physical_exact
    then "stop_pass"
    elif .terminal == "home" and $native.physical_exact and $auth.physical_exact
    then "home_pass"
    elif .terminal == "home" and $native.physical_exact == false and $auth.physical_exact
    then "home_live_repair"
    elif .terminal == "home" and $auth.physical_exact == false and
      $auth.home.in and $auth.home.surface_value_start and $auth.home.physical_value_start == false and
      $auth.physical_first_wrong.expected == $auth.physical_first_wrong.actual and
      $auth.physical_first_wrong.actual_source == null and
      $auth.literal_first_wrong.expected == 1 and $auth.literal_first_wrong.actual == 617
    then "home_value_gap"
    else error("unclassified predecessor layout "+.id) end;

($old[0]|INDEX(layout)) as $old
| ($grade[0]|INDEX(.id)) as $grade
| need(length == 576 and ($old|length) == 576 and ($grade|length) == 576;
       "layout census differs from predecessor")
| map(
    . as $new
    | layout as $key
    | $old[$key] as $prior
    | need($prior != null and ($prior|shape) == ($new|shape) and
           $prior.job_value != $new.job_value and $prior.home_value != $new.home_value and
           $prior.question != $new.question and $grade[$prior.id] != null;
           "new row does not preserve antecedent layout "+$key)
    | {layout:$key, id:$new.id, prior_id:$prior.id,
       predecessor_class:($grade[$prior.id]|predecessor_class)}
  ) as $rows
| ($rows|group_by(.predecessor_class)|map([.[0].predecessor_class,length])) as $census
| need($census == [["home_live_repair",144],["home_pass",72],["home_value_gap",72],["stop_pass",288]];
       "historical layout classification differs from predecessor report")
| {rows:$rows,census:$census}
