# Each derived calibration row prepends one neutral sentence to the current user only.
# Shift source labels only after the insertion and verify all pre-existing tape tokens remain intact.
($old[0]|INDEX(.id)) as $prior |
[.[] as $b | $prior[$b.id] as $w | $b.prompt as $p | $w.current_user[0] as $lo |
 (($p|length)-($w.prompt|length)) as $shift |
 if $shift<0 or $p[:$lo]!=$w.prompt[:$lo] or [$p[$lo+$shift:][]]!=[$w.prompt[$lo:][]]
 then error("finite fixture changed historical tape outside its insertion") else . end |
 ($w|.prompt=$p|.current_user[1]+=$shift|.home|=with_entries(.value+=$shift)|
   .foil|=with_entries(.value+=$shift)|.copy_sources|=map(if .!=null and .>=$lo then .+$shift else . end)) as $shifted |
 [range($lo;$shifted.current_user[1])|select($p[.]==435)] as $rival |
 if ($rival|length)>1 or ($rival|length)==1 and $rival[0]>=$lo+$shift
 then error("ambiguous or misplaced calibration rival") else . end |
 $shifted+{opener:{job_at:($w.job[0]-2),is_at:($w.job[0]-1),neutral_is_at:$rival[0]}}]
