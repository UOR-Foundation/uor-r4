def n(f): map(select(f))|length;
def hist(f): map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def summarize($when):
  map(.[$when]) |
  {n:length,physical_exact:n(.exact),literal_exact:n(.literal_exact),two_copies:n(.two_copies),
   assistant_your:n(.fixed_opener),job:n(.job_token),assistant_job:n(.job_from_assistant),rival_job:n(.job_from_rival),
   native_is:n(.is_token),assistant_is:n(.is_from_assistant),rival_is:n(.is_from_rival),
   original_value_id:n(.original_value_token),original_entry:n(.original_entry),full_third:n(.full_third_copy),
   wrong:hist(.wrong | if .==null then null else [.offset,.expected_text,.got_text] end),
   terminal:hist(.terminal),actual_after_job:([.[]|select(.job_token)|if .is.id==null then null else .is.token end]|hist(.)),
   connector_reads:([.[]|select(.native_connector!=null)|.native_connector]|
      hist([.physical_word,.native_ahead,.native_next_token,.held_winner.token,.ladder_winner.token,.emitted,.terminal])),
   source_after_is:([.[]|select(.is_token)|[.value.token,.original_entry]]|hist(.))};
{rows:length,retries:n(.retries>0),steps:(map(.steps)|add),
 pairs:(group_by(.pair)|{planned:length,both_returned:n(length==2 and all(.[];.returned.exact))}),
 directions:(group_by(.action)|map({action:.[0].action,rows:length,retries:n(.retries>0),steps:(map(.steps)|add),
   first:summarize("first"),returned:summarize("returned")})),
 examples:(map(select(.action=="job"))|group_by([.first.wrong.expected,.first.wrong.got,.returned.wrong.expected,
   .returned.wrong.got,.first.is.action,.first.value.action,.first.exact,.returned.exact])|map(sort_by(.id)|.[0]))}
