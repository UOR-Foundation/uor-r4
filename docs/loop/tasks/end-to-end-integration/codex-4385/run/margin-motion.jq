# Evidence-only transform of already graded pair records, one row per question pair and arm.
def count_if(f): map(select(f))|length;
def checked_distance:
  if type=="number" and .==floor and .>=0 and .<1125899906842624 then .
  else error("distance is outside the exact signed arithmetic range") end;
def margin: (.partner.distance|checked_distance)-(.own.distance|checked_distance);
def motion:
  if (.sides|length)!=2 or .sides[0].own_prefix_index!=.sides[1].partner_prefix_index or
     .sides[1].own_prefix_index!=.sides[0].partner_prefix_index or
     .sides[0].own_prefix_index==.sides[1].own_prefix_index then error("not a same-passage exchange") else . end
  | (.sides[0]|margin) as $a | (.sides[1]|margin) as $b
  | if (([ $a, $b ] | all(.>0)) != (.strict_two_site=="both_own")) then error("strict swap disagrees") else . end
  | {arm,pair_id,matched:.in_matched_schedule,motion:($a+$b),strict_own:($a>0 and $b>0),static:(($a>0 and $b<0) or ($a<0 and $b>0))};
def report:
  {pairs:length, toward:count_if(.motion>0), away:count_if(.motion<0), unchanged:count_if(.motion==0),
   toward_but_fixed_at_one_answer:count_if(.motion>0 and .static),strict_both_own:count_if(.strict_own)};
if (map(.arm)|unique)!=["aligned","exchanged","frozen","partner_aligned","partner_exchanged"] then error("missing or extra fitted arms") else . end
| map(motion) | group_by(.arm) | map(
  if (map(.pair_id)|unique|length)!=371 or length!=371 or count_if(.matched)!=123
  then error("incomplete pair roster") else . end
  | {key:.[0].arm,value:{all:report,matched_training:(map(select(.matched))|report),
      outside_matching:(map(select(.matched|not))|report)}}) | from_entries
