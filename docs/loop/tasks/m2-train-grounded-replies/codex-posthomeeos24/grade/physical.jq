# The independent scorer keeps the prompt address tape and per-attempt writer words.
# CursorStep raw suffix is [stock token, selected source or u32::MAX, emitted ID].
def need($ok;$message): if $ok then . else error($message) end;
def flip: if .=="stop" then "job" else "stop" end;
def packet($p;$ids;$tag):
  need(($p.rows|type)=="array" and ($p.rows|map(.id))==$ids; "row order/identity: "+$tag);
def n(f): map(select(f))|length;
def id_ok: (type=="number") and .==floor and .>=0 and .<=4294967295;
def endpoint($w;$role): [$w.sources[$role].start,$w.sources[$role].period];
def interval($w;$role;$from;$to;$opener):
  $w.sources[$role] as $s |
  need(($s.start|id_ok) and ($s.period|id_ok) and $s.start<=$s.period and
    $s.period<($w.prompt|length) and $s.punctuation=="." and $s.punctuation_token==16 and
    $w.prompt[$s.period]==16 and $s.ids==$w.prompt[$s.start:$s.period] and
    $w.expected[$from:$to+1]==($opener+$w.prompt[$s.start:$s.period+1]) and
    $w.copy[$from:$to+1]==([null,null,null]+[range($s.start;$s.period+1)]);
    "bad independent "+$role+" interval "+$w.id);

def reference($b;$spans;$first;$pending;$swapped):
  . as $w |
  need((.id|type)=="string" and (.pair|type)=="string" and
       (.pending=="stop" or .pending=="job") and (.reached|type)=="boolean";
       "invalid planned row "+.id) |
  if .reached then
    need($b.prompt==.prompt and (.prompt|length)>0 and
      ($first.pending=="home") and ($pending.pending==.pending) and ($swapped.pending==(.pending|flip)) and
      ($spans.job==endpoint($w;"job")) and ($spans.home==endpoint($w;"home")) and
      (endpoint($w;"third")==endpoint($w;"job")) and .sources.third.ids==.sources.job.ids and
      ($spans.job[1]<$spans.home[0] or $spans.home[1]<$spans.job[0]) and
      (.first_period|id_ok) and (.home_period|id_ok) and .first_period<.home_period and
      (.expected|all(.[];id_ok)) and (.expected|n(.==1))==1 and .expected[-1]==1 and
      (.expected|length)==(.copy|length) and .copy[-1]==null;
      "capture sidecars/gold/source identity "+.id) |
    interval($w;"job";0;.first_period;[2997,1541,435]) |
    interval($w;"home";.first_period+1;.home_period;[617,2097,315]) |
    if .pending=="job" then
      need((.third_period|id_ok) and .home_period<.third_period and .third_period==((.expected|length)-2);
           "invalid third period "+.id) |
      interval($w;"third";.home_period+1;.third_period;[2997,1541,435])
    else
      need(.third_period==null and .home_period==((.expected|length)-2);
           "invalid two-sentence reply schema "+.id)
    end
  else
    need($b==null and $spans==null and $first==null and $pending==null and $swapped==null;
         "unreached row has dispatch sidecars "+.id)
  end;

def address_token($w;$p;$i;$source):
  if $source<($w.prompt|length) then $w.prompt[$source]
  elif $source<($w.prompt|length)+$i then $p.reply[$source-($w.prompt|length)]
  else null end;
def verify_step($w;$p;$i;$s):
  $s.index==$i and ($s.emitted|id_ok) and $s.emitted==$p.reply[$i] and
  ($s.raw|type)=="array" and ($s.raw|length)==23 and all($s.raw[];id_ok) and
  ($s.proposal_raw|type)=="array" and ($s.proposal_raw|length)==23 and all($s.proposal_raw[];id_ok) and
  $s.emitted==$s.raw[-1] and
  (if $s.source==null then $s.raw[-2]==4294967295
   else ($s.source|id_ok) and $s.source==$s.raw[-2] and address_token($w;$p;$i;$s.source)==$s.emitted end);

def verify_pass($w;$p):
  need(($p.reply|type)=="array" and ($p.steps|type)=="array" and
       ($p.terminal=="eos" or $p.terminal=="cap" or $p.terminal=="exhausted") and
       ($p.reply|length)==($p.steps|length) and
       all($p.steps|to_entries[]; verify_step($w;$p;.key;.value)) and
       (($p.terminal=="eos")==
        (($p.reply|n(.==1))==1 and $p.reply[-1]==1 and ($p.steps[-1].action=="native_eos" or $p.steps[-1].action=="released") and
         $p.steps[-1].raw[0]==2 and $p.steps[-1].stock_token==1 and
         $p.steps[-1].source==null)) and
       ($p.terminal=="eos" or ($p.reply|n(.==1))==0);
       "incoherent emission or false EOS "+$w.id);

def exact_step($w;$p;$i):
  $p.reply[$i]==$w.expected[$i] and
  ($w.copy[$i]==null or $p.steps[$i].source==$w.copy[$i]);
