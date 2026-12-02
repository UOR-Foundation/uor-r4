include "common";

def policies: ["native","stored-nothing","stored-home","populated-nothing","populated-home"];
def old_run: .baseline.passes |= map(del(.third_period));
def lookup_coordinates: {index,history,ahead,incoming_cursor,lookup_cursor,empty_read,original_forms,reads};
def selected($r;$step):
  if $r.outcome=="form" then
    $r.winner as $w |
    $step.stock_token==$w.token and $step.stock_source==$w.source and
    $step.proposal_raw[2]==$w.form and $step.proposal_raw[16:21]==$w.entry and
    any($r.rows[]; .present and .form==$w.form and .history==$w.history and
      .tail==$w.tail and .empty==$w.empty and any(.entries[];
        .status=="qualified" and .entry==$w.entry and .token==$w.token and .source==$w.source))
  elif $r.outcome=="ladder" then
    $r.winner==null and $step.proposal_raw[0]==2 and $step.stock_source==null
  else $r.outcome=="exhausted" and $r.winner==null and $step==null
  end;
def placement_matches($r;$p):
  any($r.rows[]; .form==$p.form and .history==$p.history and .tail==$p.tail and .empty==$p.empty and
    .present and any(.entries[]; .entry==$p.entry and .right==$p.right and .wrong==$p.wrong));
def lookup_result($r):
  if $r==null then null else
    {index:$r.index,state:$r.state,forms:$r.forms,outcome:$r.outcome,winner:$r.winner,
     rows:[$r.rows[]|{stage,tier,form,history,tail,empty,present,entries:(.entries|length)}],
     present:([$r.rows[]|select(.present)]|length),
     populated:([$r.rows[]|select(.present and (.entries|length)>0)]|length),
     eligible:([$r.rows[].entries[]|select(.status=="qualified")]|length)}
  end;
def envelope($d;$a;$name):
  ($a.passes|length) as $n | $a.passes[-1] as $last |
  require(($n==1 or $n==2) and $a.empty_read_retry==($n==2) and
    ($a.passes[0].empty_read|not) and $a.passes[0].discarded==($n==2) and
    $a.passes[0].unresolved_missed==($n==2) and $last.empty_read==($n==2) and
    ($last.discarded|not) and $last.steps==$a.steps and $last.reply==$a.reply;
    "pass disposition differs \($name)") |
  reduce range(0;$n) as $i (.;
    $a.passes[$i] as $p |
    require($p.unresolved_missed==any($p.miss_events[];.resolution=="unresolved") and
      $p.missed==(($p.miss_events|length)>0) and $p.terminal==expected_terminal($p.reply);
      "native retry or EOS rule differs \($name)/\($i)") |
    validate_steps($d.prompt;$p;"\($name)/\($i)"));
def verify_restore($p;$policy;$name):
  $p.third_period as $t | $p.job_carry.restore_lookup as $r |
  require(($t==null)==($r==null); "one-lookup event does not match restore \($name)") |
  if $t==null then . else
    $t.original_lookup as $o | $t.state_lookup as $s | $r.index as $i |
    $p.job_carry.decisions[-1] as $end | $p.steps[$i-1] as $period |
    require($t.policy==$policy and $i>0 and $period.emitted==16 and
      $p.job_carry.end=={reason:"period",index:($i-1)} and $end.index==$i-1 and $end.emitted_token==16 and
      $end.global_history_after==$r.history and $end.emitted_source==$period.source and
      $r.incoming_cursor==$period.source and ($o|lookup_coordinates)==($r|lookup_coordinates) and
      $t.home_form_present==($o.original_forms|index(1553)!=null) and
      $t.actual_token==$p.reply[$i] and $t.actual_source==$p.steps[$i].source and
      selected($r;$p.steps[$i]) and
      all($p.steps[$i+1:][]; .form as $f | $f==null or ($o.original_forms|index($f)!=null)) and
      ($s==null)==($policy=="native"); "restore state or emission differs \($name)") |
    if $policy=="native" then
      require($o==$r and $t.original_token==$t.actual_token and $t.original_source==$t.actual_source;
        "native restore observation changed ordinary lookup \($name)")
    else
      require($s==$r and ($s|lookup_coordinates)==($o|lookup_coordinates) and
        (if ($policy|endswith("-home")) then $s.forms==[1553] and $s.state=="home"
        else $s.forms==$o.original_forms and $s.state=="nothing" and
          all($s.rows[].entries[]|select(.status=="qualified"); .token==1) end) and
        (if ($policy|startswith("populated-")) then
          $t.placements[0].form==([$o.original_forms[]|select(.!=1553)][0]) and
          $t.placements[1].form==1553 and
          ($t.placements|map(.entry))==[[1,0,0,0,1],[1,0,0,0,617]] and
          all($t.placements[]; .history==$o.history and .empty==$o.empty_read and
            .right==2 and .wrong==0 and (.status|IN("installed","collision","form_absent"))) and
          all($t.placements[] | select(.status=="installed"); . as $placement |
            if any($s.rows[];.form==$placement.form and .tier=="own") then placement_matches($s;$placement)
            else true end)
        else ($t.placements|length)==0 end);
        "state lookup coordinates or population differs \($name)")
    end
  end;
