def n(f): map(select(f)) | length;
def intake_identity: .role_trace|{scan_start,scan_end,recognition,signals,inferred};
def form_rows: .role_trace.lookup.placements|map(del(.status,.entry,.right,.wrong));
def actual($rows;$arm): $rows[$arm].passes[-1];
group_by(.id) |
if all(.[];length==7 and (map(.arm)|unique|length)==7) then . else error("arm census") end |
map(INDEX(.arm) as $rows |
  $rows["first-role"].passes[0] as $sample |
  $rows["first-stored"].passes[0] as $stored |
  $rows["first-neutral"].passes[0] as $neutral |
  $rows["source-finish"].passes[0] as $frozen |
  if all($rows|to_entries[]|select(.key!="source-finish")|.value.passes[];
      intake_identity==($sample|intake_identity)) and
     all($rows|to_entries[]|select(.key!="source-finish")|.value.passes[0];
      form_rows==($sample|form_rows)) and
     ($sample.role_trace.lookup.placements==$neutral.role_trace.lookup.placements) and
     ($sample.role_trace.lookup.state_lookup.forms==$stored.role_trace.lookup.state_lookup.forms) then
    {id:$rows["first-role"].id,
     stratum:$rows["first-role"].stratum,wording:$rows["first-role"].wording,desired:$rows["first-role"].desired,
     neutral_same_reply:($neutral.reply==$frozen.reply),
     neutral_same_later_physical_actions:([($neutral.receipt[1:]),$neutral.third_period,$neutral.source_finish]==
       [($frozen.receipt[1:]),$frozen.third_period,$frozen.source_finish]),
     first_pass_contrast:{
       inferred:[$sample.role_trace.inferred,$sample.lookup.winner_form,$sample.lookup.winner_token],
       stored:[$stored.role_trace.inferred,$stored.lookup.winner_form,$stored.lookup.winner_token],
       support:$stored.lookup.support
     },
     final_winners:{
       equalized:actual($rows;"first-role").lookup.winner_form,
       stored:actual($rows;"first-stored").lookup.winner_form
     }}
  else error("an arm changed intake or installed addresses on "+$rows["first-role"].id) end
) |
{rows:length,shared_intake_and_opening_addresses:length,
 neutral_same_reply:n(.neutral_same_reply), neutral_same_later_physical_actions:n(.neutral_same_later_physical_actions),
 stored_vs_equalized:(
   group_by([.stratum,.desired,.first_pass_contrast,.final_winners]) |
   map(length as $rows | .[0]|{stratum,desired,first_pass_contrast,final_winners,rows:$rows}))}
