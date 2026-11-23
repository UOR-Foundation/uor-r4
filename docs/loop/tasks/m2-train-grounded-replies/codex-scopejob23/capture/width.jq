def delta_summary:
  {min:min,max:max,unchanged:map(select(.==0))|length};
def widths($block;$treatment;$held):
  group_by(.[$block])
  | map(
      sort_by(if $treatment=="repeat_scope" then .scope_wording else .job_wording end)
      | if length==2 then . else error("invalid paired wording census") end
      | .[0] as $alternate | .[1] as $baseline
      | {family:$alternate.repeat_wording,
         alternate_width:($alternate[$treatment].ids|length),
         baseline_width:($baseline[$treatment].ids|length),
         constituent_delta:(($alternate[$treatment].ids|length)-($baseline[$treatment].ids|length)),
         prompt_delta:($alternate.prompt_width-$baseline.prompt_width),
         held_constituent_identical:([$alternate[$held].text,$alternate[$held].ids]==[$baseline[$held].text,$baseline[$held].ids]),
         held_start_delta:($alternate[$held].token_range[0]-$baseline[$held].token_range[0])}
    )
  | {pairs:length,held_constituent_identical_pairs:map(select(.held_constituent_identical))|length,
     constituent_delta:(map(.constituent_delta)|delta_summary),
     prompt_delta:(map(.prompt_delta)|delta_summary),
     held_start_delta:(map(.held_start_delta)|delta_summary),
     by_family:(group_by(.family)|map({family:.[0].family,pairs:length,
       alternate_width:(map(.alternate_width)|unique),baseline_width:(map(.baseline_width)|unique),
       constituent_delta:(map(.constituent_delta)|unique),prompt_delta:(map(.prompt_delta)|unique)}))};
($packet[0].rows|map({id,prompt_width:(.prompt|length)})|INDEX(.id)) as $prompts |
map(. + {prompt_width:$prompts[.id].prompt_width}) as $rows |
{
  scope:($rows|widths("scope_pair";"repeat_scope";"repeat_source")),
  job:($rows|widths("job_pair";"repeat_source";"repeat_scope")),
  location:($rows|group_by(.location_pair)
    | map(sort_by(.location) |
        if length==2 and (map(.location)==["early","late"]) then
          {prompt_delta:(.[1].prompt_width-.[0].prompt_width),
           action_start_delta:(.[1].repeat_instruction.token_range[0]-.[0].repeat_instruction.token_range[0]),
           action_width_delta:((.[1].repeat_instruction.ids|length)-(.[0].repeat_instruction.ids|length))}
        else error("invalid location pair") end)
    | {pairs:length,prompt_delta:(map(.prompt_delta)|delta_summary),
       action_start_delta:(map(.action_start_delta)|delta_summary),action_width_delta:(map(.action_width_delta)|delta_summary)})
}
