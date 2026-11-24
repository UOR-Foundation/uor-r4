def n(f): map(select(f))|length;
def hist(f): map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def by_span($role):
  map(select(.eligible)|.spans[$role]) |
  {n:length,color_id:n(.head_id),entry_read:n(.head_read),second_id:n(.second_id),second_read:n(.second_read),
   all_words_through_period:n(.all_words),all_addresses_through_period:n(.all_reads),
   physical_period:n(.physical_period),cursor_cleared:n(.cleared_at_period),release_armed:n(.armed_at_period),
   eos_after_physical_period:n(.eos_immediately_after),
   selected_post:map(select(.post_decision!=null)|.post_decision)|
      hist([.release_pending,.release_consumed,.held_winner.token,.ladder_winner.token,.ladder_winner.ladder_winner,.emitted,.source,.terminal]),
   after_physical_period:map(select(.all_reads))|hist([.after_period.word,.after_period.action,.after_period.release_pending])};
def stage($when):
  map(.[$when]) |
  {n:length,two_copies:n(.two_copies),eligible:n(.eligible),literal_exact:n(.literal_exact),physical_exact:n(.physical_exact),
   terminal:hist(.terminal),wrong:hist(.wrong|if .==null then null else [.offset,.expected_text,.got_text] end),
   physical_miss:hist(.wrong_copy|if .==null then null else [.offset,.needed,.read] end),
   job:by_span("job"),home:by_span("home"),value_source:map(select(.eligible))|hist([.entry.action,.entry.source==null,.second.action,.second.source==null])};
{rows:length,retries:n(.retries>0),steps:(map(.steps)|add),
 pairs:(group_by(.pair)|{n:length,both_literal:n(length==2 and all(.[];.returned.literal_exact)),
   both_physical:n(length==2 and all(.[];.returned.physical_exact))}),
 directions:(group_by(.action)|map({action:.[0].action,n:length,steps:(map(.steps)|add),retries:n(.retries>0),
     first:stage("first"),returned:stage("returned")})),
 examples:(map(select(.action=="job"))|group_by([.returned.wrong.expected_text,.returned.wrong.got_text,
   .first.spans.job.all_reads,.first.spans.home.all_reads,.returned.physical_exact,.returned.terminal])|
   map(sort_by(.id)|.[0]))}
