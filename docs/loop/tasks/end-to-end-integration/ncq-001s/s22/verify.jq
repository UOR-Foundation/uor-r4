# jq -es --slurpfile lock TRAIN-DEV-LOCK.json --arg evidence_sha "$TRAIN_DEV_SHA" \
#    --arg roster_sha "$ROSTER_SHA" --arg dev_lock_sha "$DEV_LOCK_SHA" \
#    --arg opened_sha "$TEST_LOCK_CONTENTS_OR_EMPTY" -f verify.jq train-dev.jsonl [test.jsonl]
# Supply independently computed SHA-256s. No model or reserved roster is read.
def check($condition; $why): if $condition then . else error($why) end;
def arms: ["disabled", "exchanged", "frozen", "paired", "s20"];
def seeds: [41, 73];
def sha256: type == "string" and test("^[0-9a-f]{64}$");
def exact_integer: type == "number" and floor == . and . >= -9007199254740991 and . <= 9007199254740991;
def articles($split):
  if $split == "train" then [range(0; 4)]
  elif $split == "dev" then [range(4; 8)]
  elif $split == "test" then [range(8; 14)]
  else error("unregistered split: \($split)") end;
def only($rows; $where):
  if ($rows|length) == 1 then $rows[0]
  else error("expected one receipt for \($where), found \($rows|length)") end;
def tally(f): [ .[] | select(f) ] | length;
def valid_row:
  check(([.own_score, .partner_score, .margin, .raw_margin_dot, .residual_q18,
           .own_entry, .partner_entry, .passage_rank, .full_rank, .sparse_weight] | all(exact_integer));
        "invalid or non-exact score/rank fields at \(.article)/\(.side)")
  | check(.own_entry >= 0 and .partner_entry >= 0 and .own_entry != .partner_entry;
          "missing competing sources at \(.article)/\(.side)")
  | check(.passage_rank >= 1 and .full_rank >= .passage_rank and .passage_rank <= .passage_count
          and .full_rank <= .visible_count and .passage_count <= .visible_count
          and .selected_in_native_top8 == (.full_rank <= 8)
          and .sparse_weight >= 0 and .sparse_weight <= 32768 and (.sparse_weight == 0 or .selected_in_native_top8)
          and ((.partner_score < .own_score or (.partner_score == .own_score and .own_entry < .partner_entry))
               or .passage_rank > 1);
          "invalid source rank or sparse mass at \(.article)/\(.side)")
  | check(.margin == .own_score - .partner_score and
          .residual_q18 == ((.margin * 262144) - .raw_margin_dot);
          "native margin or Q18 quantization residual mismatch at \(.article)/\(.side)");

# Questions within an order must grade the opposite source. A strict pair wins
# only if both direction-specific integer margins exceed zero. Ties fail.
def score_order($grades; $pairs; $article; $rev):
  ($grades | map(select(.article == $article and .reversed == $rev)) | sort_by(.side)) as $q
  | check(($q | map(.side)) == [0,1]; "incomplete question pair for article \($article), reversed=\($rev)")
  | check($q[0].own_entry == $q[1].partner_entry and $q[0].partner_entry == $q[1].own_entry;
          "source addresses did not swap for article \($article), reversed=\($rev)")
  | only(($pairs | map(select(.article == $article and .reversed == $rev))); [$article,$rev]) as $p
  | ($q[0].margin + $q[1].margin) as $d2
  | ($q[0].margin - $q[1].margin) as $b2
  | ($q[0].margin > 0 and $q[1].margin > 0) as $strict
  | check($p.m_a == $q[0].margin and $p.m_b == $q[1].margin and $p.d_twice == $d2 and $p.b_twice == $b2
          and $p.strict == $strict and (($d2 > ($b2|abs)) == $strict);
          "pair margin, bias or strictness mismatch at article \($article), reversed=\($rev)")
  | check(($p.keys_sha|sha256) and $p.alignment_raw == $q[0].raw_margin_dot + $q[1].raw_margin_dot
          and $p.residual_q18 == $q[0].residual_q18 + $q[1].residual_q18;
          "bilinear alignment residual mismatch at article \($article), reversed=\($rev)")
  | {article:$article, reversed:$rev, strict:$strict,
     margin_a:$q[0].margin, margin_b:$q[1].margin, d_twice:$d2, b_twice:$b2, residual_q18:$p.residual_q18};

