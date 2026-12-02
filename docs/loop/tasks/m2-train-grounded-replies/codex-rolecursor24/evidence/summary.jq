def count(f): map(select(f))|length;
def distribution: group_by(.)|map({value:.[0],n:length});
def passes($rows;$arm;$pass):
    [$rows[]|.[$arm][$pass]] as $a |
    {exact:($a|count(.exact)),starts:($a|count(.correct_opening)),
     named_entry:($a|count(.units[0].entry=="exact")),
     through_period:($a|count(.units[0].through_period)),
     entry_equal_id_wrong_source:($a|count(.units[0].equal_id_wrong_address)),
     value_stalls:($a|count(.units[0].stalled)),value_reversals:($a|count(.units[0].reversed)),
     first_false_transfer:($a|count(.units[0].false_transfer)),
     full_body_then_missed_eos:($a|count(.first_wrong.expected==1)),
     steps:([$a[].steps]|add),wrong_offsets:([$a[].first_wrong.offset]|distribution),
     terminations:([$a[].stop]|distribution)};
def arms($rows):
  ["baseline","role_only","cursor_only","combined"]|map(. as $k |
  {arm:$k,n:($rows|length),reached:($rows|count(.[$k].reached)),
   genuine_history:($rows|count(.[$k].earlier_stop=="eos" and .[$k].earlier_reply==.baseline.earlier_reply)),
   retries:($rows|count(.[$k].retry)),
   retry_steps:([$rows[]|select(.[$k].retry)|.[$k].returned.steps]|add//0),
   acquired_forms:($rows|count(.[$k].role_acquisition!=null)),
   paired_openings:($rows|group_by(.pair)|count(length==2 and all(.[];.[$k].returned.correct_opening)
      and (map(.[$k].reply[0])|unique|length)==2)),
   paired_distinct_exact:($rows|group_by(.pair)|count(length==2 and all(.[];.[$k].returned.exact)
     and (map(.[$k].reply)|unique|length)==2)),
   incorrect_earlier_opener:($rows|count(.baseline.returned.correct_opening and .[$k].returned.correct_opening==false)),
   returned_movement:([$rows[]|if .baseline.returned.exact and .[$k].returned.exact then "kept_exact"
     elif .baseline.returned.exact then "lost_exact" elif .[$k].returned.exact then "became_exact"
     elif .[$k].returned.first_wrong.offset > .baseline.returned.first_wrong.offset then "later"
     elif .[$k].returned.first_wrong.offset < .baseline.returned.first_wrong.offset then "earlier"
     else "same_offset" end]|distribution),
   first:passes($rows;$k;"first"),returned:passes($rows;$k;"returned")});
{issued:length,overall:arms(.),
 by_wording_and_role:(group_by([.wording,.role])|map({wording:.[0].wording,role:.[0].role,arms:arms(.)})),
 by_style:(group_by(.style)|map({style:.[0].style,arms:arms(.)}))}
