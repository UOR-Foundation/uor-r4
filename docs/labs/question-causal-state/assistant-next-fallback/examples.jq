def site:
  {index,site,expected,observed,expected_user_address,source,cause,
   copy_address:.ladder.copy_address,copy_token:.ladder.copy_token,
   original_assistant_in:.ladder.copy_is_original_assistant_in,
   output_order:.ladder.output_order,trust_order:.ladder.trust_order,
   output_token:(.ladder.rows // []|map(select(.output!=null))[0].output)};
INDEX($native[0][];.id) as $native |
map(select(.cohort=="recovered")) |
group_by(.pair) |
map({pair:.[0].pair,success:all(.[];.passes[-1].full_fallback_copy), rows:.}) |
[map(select(.success))[0], map(select(.success|not))[0]] |
map({pair,success,rows:[.rows[] | .id as $id |
  {id,intent,home_value,baseline_arrived:$native[$id].passes[-1].arrived,
   home_surface:.passes[-1].home_surface,sites:[.passes[-1].sites[]|site]}]})
