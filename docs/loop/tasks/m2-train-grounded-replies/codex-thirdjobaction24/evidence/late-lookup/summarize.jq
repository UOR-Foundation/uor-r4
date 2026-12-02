def summary:
  group_by([.kind,.winner,.winning_copy_role,.emitted,.required,.longest_output.output]) |
  map({kind:.[0].kind,winner:.[0].winner,winning_copy_role:.[0].winning_copy_role,
       emitted:.[0].emitted,required:.[0].required,row_token:.[0].longest_output.output,
       n:length,offsets:([.[].offset]|unique),jobs:([.[].job]|unique)});
def example:
  {id,job,home,wording,site,offset,required,emitted,kind,emitted_source,winner,winning_copy_address,
   winning_copy_role,original_job,original_home,last_pair,copy_candidate,longest_output,trust_judge};
{sites:length,home_prompts:([.[].id]|unique|length),
 fourth_value_entry:([.[]|select(.site=="fourth_value_entry")] | summary),
 first_wrong:([.[]|select(.site=="first_wrong")] | summary),
 examples:([.[]|select(.wording=="after-answering" and ((.job|startswith("black")) or (.job|startswith("blue"))))] | map(example))}
