# jq -es --slurpfile archive evidence/train-dev.jsonl -f audit-cross.jq RAW_CASE_FILES...
# Each file is one arm/schedule on the same four previously exposed DEV articles.
def check(ok; why): if ok then . else error(why) end;
def tally(f): map(select(f)) | length;
def arms: ["frozen","paired-q","paired-k","paired","exchanged-q","exchanged-k","exchanged"];
def seeds: [41,73];
def row_key: [.event,.arm,.seed,.split,.article,.reversed,.side];
def position_choice($r):
  if $r.margin == 0 then "tie"
  elif (($r.own_entry < $r.partner_entry) == ($r.margin > 0)) then "early"
  else "late" end;
def order_choice($g):
  ($g | map(position_choice(.))) as $w
  | if ($w | any(. == "tie")) then "tie"
    elif $w[0] == $w[1] then $w[0]
    elif ($g | all(.margin > 0)) then "reciprocal"
    else "exchanged" end;
def corner($rows; $arm; $seed; $article; $rev):
  ($rows | map(select(.arm==$arm and .seed==$seed and .article==$article and .reversed==$rev))) as $r
  | ($r | map(select(.event=="grade")) | sort_by(.side)) as $g
  | ($r | map(select(.event=="pair"))) as $p
  | check(($g | map(.side))==[0,1] and ($p|length)==1; "incomplete pair for \([$arm,$seed,$article,$rev])")
  | $p[0] as $p
  | check(($g|all(.margin == .own_score - .partner_score and
                    .selected_in_native_top8 == (.full_rank<=8) and
                    .sparse_weight>=0 and .sparse_weight<=32768 and
                    (.sparse_weight==0 or .selected_in_native_top8))) and
          $g[0].own_entry == $g[1].partner_entry and $g[0].partner_entry == $g[1].own_entry and
          $g[0].own_entry != $g[1].own_entry and
          (($g[0].own_entry > $g[1].own_entry)==$rev); "score/address mismatch for \([$arm,$seed,$article,$rev])")
  | check($p.m_a==$g[0].margin and $p.m_b==$g[1].margin and
          $p.d_twice==$p.m_a+$p.m_b and $p.b_twice==$p.m_a-$p.m_b and
          $p.alignment_raw==$g[0].raw_margin_dot+$g[1].raw_margin_dot and
          $p.strict==($g|all(.margin>0)); "pair reconstruction failed for \([$arm,$seed,$article,$rev])")
  | {arm:$arm, m_a:$p.m_a, m_b:$p.m_b, d:$p.d_twice, b:$p.b_twice,
     d_raw:$p.alignment_raw, b_raw:($g[0].raw_margin_dot-$g[1].raw_margin_dot), keys_sha:$p.keys_sha,
     addresses:($g|map(.own_entry)), choices:($g|map(position_choice(.))), pair_choice:order_choice($g),
     positive_mass:($g|tally(.sparse_weight>0)), full_top1:($g|tally(.full_rank==1)),
     native_top8:($g|tally(.selected_in_native_top8)), strict:$p.strict};
# X00 is shared. The three effects sum to the total change on each single article/order.
def effects($c; $field):
  ($c["00"][$field]) as $x0 | ($c["10"][$field]) as $xq
  | ($c["01"][$field]) as $xk | ($c["11"][$field]) as $x1
  | {q:($xq-$x0), k:($xk-$x0), interaction:($x1-$xq-$xk+$x0), total:($x1-$x0)};
def factorial($rows; $family; $seed; $a; $rev):
  { "00":corner($rows;"frozen";$seed;$a;$rev), "10":corner($rows;($family+"-q");$seed;$a;$rev),
    "01":corner($rows;($family+"-k");$seed;$a;$rev), "11":corner($rows;$family;$seed;$a;$rev)} as $c
  | check(([$c[].addresses]|unique|length)==1 and
          $c["00"].keys_sha==$c["10"].keys_sha and $c["01"].keys_sha==$c["11"].keys_sha;
          "source addresses or same-WK key words changed at \([$family,$seed,$a,$rev])")
  | {family:$family, seed:$seed, article:$a, reversed:$rev, cells:$c,
     D:effects($c;"d"), B:effects($c;"b"), D_raw:effects($c;"d_raw"), B_raw:effects($c;"b_raw")};
