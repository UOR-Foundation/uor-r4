# First observed cause of a missing intended actor stamp. Test conditions are descriptive.
def measure($r;$i):
  ($r.ends[$i]+1) as $t | $r.events[$t] as $cue |
  (if $i<2 then $r.values[$i]-1 else (($r.ids|length)-1) end) as $deadline |
  (if $cue[1]==0 then "capture_missed"
   elif $cue[2]==1 then "protection_veto"
   elif $r.events[$deadline][4]!=$r.ends[$i] then "later_overwrite"
   elif $i<2 and $r.events[$deadline][5]==0 then "write_not_emitted"
   else "available" end) as $cause |
  {role:$i,source_form:($r.template/2|floor),cause:$cause,
   overwriting_offsets:(if $cause=="later_overwrite" then
     [$r.events[]|select(.[0]>$t and .[0]<=$deadline and .[3]>=0)|.[0]-$t]
     else [] end)};
[inputs|select(.arm=="learned")|. as $r|range(0;3) as $i|measure($r;$i)] |
group_by([.role,.source_form])|map({role:.[0].role,source_form:.[0].source_form,
 opportunities:length,causes:(group_by(.cause)|map({cause:.[0].cause,count:length})),
 later_trigger_offsets:([.[]|.overwriting_offsets[]]|group_by(.)|map({tokens_after_capture:.[0],count:length}))})
