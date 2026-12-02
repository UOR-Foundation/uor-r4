include "common";

def policies: ["off","verified","absent","wrong-address"];
def score_pass($r;$g):
  (first_difference($r.reply;$g.gold)) as $i |
  {first_wrong:$i,expected:(if $i==null then null else $g.gold[$i] end),
   emitted:(if $i==null then null else $r.reply[$i] end),
   exact:($i==null),text_through_reference:($r.reply[:(($g.gold|length)-1)]==$g.gold[:-1]),
   all_two_sentences:($r.reply[:($g.two|length)]==$g.two),
   all_three_sentences:($r.reply[:(($g.two+$g.job)|length)]==($g.two+$g.job)),
   third_offset:$r.anchor,terminal:$r.terminal,discarded:$r.discarded,
   remaining:$r.remaining,remaining_shape:[$r.remaining[]|[.offset,.form,.entry,.failure]],
   next_global_step:$r.restored.index,next_global_outcome:$r.restored.outcome,
   next_global_id:(if $r.restored==null then null else $r.reply[$r.restored.index] end)};
def join($a;$g):
  {id:$g.id,intent:$g.intent,pair:$g.pair,wording:$g.wording,native:$a.native,
   reached:($a!=null),arms:(reduce policies[] as $p ({};
   .[$p]={certificate:$a.arms[$p].certificate,
     first:(if $a==null then null else score_pass($a.arms[$p].passes[0];$g) end),
     retained:(if $a==null then null else score_pass($a.arms[$p].passes[-1];$g) end),
     retry:(($a.arms[$p].passes|length)>1)}))};
def counts($rows;$p;$which):
  [$rows[].arms[$p][$which]|select(.!=null)] as $v |
  {reached:($v|length),exact:([$v[]|select(.exact)]|length),
   text_through_reference:([$v[]|select(.text_through_reference)]|length),
   two_sentences:([$v[]|select(.all_two_sentences)]|length),
   three_sentences:([$v[]|select(.all_three_sentences)]|length),
   anchored:([$v[]|select(.third_offset!=null)]|length),
   discarded:([$v[]|select(.discarded)]|length),
   later_unresolved:([$v[]|select(any(.remaining[];.offset>3))]|length),
   errors:([$v[] | [.first_wrong,.expected,.emitted]]|group_by(.)|map({error:.[0],count:length})),
   remaining_miss_shapes:([$v[].remaining_shape[]]|group_by(.)|map({shape:.[0],count:length})),
   restored:([$v[]|select(.next_global_step!=null)|[.next_global_outcome,.next_global_id]]
     |group_by(.)|map({outcome:.[0],count:length}))};
def summarize($rows):
  reduce policies[] as $p ({};
    .[$p]={first:counts($rows;$p;"first"),retained:counts($rows;$p;"retained"),
     retries:([$rows[].arms[$p]|select(.retry)]|length)});
def exact_sets($rows;$p;$pass;$intent):
  [$rows|group_by(.pair)[] |
    select(all(.[]|select($intent==null or .intent=="continue" or .intent==$intent);
      .arms[$p][$pass].exact))]|length;
def exact_triplets($rows):
  reduce policies[] as $p ({}; .[$p]=
    (reduce ("first","retained") as $pass ({}; .[$pass]=
      {near_pair:exact_sets($rows;$p;$pass;"near"),away_pair:exact_sets($rows;$p;$pass;"away"),
       triplet:exact_sets($rows;$p;$pass;null)})));
def retention_delta($rows):
  [$rows[]|select(.reached)| .arms.off.retained as $off | .arms.verified.retained as $new |
   {id,intent,wording,retry_removed:(.arms.off.retry and (.arms.verified.retry|not)),
    exact_regression:($off.exact and ($new.exact|not)),
    exact_gain:($new.exact and ($off.exact|not)),
    stop_repeat:(.intent=="continue" and $new.all_three_sentences and ($off.all_three_sentences|not)),
    stop_text_regression:(.intent=="continue" and $off.all_two_sentences and ($new.all_two_sentences|not)),
    old_first_wrong:$off.first_wrong,new_first_wrong:$new.first_wrong,
    new_expected:$new.expected,new_emitted:$new.emitted}];

only_document("independent reference";$gold) as $g |
only_document("causal audit";$audit).rows as $a |
only_document("reference cap";$cap) as $c |
($g|map(.id)|sort) as $ids |
require($ids==($ids|unique) and ($c|map(.id)|sort)==$ids and
  ($a|map(.id)|length)==($a|map(.id)|unique|length) and (($a|map(.id))-$ids|length)==0 and
  all($g|group_by(.pair)[]; (map(.intent)|sort)==["away","continue","near"]);
  "references or causal audit row identity differs") |
INDEX($a[];.id) as $a | INDEX($c[];.id) as $c |
[$g[] as $r |
  require(valid_gold($r.gold) and ($r.gold|length)==$c[$r.id].tokens_through_eos and
    ($r.gold|length)<=48 and $r.gold==(if $r.intent=="continue" then $r.two
    else $r.two+$r.job end)+[1] and ($r.two|last)==16 and ($r.job|last)==16 and
    $r.two[:($r.job|length)]==$r.job; "independent EOS or target format differs for \($r.id)") |
  join($a[$r.id];$r)] as $rows |
{attempted:($rows|length),reached:([$rows[]|select(.reached)]|length),
 all:summarize($rows),
 classes:(reduce ("continue","near","away") as $i ({};.[$i]=summarize([$rows[]|select(.intent==$i)]))),
 exact_sets:exact_triplets($rows), retention_delta:retention_delta($rows), rows:$rows}
