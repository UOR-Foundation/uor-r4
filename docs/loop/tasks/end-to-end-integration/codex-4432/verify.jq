# jq -ne --slurpfile selection selection.json -f verify.jq DEV_OR_HOLDOUT.jsonl [ANOTHER_SPLIT.jsonl]
# Validate each raw row before retaining compact records for matched-arm and block comparisons.
def ck($ok;$msg): if $ok then . else error($msg) end;
def integer: type=="number" and floor==.;
def uint: integer and .>=0;
def token: uint and .<=65535;
def flag: type=="boolean";
def bit: .==0 or .==1;
def xorbit($a;$b): if $a==$b then 0 else 1 end;
def ct(f): map(select(f))|length;
def sum(f): map(f)|add // 0;
def arms: ["stock","learned","wrong","exchanged","oracle_capture","oracle_all","instant","unprotected"];
def ident: [.pair,.template,.order,.assignment,.ask];
def isin($list): . as $x|$list|index($x)!=null;
def sparse($mem):
  ($mem|sort_by([-.[3],.[0]])|.[0:8]) as $top |
  [$top[][3]] as $z |
  ([range(1;($z|length)+1) as $k|select(32768+$k*$z[$k-1]>($z[:$k]|add))|$k]|max) as $k |
  ((($z[:$k]|add)-32768)/$k|floor) as $tau |
  [$top[]|{key:(.[0]|tostring),value:([.[3]-$tau,0]|max)}]|from_entries;
def form_text($s): $s|gsub("^\\s+|\\s+$";"")|sub("\\.$";"")|sub("\\s+$";"");
def count_gates($r):
  ($r.events|map(select(.[0]<($r.ids|length)))) as $events |
  ([$r.ends[]|.+1]) as $cues | ([$r.values[]|.-1]) as $emits |
  def hit_cue: .[0]|isin($cues);
  def hit_emit: .[0]|isin($emits);
  def protects($i):
    (($i>$r.ends[0]+1 and $i<$r.values[0]) or ($i>$r.ends[1]+1 and $i<$r.values[1]) or $i>$r.ends[2]+1);
  def capture_match: .[3]>=0 and .[3]==.[0]-1 and hit_cue;
  {prefix_steps:($events|length),
   capture_opportunities:3,raw_capture_hits:($events|ct(hit_cue and .[1]==1)),raw_capture_extra:($events|ct((hit_cue|not) and .[1]==1)),
   actual_capture_hits:($events|ct(capture_match)),actual_capture_extra:($events|ct(.[3]>=0 and (capture_match|not))),
   source_capture_hits:($events|ct(capture_match and .[3]!=$r.ends[2])),
   query_capture_hit:($events|any(capture_match and .[3]==$r.ends[2])),
   protection_votes:($events|ct(.[2]==1)),
   hold_opportunities:($events|ct(protects(.[0]))),hold_hits:($events|ct(protects(.[0]) and .[2]==1)),
   protect_on_capture_cue:($events|ct(hit_cue and .[2]==1)),
   overlap_protect_capture:($events|ct(hit_cue and .[1]==1 and .[2]==1)),
   write_opportunities:2,emit_hits:($events|ct(hit_emit and .[5]==1)),emit_extra:($events|ct((hit_emit|not) and .[5]==1)),
   retained_at_writes:([range(0;2) as $i|$events[]|select(.[0]==$r.values[$i]-1 and .[4]==$r.ends[$i])]|length),
   intended_entry_stamps:([range(0;2) as $i|$r.memory[]|select(.[0]==$r.values[$i] and .[6]==$r.ends[$i])]|length),
   query_retained:($events|any(.[0]==($r.ids|length)-1 and .[4]==$r.ends[2]))};
def valid_events($r):
  (.events|type=="array" and length>0) and
  (all(.events[]; length==6 and (.[0]|uint) and (.[1]|bit) and (.[2]|bit) and
       (.[3]|integer) and .[3]>=-1 and .[3]<=.[0] and
       (.[4]|integer) and .[4]>=-1 and .[4]<=.[0] and (.[5]|bit))) and
  ([.events[]|select(.[0]<($r.ids|length))|.[0]]==[range(0;($r.ids|length))]) and
  (if .arm=="learned" or .arm=="exchanged" or .arm=="unprotected" then
      all(.events[]; .[3]==-1 or .[3]==.[0]-1) else true end);
