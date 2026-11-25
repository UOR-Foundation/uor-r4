def needed($axis):
  if $axis=="admission" then if .admission=="take" then 1 else 0 end
  elif $axis=="role" then if .first=="home" then 0 else 2 end
  else (if .first=="home" then 0 else 2 end) + (if .completion=="stop" then 0 else 1 end)
  end;
def relation($pair):
  [$pair[].wanted] as $want |
  [$pair[].got] as $got |
  if $want==$got then "correct_flip"
  elif $want==($got|reverse) then "reversed_flip"
  elif $got[0]==$got[1] and $got[0]!=null then "same_choice"
  elif any($pair[];.distance|all(.==4294967295)) then "missing"
  else "tied" end;
def summarize($p):
  {pairs:($p|length),same_bag:([$p[]|select(.same_bag)]|length),
   modes:([$p[]|.modes|to_entries[]]|group_by(.key)|
      map({mode:.[0].key,identical_pair_vectors:([.[]|select(.value.same_vector)]|length),
           directions:(group_by(.value.relation)|map({key:.[0].value.relation,value:length})|from_entries)})),
   ordered_permuted_same_row_vectors:([$p[].entry_same_vectors[]|select(.)]|length),
   ordered_permuted_same_bag_pair_vectors:([$p[]|select(.same_bag and (.entry_same_vectors|length)==2 and (.entry_same_vectors|all))]|length),
   entry_directions:([$p[]|select(.axis!="ending")|[.modes.ordered.relation,.modes.permuted.relation]]|group_by(.)|map({ordered:.[0][0],permuted:.[0][1],pairs:length}))};
def mode_score($r;$axis;$mode;$pair_rank;$ending_rank):
  if $axis=="ending" then
    $ending_rank[$r.id][$mode] as $score |
    (if $r.first=="home" then 0 else 1 end) as $bank |
    {distance:$score.distance[$bank*2:($bank+1)*2],got:($score.target[$bank]|select(.!=4294967295)//null)}
  else
    (if $axis=="admission" then 0 else 1 end) as $bank |
    (["ordered","permuted","swapped"]|index($mode)) as $slot |
    $pair_rank[$r.id][$bank][$slot] | {distance:.distances,got:.selected.target}
  end;
def pairs($teacher;$axis;$key;$pair_rank;$ending_rank;$bags):
  $teacher|map(select(.[$key]!=null))|group_by(.[$key])|
  map(select(length==2) | . as $p |
    if $p[0].family!=$p[1].family or ($p|map(needed($axis))|unique|length)!=2 then
      error("non-opposing family pair")
    else . end |
    (if $axis=="ending" then ["unrestricted","end","start"] else ["ordered","permuted","swapped"] end) as $modes |
    {id:.[0][$key],family:.[0].family,axis:$axis,rows:map(.id),
     subtype:(if $axis=="admission" then first(.[]|select(.admission=="defer")|.kind) else $axis end),
     same_bag:($bags[$p[0].id]!=null and $bags[$p[0].id]==$bags[$p[1].id]),
     entry_same_vectors:(if $axis=="ending" then [] else
       [$p[]|mode_score(.;$axis;"ordered";$pair_rank;$ending_rank).distance ==
          mode_score(.;$axis;"permuted";$pair_rank;$ending_rank).distance] end),
     modes:($modes|map(. as $mode |
       ($p|map(. as $row |
         mode_score($row;$axis;$mode;$pair_rank;$ending_rank) + {wanted:needed($axis)})) as $arms |
       if any($arms[];.distance==null) then error("absent device ranks")
       else {key:$mode,value:{relation:relation($arms),same_vector:($arms[0].distance==$arms[1].distance), scores:$arms}} end
     )|from_entries)});
if ($ids|length)!=1 or ($pairs|length)!=1 or ($ids[0]|length)!=($pairs[0]|length) or ($ids[0]|length)!=($end|length) then
  error("rank and order counts mismatch")
else . end |
($ids[0]|map(if type=="object" then .id else . end)) as $order |
($order|to_entries|map({key:.value,value:$pairs[0][.key]})|from_entries) as $pair_rank |
($order|to_entries|map({key:.value,value:$end[.key]})|from_entries) as $ending_rank |
[$teacher[]|select($pair_rank[.id]!=null)] as $rows |
($bags[0]|if type=="object" then . else INDEX(.[];.id)|map_values(.prompt_ids|sort) end) as $word_bags |
(pairs($rows;"admission";"admission_pair";$pair_rank;$ending_rank;$word_bags) +
 pairs($rows;"role";"role_pair";$pair_rank;$ending_rank;$word_bags) +
 pairs($rows;"ending";"pair";$pair_rank;$ending_rank;$word_bags)) as $out |
{rows:($rows|length),
 aggregated:($out|group_by([.axis,.subtype])|map({axis:.[0].axis,subtype:.[0].subtype,
   all:summarize(.),same_bag:summarize(map(select(.same_bag)))})),
 examples:($out|map(select(.axis=="role" and .modes.ordered.relation=="reversed_flip" and .modes.permuted.relation=="correct_flip"))|group_by(.family)|map(.[0])),
 families:($out|group_by([.family,.axis,.subtype])|map({family:.[0].family,axis:.[0].axis,subtype:.[0].subtype,
   all:summarize(.),same_bag:summarize(map(select(.same_bag)))}))}
