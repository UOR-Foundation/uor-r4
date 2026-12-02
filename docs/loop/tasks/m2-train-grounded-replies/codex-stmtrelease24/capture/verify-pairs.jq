def demand($p; $msg): if $p then . else error($msg) end;
def index_by_id($x): $x[0].rows | INDEX(.id);
(index_by_id($b)) as $blind
| (index_by_id($s)) as $spans
| (index_by_id($r)) as $roles
| (index_by_id($c)) as $copy
| (index_by_id($w)) as $wrong
| (index_by_id($e)) as $early
| .rows
| demand((map(select(.reached))|length)==($blind|length) and
         ($blind|length)==($spans|length) and ($blind|length)==($roles|length) and
         ($blind|length)==($copy|length) and ($blind|length)==($wrong|length);
         "packet counts differ")
| demand(all(.[]; . as $row | .expected==$early[.id].expected and
    if .reached then
        ($blind[.id].prompt==.prompt and $roles[.id].role==.role and $copy[.id].copy==.copy) and
        all(["job","home"][]; . as $k |
            $spans[$row.id][$k] ==
            (if $row.sources[$k]==null then null else [$row.sources[$k].start,$row.sources[$k].period] end)) and
        ($wrong[.id][.role] as $bad | .prompt[$bad[1]]==16) and
        (if .answerable then
            (.copy|length)==(.expected|length) and .expected[-1]==1 and .copy[-1]==null and
            all(range(0;(.copy|length)); . as $i |
                $row.copy[$i]==null or $row.expected[$i]==$row.prompt[$row.copy[$i]]) and
            ([.expected_units[]|(.source.period-.source.start+1)]|add) ==
                ([.copy[]|select(.!=null)]|length)
         else .expected==null and .copy==null end)
    else $blind[.id]==null and .stock_reply==null and .stock_stop==null end);
  "attempted/reached packet, reference, or physical copy mismatch")
| group_by(.pair)
| demand(all(.[]; ([.[]|{first_prompt,first_reply,first_stop}]|unique|length)==1 and
    if .[0].cohort=="release" then
        ([.[]|.sources]|unique|length)==1 and
        ([.[]|[.expected[:(.first_period+1)],.copy[:(.first_period+1)]]]|unique|length)==1 and
        all(.[]; if .pending=="stop" then .item_count==1 and .expected[.first_period+1]==1
                 else .item_count==2 and .expected[.first_period+1:.first_period+4]==[617,2097,315] end)
    else true end);
  "paired stock history or original addresses differ")
| {groups:length,attempted:(map(length)|add), reached:([.[][]|select(.reached)]|length)}