def valid_generation:
  . as $r |
  (.generated|type=="array" and length>0 and length<=8 and all(.[];token)) and
  (.eos_id|token) and (.bos_id|token and .!=$r.eos_id) and (.expected_id|token and .!=$r.eos_id and .!=$r.bos_id) and
  all(.generated[:-1][];. != $r.eos_id and . != $r.bos_id) and
  (.stop|isin(["eos","cap","bos"])) and
  ([.generated[]|select(.==$r.eos_id)]|length)==(if .stop=="eos" then 1 else 0 end) and
  (if .stop=="eos" then .generated[-1]==.eos_id
   elif .stop=="cap" then (.generated|length)==8 and .generated[-1]!=.bos_id else .generated[-1]==.bos_id end) and
  .strict==(.generated==[.expected_id,.eos_id]) and (.formatted|flag) and
  (.decoded_text|type=="string") and .formatted==(.stop=="eos" and form_text(.decoded_text)==.expected_word);
def nibble: if .>=97 then .-87 else .-48 end;
def hexword: type=="string" and test("^[0-9a-f]{16}$");
def h64($x;$y):
  ($x|explode|map(nibble)) as $a | ($y|explode|map(nibble)) as $b |
  reduce range(0;16) as $i (0; . + (reduce [1,2,4,8][] as $j (0;
     . + (if (($a[$i]/$j|floor)%2) == (($b[$i]/$j|floor)%2) then 0 else 1 end))));
def clamped: [2147483647,([-2147483648,.]|max)]|min;
def oracle: .arm=="oracle_capture" or .arm=="oracle_all";
def valid_actions($r):
  ($r|oracle) as $oracle |
  all(.events[]; . as [$t,$capture,$protect,$taken,$live,$pending] |
    ($r.events[$t-1][4]) as $prior |
    (if $oracle then ($r.ends|index($t-1)!=null)
     else ($capture==1 and ($protect==0 or $r.arm=="unprotected")) end) as $trigger |
    (if $t>0 and $trigger and $r.arm!="stock" and $r.arm!="instant" then
        (if $r.arm=="wrong" then $t else $t-1 end) else -1 end) as $want |
    $taken==$want and $live==(if $r.arm=="instant" then $t elif $want>=0 then $want
       elif $t==0 then -1 else $prior end) and
    ($pending!=1 or ($live>=0 and $r.arm!="stock")) and
    (if $r.arm=="oracle_all" then $pending==(if ($r.values|index($t+1)!=null) and $live>=0 then 1 else 0 end)
     else true end));
def valid_overlay($r):
  ($r.gain|isin([4096,16384,65536])) and (.write_codes|length)==(.memory|length) and
  (if .events[-1][4]<0 then .query_code==null else (.query_code|hexword) end) and
  all(range(0;(.memory|length)); . as $j|
    ($r.memory[$j]) as [$step,$token,$base,$z,$p,$copy,$origin] |
    ($r.events[$step-1]) as $prev | $r.write_codes[$j] as $k |
    $origin==(if $prev[5]==1 then $prev[4] else -1 end) and
    (if $origin>=0 then ($k|hexword) else $k==null end) and
    $z==(if $k!=null and $r.query_code!=null then
        ($base + $r.gain*(64-2*h64($r.query_code;$k))|clamped) else $base end));