def first_index($n;f): first(range(0;$n)|select(f)) // null;
def tok($id):
  if $id==null then null else {id:$id,word:($vocab[0][$id|tostring] // error("unknown token "+($id|tostring)) | gsub("Ġ";" ") | gsub("Ċ";"\n"))} end;
def phase($w;$i):
  if $i<3 then "job_opening"
  elif $i<=$w.first_period then (if $i==$w.first_period then "job_period" else "job_copy" end)
  elif $i<=$w.first_period+3 then "home_opening"
  elif $i<=$w.home_period then (if $i==$w.home_period then "home_period" else "home_copy" end)
  elif $w.pending=="stop" then (if $i==$w.home_period+1 then "eos_after_home" else "past_expected_eos" end)
  elif $i<=$w.home_period+3 then "third_opening"
  elif $i<=$w.third_period then (if $i==$w.third_period then "third_period" else "third_copy" end)
  elif $i==$w.third_period+1 then "eos_after_third"
  else "past_expected_eos" end;
def observation($w;$p;$i):
  {offset:$i,phase:phase($w;$i),actual:tok($p.reply[$i]),expected:tok($w.expected[$i]),
   actual_source:$p.steps[$i].source,expected_source:$w.copy[$i],
   action:$p.steps[$i].action,terminal:$p.terminal};
def stock_observation($w;$p;$i):
  {offset:$i,phase:phase($w;$i),actual:tok($p.reply[$i]),expected:tok($w.expected[$i]),
   expected_source:$w.copy[$i],terminal:$p.terminal};

def score($w;$p):
  ([$w.expected,$p.reply]|map(length)|max) as $n |
  first_index($n; . as $i | $w.expected[$i]!=$p.reply[$i]) as $token_diff |
  first_index($w.copy|length; . as $i | $w.copy[$i]!=null and $w.copy[$i]!=$p.steps[$i].source) as $source_diff |
  first_index($n; . as $i | exact_step($w;$p;$i)|not) as $diff |
  (all(range(0;$w.first_period+1); exact_step($w;$p;.))) as $job |
  ($job and all(range($w.first_period+1;$w.home_period+1); exact_step($w;$p;.))) as $home |
  ($home and $w.pending=="job" and all(range($w.home_period+1;$w.third_period+1); exact_step($w;$p;.))) as $third |
  ($p.terminal=="eos" and $p.reply[-1]==1) as $eos |
  {terminal:$p.terminal,steps:($p.steps|length),job_through_period:$job,home_through_period:$home,
   third_opener:($home and $p.reply[$w.home_period+1:$w.home_period+4]==[2997,1541,435]),
   third_through_period:$third,emitted_eos:$eos,eos_after_verified_home:($home and $eos and ($p.reply|length)==$w.home_period+2),
   eos_at_true_release:($eos and ($p.reply|length)==($w.expected|length) and
                         (($w.pending=="stop" and $home) or ($w.pending=="job" and $third))),
   eos_early:($eos and ($p.reply|length)<($w.expected|length)),
   eos_late:($eos and ($p.reply|length)>($w.expected|length)),eos_missing:($eos|not),
   literal_exact:($eos and $token_diff==null),exact:($eos and $diff==null),
   first_wrong:(if $diff!=null then observation($w;$p;$diff) else null end),
   first_wrong_token:(if $token_diff!=null then observation($w;$p;$token_diff) else null end),
   first_wrong_source:(if $source_diff!=null then observation($w;$p;$source_diff) else null end),
   after_home:(if $home then observation($w;$p;$w.home_period+1) else null end),
   eos_offset:(if $eos then ($p.reply|length)-1 else null end),
   reply:$p.reply,posts_home:$p.post_home_receipt};

def stock($w):
  {reply:$w.stock_reply,terminal:$w.stock_stop} as $p |
  first_index(([$w.expected,$p.reply]|map(length)|max); . as $i | $w.expected[$i]!=$p.reply[$i]) as $diff |
  {reply:$p.reply,terminal:$p.terminal,literal_exact:($p.terminal=="eos" and $diff==null),
   first_wrong_token:(if $diff==null then null else stock_observation($w;$p;$diff) end)};

def check_row($w;$r):
  need(($r.passes|type)=="array" and ($r.passes|length)<=2 and
       (if ($r.passes|length)==0 then $r.reply==[] and $r.terminal=="abstained"
        else ($r.reply==$r.passes[-1].reply and $r.terminal==$r.passes[-1].terminal and
              $r.passes[-1].discarded==false and all($r.passes[:-1][];.discarded==true)) end);
       "invalid attempt/retention schema "+$w.id) |
  reduce $r.passes[] as $p (.;
    verify_pass($w;$p)
  );

def per_arm($w;$x):
  [$x.passes[] | score($w;.)] as $passes |
  {role:$x.role,span:$x.span,attempts:($passes|length),retries:([($passes|length)-1,0]|max),
   steps:([$passes[].steps]|add//0),first:($passes[0]//null),
   returned:($passes[-1]//score($w;{reply:[],steps:[],terminal:$x.terminal})),
   per_attempt:$passes};