def biggest:
  del(.total) | to_entries | map(.value |= abs) | (map(.value)|max) as $max
  | map(select(.value==$max)|.key) | if length==1 then .[0] else "tie" end;
def dominance($f):
  map(.[$f] | biggest) as $w | {q:($w|tally(.=="q")), k:($w|tally(.=="k")),
    interaction:($w|tally(.=="interaction")), tie:($w|tally(.=="tie"))};
def corners_summary($name):
  . as $rows | map(.cells[$name]) as $c
  | {early_both:($c|tally(.pair_choice=="early")), late_both:($c|tally(.pair_choice=="late")),
     reciprocal_orders:($c|tally(.pair_choice=="reciprocal")), exchanged_orders:($c|tally(.pair_choice=="exchanged")),
     tied_orders:($c|tally(.pair_choice=="tie")),
     reciprocal_articles:($rows|group_by(.article)|map(select(all(.cells[$name].strict))|.[0].article)),
     positive_mass:($c|map(.positive_mass)|add), native_top8:($c|map(.native_top8)|add),
     full_top1:($c|map(.full_top1)|add), positive_D:($c|tally(.d>0)),
     orders_matching_11:($rows|tally(.cells[$name].choices==.cells["11"].choices)),
     orders_changed_from_00:($rows|tally(.cells[$name].choices!=.cells["00"].choices))};
def labels_agreement($rows; $seed; $name):
  ($rows|map(select(.seed==$seed))|group_by([.article,.reversed])
   | map((map(select(.family=="paired"))[0].cells[$name]) as $a
         | (map(select(.family=="exchanged"))[0].cells[$name]) as $b
         | check($a.addresses==$b.addresses; "trained-label source addresses differ")
         | {choices_identical:($a.choices==$b.choices),
            matching_choices:([range(0;2) as $j | select($a.choices[$j]==$b.choices[$j])]|length)})) as $m
  | {seed:$seed,cell:$name, matched_questions:($m|map(.matching_choices)|add), questions:16,
     matched_orders:($m|tally(.choices_identical)), orders:8};
. as $r
| check(($r|all(.split=="dev" and ((.event=="grade") or (.event=="pair") or (.event=="endpoint"))))
       and ($r|length)==350 and ($r|map(row_key)|unique|length)==350; "unexpected, duplicate or missing DEV records")
| ([$r[]|select(.event=="endpoint")|[.arm,.seed]]|sort) as $eps
| check($eps==([arms[] as $a | seeds[] as $s | [$a,$s]]|sort); "endpoint sweep mismatch")
| ([$archive[]|select(.split=="dev" and (.arm=="frozen" or .arm=="paired" or .arm=="exchanged")
          and (.event=="grade" or .event=="pair" or .event=="endpoint"))]|sort_by(row_key)) as $a
| ([$r[]|select(.arm=="frozen" or .arm=="paired" or .arm=="exchanged")]|sort_by(row_key)) as $b
| check(($a|length)==150 and ($a|map(del(.eval_us)))==($b|map(del(.eval_us)));
        "unchanged 00/11 archive parity failed (includes all deterministic endpoint, grade and pair fields)")
| [seeds[] as $s | ["paired","exchanged"][] as $f | range(4;8) as $a | [false,true][] as $rev
   | factorial($r;$f;$s;$a;$rev)] as $rows
| ($rows | group_by([.family,.seed]) | map(. as $g | {
    family:.[0].family,seed:.[0].seed,orders:length,articles:(map(.article)|unique|length),
    questions:(2*length),largest_absolute_effect:{D:dominance("D"), B:dominance("B")},
    cells:(["00","10","01","11"]|map(. as $i|{key:$i,value:($g|corners_summary($i))})|from_entries)
  })) as $summary
| {archive_parity:{endpoints:6,grades:96,pairs:48}, dev_summaries:$summary,
   label_agreement:[seeds[] as $s|["00","10","01","11"][] as $c|labels_agreement($rows;$s;$c)],
   per_article_order:$rows}