def valid_cursor($r):
  # The native entry index is one less than the input step on these original, unreset prompts.
  ($r.memory|sort_by([-.[3],.[0]])|.[0:8]|map([.[0]-1,.[4]])) as $top |
  (if (.cursor|length)>0 then .cursor else .sparse end) as $votes |
  .sparse==$top and
  all(.cursor[];length==2 and (.[0]|uint and .<($r.memory|length)) and (.[1]|uint and .<=32768)) and
  all(range(0;($r.memory|length)); . as $j | $r.memory[$j][5]==([$votes[]|select(.[0]==$j)|.[1]]|add//0));
def compact:
  . as $r |
  ck((.pair|uint) and (.ask|isin([0,1])) and (.order|isin([0,1])) and (.assignment|isin([0,1]))
     and (.arm|isin(arms)) and (.ids|type=="array" and length>0 and all(.[];token))
     and (.names|type=="array" and length==2 and (unique|length)==2) and
     (.words|type=="array" and length==2 and (unique|length)==2)
     and (.ends|length==3 and .==sort and (unique|length)==3)
     and (.values|length==2) and all([.ends[],.values[]][];uint and .<($r.ids|length)) and
     .ends[0]<.values[0] and .values[0]<.ends[1] and .ends[1]<.values[1] and .values[1]<.ends[2] and
     (.target==xorbit(.ask;.order)) and .expected_word==.words[xorbit(.ask;.assignment)] and
     (.ids[.ends[0]]==.ids[.ends[1]] and .ids[.ends[1]]==.ids[.ends[2]]) and .expected_id==.ids[.values[.target]]; "prompt or occurrence identity at "+(ident|tostring)) |
  ck(valid_events($r); "latch provenance or missing prompt step at "+(ident|tostring)) |
  ck(valid_actions($r);"capture/protection/oracle control clock") |
  ck(valid_generation;"generation, EOS or strict scoring at "+(ident|tostring)) |
  ck((.copy_gate|uint and .<=32768) and (.memory|type=="array" and length>=2) and
     all(.memory[]; length==7 and (.[0]|uint and .<($r.ids|length)) and .[1]==$r.ids[.[0]] and
         (.[2]|integer) and (.[3]|integer) and (.[4]|uint) and (.[5]|uint) and
         (.[6]|integer) and .[6]>=-1 and .[6]<.[0]) and
     ([.memory[][0]]==[range(1;(.ids|length))]);"incomplete original visible memory or entry provenance") |
  ck(valid_overlay($r) and valid_cursor($r);"write-key lag, Hamming score or effective copy cursor") |
  sparse(.memory) as $p |
  ck(all(.memory[]; .[4]==($p[.[0]|tostring] // 0)) and
     (if .arm=="stock" then all(.memory[];.[2]==.[3]) else true end);"native top-k/sparse mass or stock scores") |
  (INDEX(.memory[];.[0]|tostring)) as $mi |
  ($mi[.values[.target]|tostring]) as $g | ($mi[.values[1-.target]|tostring]) as $o |
  (.memory | map(select(.[0]!=$g[0])) | map(.[3]) | max) as $rival |
  (count_gates(.)) as $gates |
  {split,pair,template,order,assignment,ask,arm,ids,names,words,ends,values,target,expected_id,expected_word,gain,
   event_origins:(.events|map([.[3],.[4],.[5]])),gate_votes:(.events|map([.[1],.[2]])),
   original_scores:(.memory|map(.[2])),
   pair_margin:($g[3]-$o[3]),full_margin:($g[3]-$rival),
   rank:(1+(.memory|ct(.[3]>$g[3] or (.[3]==$g[3] and .[0]<$g[0])))),
   source_mass:$g[4],copy_by_address:$g[5],copy_gate,
   first:(.generated[0]==.expected_id),strict,formatted,stop,empty_eos:(.generated==[.eos_id]),
   correct_word_before_eos:(.generated[0]==.expected_id and .stop=="eos"),gates:$gates};
def reciprocal(f): group_by([.pair,.template,.order,.assignment])|ct(length==2 and all(f));
def matched_articles(f): group_by([.pair,.template])|ct(length==8 and all(f));
def measure:
  {questions:length,articles:(map(.pair)|unique|length),contexts:(group_by([.pair,.template,.order,.assignment])|length),
   two_source_positive:ct(.pair_margin>0),two_source_reciprocal:reciprocal(.pair_margin>0),two_source_blocks:matched_articles(.pair_margin>0),
   unique_full:ct(.full_margin>0),full_ties:ct(.full_margin==0),full_reciprocal:reciprocal(.full_margin>0),full_blocks:matched_articles(.full_margin>0),
   source_positive_mass:ct(.source_mass>0),source_mass_reciprocal:reciprocal(.source_mass>0),
   positive_copy_vote:ct(.copy_by_address>0),active_copy_vote:ct(.copy_by_address>0 and .copy_gate>0),
   first_token:ct(.first),first_reciprocal:reciprocal(.first),first_blocks:matched_articles(.first),
   natural_eos:ct(.stop=="eos"),empty_eos:ct(.empty_eos),capped:ct(.stop=="cap"),bos:ct(.stop=="bos"),
   exact_answers:ct(.strict),exact_reciprocal:reciprocal(.strict),exact_blocks:matched_articles(.strict),
   formatted_answers:ct(.formatted),formatted_reciprocal:reciprocal(.formatted),formatted_blocks:matched_articles(.formatted)};
def gate_totals:
  map(.gates) |
  {prefix_steps:sum(.prefix_steps),capture_opportunities:sum(.capture_opportunities),
   raw_capture_hits:sum(.raw_capture_hits),raw_capture_misses:sum(.capture_opportunities-.raw_capture_hits),raw_capture_extra:sum(.raw_capture_extra),
   actual_capture_hits:sum(.actual_capture_hits),actual_capture_misses:sum(.capture_opportunities-.actual_capture_hits),actual_capture_extra:sum(.actual_capture_extra),
   source_capture_hits:sum(.source_capture_hits),source_capture_opportunities:(2*length),query_capture_hits:ct(.query_capture_hit),
   protect_votes:sum(.protection_votes),hold_opportunities:sum(.hold_opportunities),hold_hits:sum(.hold_hits),
   hold_misses:sum(.hold_opportunities-.hold_hits),protect_on_capture_cue:sum(.protect_on_capture_cue),
   overlapping_capture_protect_votes_at_cue:sum(.overlap_protect_capture),write_opportunities:sum(.write_opportunities),emit_hits:sum(.emit_hits),
   emit_misses:sum(.write_opportunities-.emit_hits),emit_extra:sum(.emit_extra),retained_at_writes:sum(.retained_at_writes),
   correct_stamped_entries:sum(.intended_entry_stamps),retained_at_query_end:ct(.query_retained)};
def scope_ids($s):
  if $s=="train" then [range(0;12)] elif $s=="dev" then [range(12;16)]
  elif $s=="holdout" then [range(16;24)] else error("unknown split "+$s) end;
def expected_cells($s):
  [scope_ids($s)[] as $p|range(0;4) as $f|range(0;2) as $o|range(0;2) as $a|
   range(0;2) as $q|arms[]|[$p,$f,$o,$a,$q,.]]|sort;
def matched_prompt:
  (map([.ids,.names,.words,.ends,.values,.target,.expected_id,.gain])|unique|length)==1 and
  (map(.gate_votes)|unique|length)==1 and (map(.original_scores)|unique|length)==1 and
  (map(select(.arm=="learned" or .arm=="exchanged")|.event_origins)|unique|length)==1;
def caseid($p;$f;$o;$a;$s): [$p,$f,$o,$a,$s]|@json;
def compare_cases($index):
  . as $r | $index[caseid(.pair;.template;.order;.assignment;1-.ask)] as $opp |
  $index[caseid(.pair;.template;1-.order;.assignment;.ask)] as $reverse |
  $index[caseid(.pair;.template;.order;1-.assignment;1-.ask)] as $swap |
  .expected_id!=$opp.expected_id and .expected_id==$reverse.expected_id and .expected_id==$swap.expected_id and
  .ids[:(.values[1]+1)]==$opp.ids[:(.values[1]+1)] and .ends==$reverse.ends and .ends==$opp.ends and
  .values==$opp.values and .ids!= $opp.ids and
  all([0,1][]; . as $i|$r.ids[$r.values[$i]]==$reverse.ids[$reverse.values[1-$i]]);
def assert_causal_prefix($rows):
  INDEX($rows[];[.pair,.template,.order,.assignment,.ask,.arm]|@json) as $idx |
  all($rows[]; . as $row |
    all([[1-.assignment,.ask],[.assignment,1-.ask]][]; . as [$assignment,$ask] |
      $idx[[$row.pair,$row.template,$row.order,$assignment,$ask,$row.arm]|@json] as $other |
      ([range(0;([($row.ids|length),($other.ids|length)]|min)) as $j | select($row.ids[$j]!=$other.ids[$j])|$j]|first) as $n |
      $n!=null and $row.gate_votes[:$n]==$other.gate_votes[:$n] and $row.event_origins[:$n]==$other.event_origins[:$n]));
def tables:
  {by_arm:(group_by(.arm)|map({arm:.[0].arm,outcomes:measure,gates:gate_totals})),
   by_form:(group_by([.arm,.template])|map({arm:.[0].arm,template:.[0].template,outcomes:measure,gates:gate_totals})),
   by_actor_pair_form:(group_by([.arm,.pair,.template])|map({arm:.[0].arm,pair:.[0].pair,template:.[0].template,outcomes:measure}))};
def verify_lock($l;$records):
  ($l.candidates|sort_by([-.reciprocal_full,-.reciprocal_pair,.gain])|first) as $choice |
  ([$records[]|select(.split=="dev" and .arm=="learned")]) as $dev |
  $l.train_rows==384 and $l.dev_rows==128 and
  ([$l.candidates[].gain]|sort)==[4096,16384,65536] and all($l.candidates[];
    .contexts==64 and (.reciprocal_full|uint) and (.reciprocal_pair|uint) and
    .reciprocal_full<=.reciprocal_pair and .reciprocal_pair<=.contexts) and
  ($l.sha256|type=="string" and test("^[0-9a-f]{64}$")) and
  $l.gain==$choice.gain and all($records[];.gain==$l.gain) and
  (if ($dev|length)==0 then true else
    ($dev|reciprocal(.full_margin>0))==$choice.reciprocal_full and
    ($dev|reciprocal(.pair_margin>0))==$choice.reciprocal_pair end);
def evaluate($s):
  ck(([.[]|ident+[.arm]]|sort)==expected_cells($s);"missing or duplicated question/arm in "+$s) |
  ck((group_by(ident)|all(matched_prompt));"matched-arm inputs, native observations, or exchanged trigger timing diverged") |
  ck(assert_causal_prefix(.);"later question/value changed prior gate history") |
  map(select(.arm=="stock")) as $fs |
  INDEX($fs[];ident|@json) as $idx |
  ck(all($fs[];compare_cases($idx));"actor/order/assignment exchange or shared factual prefix") |
  ck(($fs|map(.ids)|unique|length)==($fs|length) and
     ($fs|group_by(.pair)|all((map([.names,.words])|unique|length)==1)) and
     ([$fs[].names[]]|unique|length)==(2*(scope_ids($s)|length)) and
     ([$fs[].words[]]|unique|length)==(2*(scope_ids($s)|length)) and
     ([$fs[].expected_id]|unique|length)==(2*(scope_ids($s)|length));"roster identity or BPE value collision") |
  tables as $t | $t.by_arm as $arms |
  ($arms[]|select(.arm=="learned")|.outcomes) as $learned |
  ([$arms[]|select(.arm|isin(["stock","wrong","instant","exchanged"]))|.outcomes.full_reciprocal]|max) as $best_control |
  {split:$s,rows:length,prompts:($fs|length),pairs:(scope_ids($s)|length),gain:.[0].gain,
   decisions:(if $s=="holdout" then
     ([$t.by_form[]|select(.arm=="learned" and .outcomes.full_blocks>=6)|.template]) as $forms |
     {at_least_six_full_forms:$forms,learned_full_reciprocal:$learned.full_reciprocal,
      best_control_full_reciprocal:$best_control,exceeds_each_required_control:($learned.full_reciprocal>$best_control),
      transferable_capture:(($forms|length)>0 and $learned.full_reciprocal>$best_control),
      at_least_six_exact_answer_forms:[$t.by_form[]|select(.arm=="learned" and .outcomes.exact_blocks>=6)|.template]}
     else null end)}+$t;
[inputs | compact] as $r |
ck(($r|length)>0 and ($r|map(.gain)|unique|length)==1;"missing records or mixed gain") |
($r|map(select(.arm=="stock"))|group_by(.pair)|map(.[0])) as $article |
ck(([$article[].names[]]|length)==([$article[].names[]]|unique|length) and
   ([$article[].words[]]|length)==([$article[].words[]]|unique|length);
   "name or value shared across supplied splits") |
($ARGS.named.selection // []) as $locks |
ck(($locks|length)==1 and verify_lock($locks[0];$r);"missing or inconsistent DEV gain selection; supply --slurpfile selection selection.json") |
{lock:$locks[0],splits:($r|group_by(.split)|map(evaluate(.[0].split)))}
