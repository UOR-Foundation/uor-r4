# Run with jq -es -f verify.jq observations.jsonl
def check($ok; $message): if $ok then . else error($message) end;
def uint: type == "number" and . >= 0 and floor == .;
def inrange($n): uint and . < $n;
def digest: type == "string" and test("^[0-9a-f]{64}$");
def key64: type == "string" and test("^[0-9a-f]{16}$");
def arms: ["constant","direct","direct_exchanged","frozen","tapped","tapped_exchanged"];
def nums: .id | split("-") | map(tonumber);
def ident: .split + "/" + .id;
def readid: ident + "/" + .encoder;
def score_sign: if . > 0 then 1 elif . < 0 then -1 else 0 end;
def ct(f): map(select(f)) | length;
def sum(f): map(f) | add // 0;
def asnum: if . >= 97 then .-87 else .-48 end;
def nibble_distance($a;$b):
  reduce [1,2,4,8][] as $bit (0;
      . + (if (($a/$bit|floor)%2) == (($b/$bit|floor)%2) then 0 else 1 end));
def hamming($a;$b):
  ($a | explode | map(asnum)) as $x | ($b | explode | map(asnum)) as $y |
  reduce range(0;16) as $i (0; . + nibble_distance($x[$i];$y[$i]));
def field($side;$c): $c.token_ids[$c.value_steps[$side]];
def valid_read($r;$c;$side;$vocab):
  ($c.value_steps[$side]) as $g | ($r.q | key64) and ($r.gold_key | key64)
  and ($r.partner_key | key64) and ($r.keys_sha | digest)
  and ($r.gold_sim == 64-hamming($r.q;$r.gold_key))
  and ($r.partner_sim == 64-hamming($r.q;$r.partner_key))
  and ($r.pair_margin == $r.gold_sim-$r.partner_sim)
  and ($r.full_margin | type == "number" and floor == .)
  and ($r.gold_sim-$r.full_margin | inrange(65))
  and ($r.full_margin <= $r.pair_margin)
  and (if $r.best_step == $c.value_steps[1-$side] then $r.full_margin==$r.pair_margin else true end)
  and ($r.gold_step == $g) and ($r.gold_id == field($side;$c))
  and ($r.best_step | inrange($c.prompt_tokens) and . > 0)
  and ($r.visible | uint and . >= 2 and . <= $c.prompt_tokens)
  and ($r.entry_ties | uint and . > 0 and . <= $r.visible)
  and (if $r.full_margin > 0 then $r.best_step == $g and $r.entry_ties == 1
       elif $r.full_margin == 0 then $r.entry_ties >= 2 else $r.best_step != $g end)
  and ($r.decoded | inrange($vocab)) and ($r.ordinary_first_id | inrange($vocab))
  and ($r.decode_ties | uint and . >= 1 and . <= $vocab)
  and ($r.unique_decode == ($r.decoded == $r.gold_id and $r.decode_ties == 1));
def ids($pairs;$forms):
  [range(0;$pairs) as $p | range(0;$forms) as $f | range(0;2) as $w |
   range(0;2) as $r | range(0;2) as $s | [$p,$f,$w,$r,$s] | join("-")] | sort;
def assert_union($records;$keys;$label):
  check(($records|sort) == ($keys|sort); "Missing, duplicated or unknown " + $label);
def words($s): $s|split(" ");
def trainnames: words("Amelia Walter Jacob Lucy Oscar Zoe Henry Violet Clara Isaac Naomi Simon Emma Oliver Miles Alice Dylan Helen Leah Peter Nora Felix Ruby Caleb Louis Rachel Aaron Molly Lucas Stella Samuel Rose");
def devnames: words("Sophie Evan Grace Colin Tessa Victor Iris Nolan Piper Hugo April Owen Julia Marcus Flora Axel Laura Gavin Fiona Jesse Penny Mason Hazel Adrian");
def ranges($c):
  ($c|nums) as [$p,$f,$w,$r,$s] |
  ($c.names|type=="array" and length==2 and (unique|length)==2)
  and ($c.prefix|digest) and ($c.prompt_tokens == ($c.token_ids|length))
  and ($c.token_ids[:4] == [0,55,2728,28])
  and ($c.value_steps|type=="array" and length==2)
  and ($c.actor_steps|type=="array" and length==2)
  and ([$c.actor_steps[], $c.value_steps[], $c.cue]|all(inrange($c.prompt_tokens)))
  and ($c.actor_steps[$r] >= 4 and $c.actor_steps[$r] < $c.value_steps[$r])
  and ($c.value_steps[$r] < $c.actor_steps[1-$r] and $c.actor_steps[1-$r] < $c.value_steps[1-$r])
  and ($c.value_steps[1-$r] < $c.cue) and (field(0;$c) != field(1;$c));
