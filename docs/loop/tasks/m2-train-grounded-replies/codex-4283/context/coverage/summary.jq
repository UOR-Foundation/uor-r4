def hits($i; $who): [.[] | select(.[$who].governor_support[$i] | length > 0)] | length;
def both_fit($indices; $field):
  [.[] | select(.[$field] as $equal | all($indices[]; $equal[.]))] | length;
def family_summary:
  {family:.[0].family, rows:length,
   governor_gaps:(map(.governor_gaps[])|unique),
   different_governor_id_sequences:([.[]|select(.governor_ids_differ)]|length),
   exact_v2_coordinate_replays:([.[]|select(.coordinate_replay)]|length),
   legacy_swapped_point_aliases:([.[]|select(.legacy_alias)]|length),
   alternate_swapped_point_aliases:([.[]|select(.alternate_alias)]|length),
   identical_selected_token_phase_multisets:{
     legacy:both_fit([0,1,2];"identical_id_phase"),
     alternate:both_fit([0,1,3];"identical_id_phase")},
   identical_packed_root_phase_multisets:{
     legacy:both_fit([0,1,2];"identical_roots_phase"),
     alternate:both_fit([0,1,3];"identical_roots_phase")},
   governor_sampled_rows_by_field:(
     . as $rows | ["near_left","near_right","legacy_across","signed_clause"] as $names |
     [range(4) as $i |
      {key:$names[$i], value:{owner:($rows|hits($i;"owner")), rival:($rows|hits($i;"rival"))}}] |
     from_entries)};
group_by(.family) | map(family_summary)