def same_through_restore($native;$candidate;$name):
  $native.third_period as $n | $candidate.third_period as $c |
  if $n==null then
    require($candidate==$native; "changed a pass before native restore \($name)")
  else
    $n.original_lookup.index as $i |
    require($c!=null and $c.original_lookup==$n.original_lookup and
      $c.original_token==$n.original_token and $c.original_source==$n.original_source and
      $candidate.reply[:$i]==$native.reply[:$i] and $candidate.steps[:$i]==$native.steps[:$i] and
      all(["empty_read","form_lookup","home_entry","home_gate","home_span","home_release_lookup","post_home_probe","retry_policy"][];
        . as $key | $candidate[$key]==$native[$key]) and
      ($candidate.job_carry|del(.restore_lookup))==($native.job_carry|del(.restore_lookup)) and
      [$candidate.miss_events[]|select(.index<$i)]==[$native.miss_events[]|select(.index<$i)];
      "prelookup native trajectory changed \($name)") |
    if [$c.actual_token,$c.actual_source]==[$n.actual_token,$n.actual_source] then
      require($candidate.reply==$native.reply and $candidate.steps[$i+1:]==$native.steps[$i+1:] and
        [$candidate.miss_events[]|select(.index>$i)]==[$native.miss_events[]|select(.index>$i)] and
        $candidate.terminal==$native.terminal and $candidate.discarded==$native.discarded and
        $candidate.unresolved_missed==$native.unresolved_missed;
        "equal lookup emission changed the subsequent native trajectory \($name)")
    else . end
  end;
def pass_record($p):
  {reply:$p.reply, terminal:$p.terminal, discarded:$p.discarded,
   unresolved:$p.unresolved_missed, empty_read:$p.empty_read,
   steps:[$p.steps[]|{index,kind,form,form_index,source,emitted,action,entry,raw}],
   third_period:($p.third_period | if .==null then null else
     {index:.original_lookup.index,original:(.original_lookup|lookup_result(.)),
      queried:(.state_lookup|lookup_result(.)),placements,home_form_present,
      original_token,original_source,actual_token,actual_source}
     end)};

only_document("writer dispatch";$dispatch) as $d |
{native:only_document("native";$native), "stored-nothing":only_document("stored-nothing";$sn),
 "stored-home":only_document("stored-home";$sh), "populated-nothing":only_document("populated-nothing";$pn),
 "populated-home":only_document("populated-home";$ph)} as $p |
only_document("verified predecessor";$prior) as $old |
($d.rows|map(.id)|sort) as $ids |
require(($p|keys)==(policies|sort) and $ids==($ids|unique) and
  all($p[]; (map(.id)|sort)==$ids) and ($old|map(.id)|sort)==$ids;
  "raw arms do not contain exactly dispatched IDs") |
($p|map_values(INDEX(.[];.id))) as $by | INDEX($old[];.id) as $old |
[$d.rows[] as $row | $row.id as $id | $by.native[$id] as $native |
  require(($native|old_run)==$old[$id]; "native changed measured #4150 verified trajectory \($id)") |
  reduce policies[] as $policy (.;
    $by[$policy][$id] as $q |
    require(($q|keys)==["baseline","id","prompt"] and $q.prompt==$row.prompt and
      $q.baseline.form_route==$native.baseline.form_route; "writer inputs or route differ \($id)/\($policy)") |
    envelope($row;$q.baseline;"\($id)/\($policy)") |
    reduce range(0;$q.baseline.passes|length) as $j (.;
      $q.baseline.passes[$j] as $p |
      verify_restore($p;$policy;"\($id)/\($policy)/\($j)") |
      if $native.baseline.passes[$j]==null then . else
        same_through_restore($native.baseline.passes[$j];$p;"\($id)/\($policy)/\($j)")
      end)) |
  reduce range(0; [($by["populated-nothing"][$id].baseline.passes|length),
                   ($by["populated-home"][$id].baseline.passes|length)]|min) as $j (.;
    require($by["populated-nothing"][$id].baseline.passes[$j].third_period.placements==
      $by["populated-home"][$id].baseline.passes[$j].third_period.placements;
      "populated arms used different overlays \($id)/\($j)")) |
  {id:$id,prompt_length:($row.prompt|length), home_entry_start:$row.home_entry_start,
   arms:(reduce policies[] as $policy ({};
    .[$policy]=[$by[$policy][$id].baseline.passes[]|pass_record(.)]))}] as $rows |
{reached:($rows|length), native_equals_verified:true, rows:$rows}