def score_endpoint($records; $arm; $seed; $split):
  ($records | map(select(.arm == $arm and .seed == $seed and .split == $split))) as $arm_rows
  | ($arm_rows | map(select(.event == "grade") | valid_row)) as $g
  | ($arm_rows | map(select(.event == "pair"))) as $p
  | only(($arm_rows | map(select(.event == "endpoint"))); [$arm,$seed,$split]) as $e
  | articles($split) as $ids
  | check(($g|length) == 4*($ids|length) and ($p|length) == 2*($ids|length)
          and ($g|map(.article)|unique) == $ids and ($e.parameter_sha|sha256) and ($e.model_sha|sha256)
          and ($g|all(.parameter_sha == $e.parameter_sha));
          "incomplete or mixed-checkpoint evidence for \([$arm,$seed,$split])")
  | [ $ids[] as $id | [false,true][] as $rev | score_order($g; $p; $id; $rev) ] as $order
  | ($order | group_by(.article) | map(select(all(.strict)) | .[0].article)) as $wins
  | ($g|tally(.passage_rank == 1)) as $rank1
  | ($g|tally(.passage_rank <= 8)) as $top8
  | ($g|tally(.full_rank == 1)) as $full1
  | check($e.articles == ($ids|length) and $e.questions == ($g|length) and $e.reciprocal == ($wins|length)
          and $e.rank1 == $rank1 and $e.top8 == $top8 and $e.full_rank1 == $full1;
          "published endpoint differs from raw questions for \([$arm,$seed,$split])")
  | {arm:$arm, seed:$seed, split:$split, articles:($ids|length), questions:($g|length),
     strict_articles:$wins, reciprocal:($wins|length), rank1:$rank1, top8:$top8, full_rank1:$full1,
     positive_mass:($g|tally(.sparse_weight > 0)), strict_source_orders:($order|tally(.strict)),
     positive_alignment_failed_orders:($order|tally(.d_twice > 0 and (.strict|not))),
     max_abs_pair_residual_q18:($order|map(.residual_q18|abs)|max), parameter_sha:$e.parameter_sha, model_sha:$e.model_sha};

def verify_steps($records; $arm; $seed):
  ($records|map(select(.event == "step" and .arm == $arm and .seed == $seed))|sort_by(.step)) as $s
  | if $arm == "frozen" then
      check(($s|length) == 0; "frozen comparator has updates") | {arm:$arm,seed:$seed,steps:0}
    else
      (if $seed==41 then [0,1,2,3] else [3,2,1,0] end) as $ids
      | (if $seed==41 then [false,true] else [true,false] end) as $orders
      | check(($s|map(.step)) == [range(1;9)] and ($s|map([.article,.reversed])) ==
              [$ids[] as $a | $orders[] as $o | [$a,$o]];
              "step schedule mismatch for \([$arm,$seed])")
      | check(($s|all((.prev_sha|sha256) and (.next_sha|sha256) and (.gradient_sha|sha256)
                         and .other_unchanged == true and (.parameter_delta_l1|exact_integer)
                         and .parameter_delta_l1 >= 0 and ((.parameter_delta_l1 == 0) == (.prev_sha == .next_sha))))
              and all(range(1;8); . as $i | $s[$i].prev_sha == $s[$i-1].next_sha);
              "parameter chain or invariant failed for \([$arm,$seed])")
      | check($arm != "disabled" or ($s|all(.loss == 0 and .gradient_l1=="0" and .gradient_norm_sq=="0"));
              "disabled arm has source hinge or nonzero gradient")
      | {arm:$arm,seed:$seed,steps:8,initial_sha:$s[0].prev_sha,final_sha:$s[-1].next_sha}
    end;

def gate($endpoints; $split; $min):
  [ seeds[] as $seed
    | ($endpoints | map(select(.split == $split and .seed == $seed))) as $ep
    | only(($ep|map(select(.arm == "paired"))); ["paired",$seed,$split]) as $paired
    | ($ep|map(select(.arm != "paired")|.reciprocal)|max) as $best_control
    | {seed:$seed, paired:$paired.reciprocal, best_control:$best_control,
       passes:($paired.reciprocal >= $min and $paired.reciprocal > $best_control)} ] as $by_seed
  | {required:$min, by_seed:$by_seed, passes:($by_seed|all(.passes))};

def close_to($a; $b; $scale):
  (($a-$b)|abs) <= (1e-12 * ([1,($scale|abs)]|max));
# The Rust diagnostic archives potentially i128-sized dot products as decimal
# strings. Cauchy, cosine, and sums below use binary64 tolerances. Identity
# of the individual gradient norms across receipts is checked on raw strings.
def compare_vectors:
  . as $v
  | [$v.dot,$v.norm_a_sq,$v.norm_b_sq,$v.common_twice_norm_sq,$v.difference_norm_sq]
    | check(all(type=="string" and test("^-?[0-9]+$")); "missing dot-product measurements")
  | map(tonumber) as [$dot,$aa,$bb,$common,$diff]
  | check($aa>=0 and $bb>=0 and $common>=0 and $diff>=0
          and close_to($common;$aa+$bb+2*$dot;$aa+$bb) and close_to($diff;$aa+$bb-2*$dot;$aa+$bb);
          "gradient common/differential squared norms inconsistent")
  | if $aa==0 or $bb==0 then
      check($dot==0 and $v.cosine==null; "zero-norm vector has a direction")
    else check(($v.cosine|type)=="number" and ($v.cosine|abs)<=1.000000000001
               and close_to($v.cosine;$dot/(($aa|sqrt)*($bb|sqrt));1);
               "gradient or update cosine inconsistent") end | $v;

