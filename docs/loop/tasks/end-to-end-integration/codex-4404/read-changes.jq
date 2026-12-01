# jq -n --slurpfile observed observation.json --slurpfile result grade.json -f read-changes.jq
def need($condition;$message): if $condition then . else error($message) end;
def n(pred): map(select(pred)) | length;
def median: sort | length as $n | if $n==0 then null elif $n%2==1 then .[($n/2|floor)] else (.[($n/2)-1]+.[$n/2])/2 end;
def read: .pkm_slots_by_layer_head |
  need(length==6 and all(.[]; length==8 and all(.[]; length==4 and (unique|length)==4 and all(.[]; type=="number" and floor==. and .>=0 and .<256)));"PKM array shape/slot");
def comparison($a;$b):
  ($a | read) as $x | ($b | read) as $y |
  [range(6) as $l | [range(8) as $h | $x[$l][$h] as $v | $y[$l][$h] as $w |
    {different_ordered:($v!=$w),different_set:(($v|sort)!=($w|sort)),first_changed:($v[0]!=$w[0]),
     slots_replaced:([$v[] as $i|select($w|index($i)==null)|$i]|length)}]] as $reads |
  {carry_changed:($a.carry_i32le_sha256!=$b.carry_i32le_sha256),shift_changed:($a.shift_hist_i32le_sha256!=$b.shift_hist_i32le_sha256),
   winner_changed:($a.winner!=$b.winner), ordered_heads:([$reads[][]|select(.different_ordered)]|length),
   set_heads:([$reads[][]|select(.different_set)]|length),first_slot_heads:([$reads[][]|select(.first_changed)]|length),
   replacement_by_layer:[$reads[]|map(.slots_replaced)|add]};
($observed[0].rows | INDEX(.id|tostring)) as $obs |
$result[0].probes | sort_by(.probe.domain,.probe.cohort,.probe.site) | group_by([.probe.domain,.probe.cohort,.probe.site]) |
[.[] | . as $g | ($g|group_by(.probe.pair)|map(
    need(length==2 and .[0].probe.history_id==.[1].probe.partner_id and .[1].probe.history_id==.[0].probe.partner_id;"pair membership") |
    .[0] as $l | .[1] as $r | $obs[($l.probe.id|tostring)] as $a | $obs[($r.probe.id|tostring)] as $b |
    need($a.prefix_u16le_sha256==$l.probe.prefix_u16le_sha256 and $b.prefix_u16le_sha256==$r.probe.prefix_u16le_sha256;"probe join") |
    comparison($a;$b)+{pair:$l.probe.pair, both_correct:($l.observation.winner==$l.probe.own and $r.observation.winner==$r.probe.own)}
  )) as $pairs |
  {key:([$g[0].probe.domain,$g[0].probe.cohort,$g[0].probe.site]|join("/")),
   value:{pairs:($pairs|length),carry_changes:($pairs|n(.carry_changed)),shift_changes:($pairs|n(.shift_changed)),winner_changes:($pairs|n(.winner_changed)),
   any_ordered_read_change:($pairs|n(.ordered_heads>0)),any_read_set_change:($pairs|n(.set_heads>0)),any_first_slot_change:($pairs|n(.first_slot_heads>0)),
   head_sets_changed_of_48x_pairs:($pairs|map(.set_heads)|add),median_changed_heads:($pairs|map(.set_heads)|median),
   replaced_slots_by_layer:[range(6) as $l|$pairs|map(.replacement_by_layer[$l])|add],
   read_changed_both_correct:($pairs|n(.set_heads>0 and .both_correct)),
   own_rank_median:($g|map(.observation.own.rank)|median),space_rank_median:($g|map(.observation.space.rank)|median),
   own_winners:($g|n(.observation.winner==.probe.own)),space_winners:($g|n(.observation.winner==.observation.space.id)),
   strongest_other_winners:($g|n(.observation.strongest_other.id==.observation.winner)),
   wrong_cell:([$g[] as $side|$obs[($side.probe.id|tostring)].winner as $w|select(($observed[0].vocab_perm[$w]/64|floor)!=$side.observation.own.cell)]|length)}}] | from_entries