def annotated($rows;$ix):
  [$rows[] as $row | ($ix[$row|ident]) as $c | ($row|nums) as [$p,$f,$w,$o,$side] |
   $row.read as $r | ["true","exchanged"][] as $orientation |
   ($orientation=="true") as $true | (if $true then $side else 1-$side end) as $target |
   {split:$row.split,encoder:$row.encoder,pair:$p,form:$f,assignment:$w,order:$o,side:$side,orientation:$orientation,
    margin:(if $true then $r.pair_margin else -$r.pair_margin end),
    similarity:(if $true then $r.gold_sim else $r.partner_sim end),
    exact:($r.q == (if $true then $r.gold_key else $r.partner_key end)),
    unique_entry:($r.best_step==$c.value_steps[$target] and $r.entry_ties==1),
    unique_decode:($r.decoded==field($target;$c) and $r.decode_ties==1)}];
def table:
  group_by([.split,.form,.encoder,.orientation]) | map(
    .[0] as $first | group_by(.pair) as $blocks | group_by([.pair,.assignment,.order]) as $pairs |
    {split:$first.split,form:$first.form,encoder:$first.encoder,orientation:$first.orientation,
     rows:length,positive:ct(.margin>0),tie:ct(.margin==0),negative:ct(.margin<0),
     mean_pair_margin:(sum(.margin)/length),min_pair_margin:(map(.margin)|min),max_pair_margin:(map(.margin)|max),
     mean_key_distance:(64-sum(.similarity)/length),
     exact_keys:ct(.exact),selective_exact_keys:ct(.exact and .margin>0),
     reciprocal_contexts:($pairs|ct(length==2 and all(.margin>0))),contexts:($pairs|length),
     unique_all_entries:ct(.unique_entry),unique_vocab_decode:ct(.unique_decode),
     blocks:($blocks|length),
     all_eight_positive:($blocks|ct(length==8 and all(.margin>0))),
     all_eight_exact:($blocks|ct(length==8 and all(.exact))),
     all_eight_unique_entry:($blocks|ct(length==8 and all(.unique_entry))),
     all_eight_unique_decode:($blocks|ct(length==8 and all(.unique_decode))),
     per_pair:[$blocks[]|{pair:.[0].pair,positive:ct(.margin>0),exact:ct(.exact),
                         unique_entry:ct(.unique_entry),unique_decode:ct(.unique_decode)}]});
def signs(old;new):
  map({before:(old|score_sign),after:(new|score_sign)}) | group_by([.before,.after]) |
  map({before:.[0].before,after:.[0].after,count:length});
def intervention_table:
  group_by([.encoder,.boundary,.donor])|map(.[0] as $f |
    {encoder:$f.encoder,boundary:$f.boundary,donor:$f.donor,rows:length,
     isolated_signs:signs(.isolated_before;.isolated_after),
     whole_signs:signs(.isolated_before;.whole_replay.pair_margin),
     isolated_strict_flips:ct(.isolated_before*.isolated_after < 0),
     whole_strict_flips:ct(.isolated_before*.whole_replay.pair_margin < 0),
     changed_keys:ct(.changed_key_bits>0),mean_bits:(sum(.changed_key_bits)/length),
     mean_raw_l1:(sum(.raw_l1)/length),patched_unique_entry:ct(.whole_replay.full_margin>0),
     patched_unique_decode:ct(.whole_replay.unique_decode)});