def gradients($records;$seed;$initial):
  ($records | map(select(.event=="gradient_comparison" and .seed==$seed))) as $c
  | check(($c|map([.arm_a,.arm_b]|sort)|sort) ==
          ([(arms-["frozen"]) as $a | $a[] as $i | $a[] as $j | select($i<$j) | [$i,$j]]|sort);
          "gradient comparisons do not span matched arm pairs")
  | [$c[] as $v
    | only(($records|map(select(.event=="step" and .seed==$seed and .step==1 and .arm==$v.arm_a))); "step A") as $a
    | only(($records|map(select(.event=="step" and .seed==$seed and .step==1 and .arm==$v.arm_b))); "step B") as $b
    | check($v.step==1 and $v.parameter_sha==$initial and $a.prev_sha==$initial and $b.prev_sha==$initial
            and [$a.article,$a.reversed]==[$b.article,$b.reversed] and
            $v.gradient.norm_a_sq==$a.gradient_norm_sq and $v.gradient.norm_b_sq==$b.gradient_norm_sq;
            "gradient comparison used divergent states, inputs or norms")
    | ($v.gradient|compare_vectors) as $g | ($v.update|compare_vectors) as $u
    | {seed:$seed, article:$a.article, reversed:$a.reversed, arm_a:$v.arm_a, arm_b:$v.arm_b,
       gradient_cosine:$g.cosine, update_cosine:$u.cosine} ];

. as $records
| [$records[] | select(.event == "identity")] as $identities
| check(($identities|length) >= 1 and ($identities|all(
    .checkpoint_sha == "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    and .tokenizer_sha == "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    and (.roster_sha|sha256) and (.source_sha|sha256)))
    and ($identities|map([.roster_sha,.source_sha])|unique|length) == 1; "input identity differs")
| ($records|any(.split == "test")) as $tested
| (if $tested then ["train","dev","test"] else ["train","dev"] end) as $splits
| check(($identities|length)==(if $tested then 2 else 1 end);
        "unexpected number of identity records")
| check(($records|tally(.event=="step"))==64 and
        ($records|tally(.event=="grade"))==([ $splits[] | articles(.)|length ]|add)*40 and
        ($records|tally(.event=="pair"))==([ $splits[] | articles(.)|length ]|add)*20 and
        ($records|tally(.event=="gradient_comparison"))==12; "wrong number of prompt, pair, update or gradient records")
| check(($records|map(select(.event == "endpoint")|[.arm,.seed,.split])|sort)
      == ([arms[] as $a | seeds[] as $s | $splits[] as $x | [$a,$s,$x]]|sort);
        "unexpected or missing endpoint")
| [ seeds[] as $s | arms[] as $a | verify_steps($records;$a;$s) ] as $steps
| [ $splits[] as $sp | seeds[] as $s | arms[] as $a | score_endpoint($records;$a;$s;$sp) ] as $eps
| ($eps|map(select(.arm=="frozen")|.parameter_sha)|unique) as $initial
| check(($initial|length)==1 and ($steps|all(.steps==0 or .initial_sha==$initial[0]))
        and all($steps[]|select(.steps>0); . as $s |
          ($eps|map(select(.arm==$s.arm and .seed==$s.seed))|all(.parameter_sha==$s.final_sha)));
        "arm endpoints and weight chain disagree")
| gate($eps;"dev";2) as $dev
| check(($tested|not) or $dev.passes; "TEST evidence present following failed DEV gate")
| [seeds[] as $seed | gradients($records;$seed;$initial[0])[]] as $grads
| ($ARGS.named | .lock) as $locks
| only($locks; "TRAIN-DEV-LOCK") as $lock
| ($eps|map(select(.split=="dev")|{key:(.arm+"-"+(.seed|tostring)),value:.reciprocal})|from_entries) as $counts
| ($eps|map({key:(.arm+"-"+(.seed|tostring)),value:.model_sha})|from_entries) as $models
| check($lock.identity==$identities[0] and $lock.dev_pass==$dev.passes and $lock.dev_strict==$counts
        and $lock.model_shas==$models and ($ARGS.named.evidence_sha|sha256) and
        $lock.evidence_sha==$ARGS.named.evidence_sha and $lock.identity.roster_sha==$ARGS.named.roster_sha
        and ($ARGS.named.dev_lock_sha|sha256) and
        $ARGS.named.opened_sha==(if $tested then $ARGS.named.dev_lock_sha else "" end)
        and ($eps|all(. as $e | .model_sha == $models[$e.arm+"-"+($e.seed|tostring)]));
        "roster/evidence/lock/endpoint custody mismatch")
| (if $tested then gate($eps;"test";3) else null end) as $test
| if $tested then
    only(($records|map(select(.event=="test_verdict")));"TEST verdict") as $v
    | check($v.test_pass==$test.passes and $v.strict==
      ($eps|map(select(.split=="test")|{key:(.arm+"-"+(.seed|tostring)),value:.reciprocal})|from_entries);
      "published TEST verdict disagrees with raw rows")
  else check(($records|tally(.event=="test_verdict"))==0;"TEST verdict without TEST rows") end
| {checkpoint_sha:$identities[0].checkpoint_sha, roster_sha:$identities[0].roster_sha,
   evidence_sha:$lock.evidence_sha, dev:$dev, test:$test, matched_gradient_traces:$grads, endpoints:$eps}
