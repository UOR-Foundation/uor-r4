include "common";

def source_open($prompt;$i;$end):
  $i>0 and $i<$end and (protocol_boundary($prompt;$i)|not);
def derive_span($d;$pass;$policy):
  ($policy|IN("copy","both")) as $copy |
  ($policy|IN("release","both")) as $release |
  ($d.prompt|length)-5 as $end |
  ($d.home_entry_start) as $start |
  ($pass.steps|length) as $n |
  $pass.home_entry as $home |
  {policy:$policy,copy_enabled:$copy,release_enabled:$release,start:$start,
   turn_end:$end,events:[],period_index:null,period_source:null,release_index:null,
   release_pending_at_end:false,stop:"not_entered"} as $initial |
  if ($home.rebased|not) then $initial
  else
    (reduce range($home.index;$n) as $i ($initial+{stop:"matching",copy_active:$copy};
      if .stop!="matching" then .
      else
        ($start+$i-$home.index) as $source |
        $d.prompt[$source] as $token |
        $pass.steps[$i] as $s |
        if source_open($d.prompt;$source;$end)|not then .stop="source_boundary"
        else
          (if $i==$home.index then "entry"
           elif $s.stock_token==1 then "native_eos"
           elif (.copy_active|not) then "observed"
           elif $s.incoming_cursor!=$source-1 or $s.lookup_cursor!=$source-1 then "cursor_mismatch"
           else "native_next" end) as $action |
          ($s.emitted==$token) as $matched |
          require(if $action=="entry" then
                    $s.index==$home.index and $home.actual_source==$source and
                    $s.source==$source and $s.emitted==$token and .events==[]
                  elif $action=="native_next" then
                    $s.source==$source and $s.emitted==$token
                  else $s.source==$s.stock_source and $s.emitted==$s.stock_token end;
                  "observed/copy action does not match native source and emission") |
          .events += [{index:$i,expected_source:$source,expected_token:$token,
               actual_source:$s.source,actual_token:$s.emitted,matched:$matched,
               source_matches:($s.source==$source),copy_action:$action}] |
          (if $action=="cursor_mismatch" then .copy_active=false else . end) |
          if ($matched|not) then .stop=(if $s.emitted==1 then "native_eos" else "mismatch" end)
          elif $token==16 then .stop="complete"|.period_index=$i|.period_source=$source
          else . end
        end end)) |
    del(.copy_active) |
    if .stop=="matching" then .stop=$pass.terminal
    elif .stop=="complete" and $release then
      .period_index+1 as $i |
      if $i<$n or ($i==$n and $pass.terminal=="exhausted") then .release_index=$i
      else .release_pending_at_end=true end
    else . end
  end;
def check_span($d;$pass;$policy;$name):
  derive_span($d;$pass;$policy) as $span |
  require($d.prompt[-5:]==[35,560,652,714,28] and
        $pass.home_span==$span and
        ($pass.home_entry.rebased|not or
          ($pass.home_entry.eligible and $pass.home_entry.action=="rebased" and
           $pass.home_entry.requested_source==$d.home_entry_start and
           $pass.home_entry.replacement_cursor+1==$d.home_entry_start));
        "class-blind observer, source continuity or release flag differs \($name)") |
  if ($pass.home_entry.rebased|not) then .
  else
    (INDEX($span.events[];.index|tostring)) as $by_index |
    require(all(range($pass.home_entry.index+1;$pass.steps|length); . as $i |
      $pass.steps[$i] as $s |
      ($by_index[($i|tostring)].copy_action=="native_next" or $s.raw==$s.proposal_raw));
      "an emission changed after the guarded copy or release \($name)")
  end;