def casekey($split;$p;$f;$w;$o;$s): $split+"/"+([$p,$f,$w,$o,$s]|join("-"));
def donor_types: ["same_actor_same_position","same_actor_other_position",
                  "other_actor_same_position","other_actor_other_position"];
def name_len($c): ($c|nums)[3] as $first | $c.actor_steps[$first]-3;
def actor_bits($c;$side):
  name_len($c) as $len | $c.actor_steps[$side] as $last |
  $c.token_ids[$last+1-$len:$last+1];
def valid_donor($t;$c;$r;$v):
  ($c|nums) as [$p,$f,$w,$o,$side] |
  ($t.donor|startswith("same_actor")) as $same_actor |
  ($t.donor|endswith("same_position")) as $same_position |
  (if $o == $side then 0 else 1 end) as $pos |
  (if $t.boundary == "write" then $r.q else $t.whole_replay.q end) as $iq |
  (if $t.boundary == "write" then $t.whole_replay.gold_key else $r.gold_key end) as $ik |
  ($t.donor_name == $c.names[if $same_actor then $side else 1-$side end])
  and ($t.recipient_position==$pos)
  and ($t.donor_position==(if $same_position then $pos else 1-$pos end))
  and ($t.recipient_value_id==field($side;$c)) and ($t.donor_value_id|inrange($v))
  and ($t.donor_value_id!=$t.recipient_value_id)
  and ($t.raw_l1|uint)
  and ($t.isolated_before == $r.pair_margin)
  and ($t.isolated_after == hamming($iq;$r.partner_key)-hamming($iq;$ik))
  and ($t.changed_key_bits ==
    (if $t.boundary=="write" then hamming($r.gold_key;$ik) else hamming($r.q;$iq) end))
  and valid_read($t.whole_replay;$c;$side;$v);
def decisions($table):
  [$table[] | select(.split=="dev" and .form==0 and .orientation=="true")] as $dev |
  [$dev[]|select(.encoder=="frozen" or .encoder=="constant")] as $controls |
  [$dev[]|select(.encoder=="direct" or .encoder=="tapped")|. as $a |
   {encoder:.encoder,required_complete_blocks:(.blocks/2|ceil),
    pairwise:(.all_eight_positive*2>=.blocks and (.all_eight_positive>($controls|map(.all_eight_positive)|max))),
    all_entry:(.all_eight_unique_entry*2>=.blocks and (.all_eight_unique_entry>($controls|map(.all_eight_unique_entry)|max))),
    vocab_decode:(.all_eight_unique_decode*2>=.blocks and (.all_eight_unique_decode>($controls|map(.all_eight_unique_decode)|max)))}];
