def exact: .reached and .stock_stop=="eos" and .stock_reply==.expected;
def prefix($idx): .reached and $idx!=null and .stock_reply[:($idx+1)]==.expected[:($idx+1)];
def difference:
    . as $row | first(range(0;([(.expected|length),(.stock_reply|length)]|max)) as $i
    | select($row.expected[$i]!=$row.stock_reply[$i])
    | {offset:$i,expected_id:$row.expected[$i],observed_id:$row.stock_reply[$i]});
def counts:
    {attempted:length,reached:map(select(.reached))|length,
     first_eos:map(select(.first_stop=="eos"))|length,
     first_capped:map(select(.first_stop=="max_tokens"))|length,
     first_exhausted:map(select(.first_stop=="reader_exhausted"))|length,
     failed_cli:map(select(.stock_exit!=0))|length,
     exact_through_eos:map(select(exact))|length,
     unavailable:map(select(.reached|not))|length,
     first_job_through_period:map(select(prefix(.first_period)))|length,
     second_home_through_period:map(select(prefix(.home_period)))|length,
     third_job_through_period:map(select(prefix(.third_period)))|length,
     second_eos:map(select(.stock_stop=="eos"))|length,
     second_exhausted:map(select(.stock_stop=="reader_exhausted"))|length,
     second_capped:map(select(.stock_stop=="max_tokens"))|length};
.rows
| {overall:counts,
   directions:(group_by(.pending)|map({pending:.[0].pending}+counts)),
   families:(group_by([.conditions.family,.pending])|map({family:.[0].conditions.family,pending:.[0].pending}+counts)),
   pairs:(group_by(.pair)|{attempted:length,reached:map(select(all(.[];.reached)))|length,
      both_exact_through_eos:map(select(all(.[];exact)))|length}),
   first_mismatches:([.[]|select(.reached and (exact|not))|difference]|group_by([.offset,.expected_id,.observed_id])|
     map(.[0]+{count:length}))}
