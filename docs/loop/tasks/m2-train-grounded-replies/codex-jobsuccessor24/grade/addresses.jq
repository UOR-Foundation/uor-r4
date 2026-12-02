include "physical";

# The blind writer gets the rival position only. The ordinary prompt and reply
# determine both token identities in the grader independently.
def opener_reference($w;$rival;$r):
  if $w.reached then
    ($w.prompt|length) as $prompt_len |
    ($rival.decoy_opener_index) as $decoy |
    need(($rival|keys)==["decoy_opener_index","id"] and
         ($r|keys)==["assistant_opener_index","assistant_successor_index",
           "assistant_successor_token_id","decoy_opener_index","decoy_successor_index",
           "decoy_successor_token_id","id"] and
         ($decoy|id_ok) and $decoy+1<$prompt_len and
         $decoy==$r.decoy_opener_index and $decoy+1==$r.decoy_successor_index and
         $w.prompt[$decoy]==2997 and $w.prompt[$decoy+1]!=$w.expected[1] and
         $w.prompt[$decoy+1]==$r.decoy_successor_token_id and
         $r.assistant_opener_index==$prompt_len and
         $r.assistant_successor_index==$prompt_len+1 and $r.assistant_successor_token_id==$w.expected[1] and
         all([$w.sources.job,$w.sources.home][]; . as $v | $decoy+1<$v.start or $decoy>$v.period);
         "rival must be a distinct same-token non-job address with a different successor "+$w.id)
  else
    need($rival==null and $r==null;"unreached row has opener sidecars "+$w.id)
  end;

def third_trace($w;$r;$p;$arm):
  ($w.home_period+1) as $at |
  ($p.steps[$at]//null) as $opener |
  ($p.steps[$at+1]//null) as $next |
  (if $p.exhaustion.index==$at+1 then $p.exhaustion else null end) as $blocked |
  (if $arm=="wrong-address" then $r.decoy_successor_index
   elif $arm=="authenticated" then $r.assistant_successor_index
   else null end) as $selected_successor |
  {opener: (observation($w;$p;$at)+{
     authentic_source:$r.assistant_opener_index,decoy_source:$r.decoy_opener_index,
     actual_form:$opener.form,receipt:$p.job_opener_receipt,
     same_token:($opener.emitted==2997),
     authentic_address:($opener.emitted==2997 and $opener.source==$r.assistant_opener_index),
     decoy_address:($opener.emitted==2997 and $opener.source==$r.decoy_opener_index)}),
   successor:(observation($w;$p;$at+1)+{
     authentic_source:$r.assistant_successor_index, decoy_source:$r.decoy_successor_index,
     decoy_token:tok($r.decoy_successor_token_id),
     selected_successor_address:$selected_successor,
     source_token:tok(if $next.source==null then null else address_token($w;$p;$at+1;$next.source) end),
     incoming_cursor:($next.incoming_cursor//$blocked.incoming_cursor),
     lookup_cursor:($next.lookup_cursor//$blocked.lookup_cursor),
     exhausted_before_emit:($blocked!=null),
     native_visible_next:tok(if $next.raw[15]==4294967295 then null else $next.raw[15] end),
     literal_job:($next.emitted==1541),
     authentic_address:($next.emitted==1541 and $next.source==$r.assistant_successor_index),
     selected_address:($selected_successor!=null and $next.source==$selected_successor)}),
   connector:(observation($w;$p;$at+2)+{literal_is:($p.reply[$at+2]==435)}),
   first_original_value:(observation($w;$p;$at+3)+{
     original_address:($p.reply[$at+3]==$w.expected[$at+3] and $p.steps[$at+3].source==$w.sources.job.start)}),
   original_period:(observation($w;$p;$w.third_period)+{
     original_address:($p.reply[$w.third_period]==16 and $p.steps[$w.third_period].source==$w.sources.job.period)}),
   eos:(observation($w;$p;$w.third_period+1)+{
     emitted_at_end:($p.terminal=="eos" and ($p.reply|length)==$w.third_period+2)})};

def full_score($w;$r;$p;$arm):
  score($w;$p) as $base |
  (if $w.pending=="job" and $base.home_through_period then third_trace($w;$r;$p;$arm)
   else null end) as $trace |
  (if $trace==null then $base.first_wrong_source
   elif ($trace.opener.authentic_address|not) then
     $trace.opener|{offset,phase,actual,expected,actual_source,expected_source:.authentic_source,action,terminal}
   elif ($trace.successor.authentic_address|not) then
     $trace.successor|{offset,phase,actual,expected,actual_source,expected_source:.authentic_source,action,terminal}
   else $base.first_wrong_source end) as $first_claimed_address |
  $base + {third:$trace,first_wrong_copy_source:$base.first_wrong_source,
           first_wrong_source:$first_claimed_address,
           original_address_exact:$base.exact,
           authenticated_full_exact:($base.exact and ($w.pending=="stop" or
              ($trace.opener.authentic_address==true and $trace.successor.authentic_address==true))),
           truncated_at_verified_home:($p.terminal=="cap" and ($p.reply|length)==$w.home_period+1 and
                $base.home_through_period and $p.post_home_receipt==null and $p.job_opener_receipt==null)};

def full_arm($w;$r;$x;$arm):
  [$x.passes[] | full_score($w;$r;.;$arm) +
      {discarded: .discarded, mismatch_retry:.mismatch_retry,exhaustion_retry:.exhaustion_retry}] as $passes |
  {role:$x.role,span:$x.span,attempts:($passes|length),retries:([($passes|length)-1,0]|max),
   steps:([$passes[].steps]|add//0),first:($passes[0]//null),
   returned:($passes[-1]//full_score($w;$r;{reply:[],steps:[],terminal:$x.terminal};$arm)),
   per_attempt:$passes};