. as $events |
group_by(.event) | map({key:.[0].event,value:.}) | from_entries as $e |
check(($e|keys)==["case","complete","endpoint","gallery","read","transplant"]; "event types") |
check($e.complete|length==1; "complete event count") | $e.complete[0] as $done |
check($events[-1]==$done and $done.train==96 and $done.dev==128 and
      ($done.dimension==1024) and ($done.vocab==4095) and
      $done.original=="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e" and
      $done.tokenizer=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";"completion, size or input identity") |
assert_union([$e.endpoint[].name];arms;"endpoints") |
check(all($e.endpoint[];.train_rows==$done.train and (.sha|digest));"endpoint receipts") |
check(($events[:6]|all(.event=="endpoint")); "endpoints must precede all scoring observations") |
ids(12;1) as $train_ids | ids(8;2) as $dev_ids |
(["train/"+$train_ids[], "dev/"+$dev_ids[]]) as $all_ids |
assert_union([$e.case[]|ident];$all_ids;"TRAIN/DEV factorial rows") |
assert_union([$e.read[]|readid];[$all_ids[] as $id|arms[]|$id+"/"+.];"reads") |
INDEX($e.case[];ident) as $cases | INDEX($e.read[];readid) as $reads |
check(all($e.case[]; . as $c | ranges($c) and all(.token_ids[];inrange($done.vocab))); "invalid case/annotation") |
[$e.case[]|select(.split=="train")|.names[]]|unique as $tn |
[$e.case[]|select(.split=="dev")|.names[]]|unique as $dn |
check(($tn|length)==24 and ($dn|length)==16 and
      ($tn-$dn)==$tn and ($tn-trainnames)==[] and ($dn-devnames)==[]; "roster counts/overlap") |
check(($e.case|group_by([.split,(nums[0])])|all((map(.names)|unique|length)==1)); "name pair changed") |
check(all($e.case[]; . as $c | nums as [$p,$f,$w,$o,$s] |
      $cases[casekey($c.split;$p;$f;1-$w;$o;$s)] as $swap |
      $cases[casekey($c.split;$p;$f;$w;1-$o;$s)] as $rev |
      $cases[casekey($c.split;$p;$f;$w;$o;1-$s)] as $opp |
      (field(0;$c)==field(1;$swap) and field(1;$c)==field(0;$swap)) and
      (field(0;$c)==field(0;$rev) and field(1;$c)==field(1;$rev)) and
      ($c.token_ids[:([$c.value_steps[]]|max)+1]==$opp.token_ids[:([$c.value_steps[]]|max)+1]) and
      all([0,1][]; . as $i | actor_bits($c;$i)==actor_bits($rev;$i)) and
      (name_len($c)==name_len($rev)) and
      ($c.token_ids[$c.cue+1-name_len($c):$c.cue+1]==actor_bits($c;$s))); "actor cue, order, question or value exchange") |
check(all($e.read[]; $cases[ident] as $c |
      valid_read(.read;$c;(nums[4]);$done.vocab) and
      (if .encoder=="constant" then .read as $r |
       $r.q=="0000000000000000" and $r.gold_key==$r.q and $r.partner_key==$r.q and
       $r.entry_ties==$r.visible else true end)); "read inconsistency, score orientation or constant control") |
check(($e.read|group_by(ident)|all((map(.read.ordinary_first_id)|unique|length)==1 and
                                   (map(.read.visible)|unique|length)==1)); "encoder changed ordinary input/output") |
assert_union([$e.gallery[]|[.id,.write,.ordinal]];
             [$dev_ids[] as $id|[true,false][] as $b|[0,1][]|[$id,$b,.]];"gallery cells") |
([$e.case[]|select(.split=="dev")|. as $c|.names[] as $name|{name:$name,width:name_len($c)}]
 |unique|group_by(.width)|map({key:(.[0].width|tostring),value:length})|from_entries) as $gallery_sizes |
check(all($e.gallery[]; $cases["dev/"+.id] as $c |
      (.distance|uint) and (.rival|uint) and (.strict==(.distance<.rival)) and
      (.candidates==$gallery_sizes[name_len($c)|tostring]) and (.candidates>=2));"gallery roster, distance or rank") |
assert_union([$e.transplant[]|[.id,.boundary,.encoder,.donor]];
             [$dev_ids[] as $id|["write","question"][] as $b|["direct","tapped"][] as $a|
              donor_types[]|[$id,$b,$a,.]];"donor/encoder/boundary cells") |
check(all($e.transplant[]; . as $t | $cases["dev/"+.id] as $c |
      valid_donor($t;$c;$reads["dev/"+.id+"/"+.encoder].read;$done.vocab));"donor identity, ordinal, replay or intervention score") |
(annotated($e.read;$cases)|table) as $table |
{validated:{events:($events|length),cases:($e.case|length),read_records:($e.read|length),
            gallery:($e.gallery|length),transplants:($e.transplant|length),
            train_names:$tn,dev_names:$dn,dimension:$done.dimension,vocab:$done.vocab},
 endpoints:($e.endpoint|map({name,sha,train_rows})),
 results:$table, familiar_dev_decision:decisions($table),
 gallery:($e.gallery|group_by([.write,.candidates,.ordinal])|map(
         {boundary:(if .[0].write then "write" else "question" end),candidates:.[0].candidates,
          gallery_ordinal:.[0].ordinal,probes:length,strict:ct(.distance<.rival),
          ties:ct(.distance==.rival),mean_rival_minus_target:(sum(.rival-.distance)/length)})),
 transplants:($e.transplant|intervention_table)}
