def n(f): map(select(f))|length;
def hist(f): map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def stages($k):
  map(.[$k]) |
  {n:length,literal:n(.literal),physical:n(.physical),prefix:n(.prefix_ok),release:n(.auth_release),
   right:n(.boundary_right),offsets:hist(.at),action:hist([.boundary.word,.boundary.source]),
   first_wrong:hist(if .wrong==null then null else [.wrong.offset,.wrong.needed,.wrong.actual] end),
   phase:hist(.wrong.phase),first_bad_source:hist(if .source_miss==null then null else [.source_miss.offset,.source_miss.need,.source_miss.got] end),
   terminal:hist(.terminal),final_eos:n(.served_eos_at_target),
   fourth:{frame:n(.fourth.open_words),entry:n(.fourth.entry_source),second:n(.fourth.second_source),
     words_through_period:n(.fourth.all_words),reads_through_period:n(.fourth.all_source),release:n(.fourth.release),
     following_period:map(select(.fourth.open_words and .fourth.all_words))|hist([.fourth.after_period.word,.fourth.after_period.source])}};
{issued:length,reached:n(.reached),retried:n(.retries>0),attempts:(map(.attempts)|add),steps:(map(.steps)|add),
 literal:n(.returned.literal==true),physical:n(.returned.physical==true),
 groups:(group_by(.action)|map({action:.[0].action,n:length,reached:n(.reached),retried:n(.retries>0),steps:(map(.steps)|add),
   first:stages("first"),returned:stages("returned")})),
 pairs:(group_by(.pair)|map(sort_by(.action))|
   {n:length,complete:n(length==2 and map(.action)==["home","stop"]),
    released_both:n(length==2 and all(.[];.returned.auth_release==true)),
    flipped:n(length==2 and all(.[];.returned.auth_release and .returned.boundary!=null) and .[0].returned.boundary.id!=.[1].returned.boundary.id),
    right_both:n(length==2 and all(.[];.returned.boundary_right==true)),
    exact_both:n(length==2 and all(.[];.returned.physical==true)),
    first_flipped:n(length==2 and all(.[];.first.auth_release and .first.boundary!=null) and .[0].first.boundary.id!=.[1].first.boundary.id),
    first_exact_both:n(length==2 and all(.[];.first.physical==true))})}
