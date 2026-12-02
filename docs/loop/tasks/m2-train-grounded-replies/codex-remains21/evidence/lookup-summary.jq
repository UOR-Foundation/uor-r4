def hist: group_by(.)|map({key:(.[0]|tostring),value:length})|from_entries;
def count_lookups:
  map(.lookup | select(.!=null)) as $look |
  {lookups:($look|length), home_in_original:([$look[]|select(.home_present)]|length),
   consulted:([$look[].row_counts[]|.consulted]|add // 0),
   present:([$look[].row_counts[]|.present]|add // 0),
   outcomes:([$look[].outcome]|hist),
   next_tokens:([$look[].emitted]|hist),
   slots:([$look[].eligible_slots|to_entries[]]|group_by(.key)|
      map({key:.[0].key,value:(map(.value)|add)})|from_entries)};
. as $rows |
{total:length,changed_correct:([.[]|select(.correct_changed)]|length),
 changed_swapped:([.[]|select(.swapped_changed)]|length),
 changed_between_states:([.[]|select(.state_sensitive)]|length),
 arms:(reduce ["baseline","nothing","home"][] as $a ({};
    [$rows[]|.[$a][]] as $passes | .[$a]=
    {retained:([$passes[]|select(.discarded==false)]|count_lookups),
     discarded:([$passes[]|select(.discarded==true)]|count_lookups)}))}
