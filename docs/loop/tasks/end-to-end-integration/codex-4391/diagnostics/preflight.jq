def require($condition; $reason): if $condition then . else error($reason) end;
def score_rows:
  to_entries | map(select(.value != null)) | sort_by([-.value,.key]);
def head($scores; $target; $partner):
  ($scores | score_rows) as $rank
  | ($rank | map(select(.key != $target.index)) | first) as $full
  | ($rank | map(select(.key != $target.index and .key != $partner)) | first) as $third
  | ($scores | to_entries | map(select(.value == null) | .key)) as $masked
  | require(($scores | length) == 64 and ($masked | length) <= 1
      and all($rank[]; .value == (.value | floor) and .value >= -2147483648 and .value <= 2147483647)
      and $target.score == $scores[$target.index] and $target.score != null
      and $full.key == $target.strongest_other and $full.value == $target.strongest_other_score
      and $target.native_rank == (($rank | map(.key) | index($target.index)) + 1)
      and $third != null and ($partner == null or ($partner != $target.index and $scores[$partner] != null));
      "invalid admitted head field")
  | {target:$target.index, partner:$partner, masked:$masked,
     full:$full.key, third:$third.key,
     full_margin:($target.score - $full.value),
     third_margin:($target.score - $third.value),
     partner_margin:(if $partner == null then null else $target.score - $scores[$partner] end),
     native_failure:($target.native_rank > 1),
     third_native_failure:($target.score < $third.value or ($target.score == $third.value and $third.key < $target.index))};
def side($exchange):
  .opening as $o
  | (if $exchange then [$o.partner,$o.own] else [$o.own,$o.partner] end) as [$target,$partner]
  | $slots[0] as $permutation
  | ($permutation[0] / 64 | floor) as $bos_cell
  | ($permutation[0] % 64) as $bos_fine
  | ($target.coarse.index == $partner.coarse.index) as $same
  | require($target.id != $partner.id and $target.id > 0 and $partner.id > 0
      and ($o.coarse_scores | index(null)) == null
      and all([$target,$partner][]; $permutation[.id] == (.coarse.index * 64 + .fine.index))
      and (($o.fine_scores_by_cell[$target.coarse.index | tostring] | to_entries
        | map(select(.value == null) | .key)) == (if $target.coarse.index == $bos_cell then [$bos_fine] else [] end));
      "invalid admitted targets or original-ID-zero eligibility")
  | {id, target:$target.id, partner:$partner.id,
     distinguishing:(if $same then "fine" else "coarse" end),
     coarse: head($o.coarse_scores; $target.coarse; if $same then null else $partner.coarse.index end),
     fine: head($o.fine_scores_by_cell[$target.coarse.index | tostring]; $target.fine;
        if $same then $partner.fine.index else null end)};
def term($rival; $margin; $gain): if $margin < 256 then [[$rival,$gain]] else [] end;
def gradient($head; $terms):
  reduce $terms[] as [$index,$gain] ([range(64) | 0];
    .[$index] += $gain | .[$head.target] -= $gain);
def budget: map(select(. > 0)) | add // 0;
def loss($head; $change; $weak):
  . as $h
  | term($h.full; $h.full_margin; 32768) as $previous
  | (if $change then
       term($h.third; $h.third_margin; if $weak then 16384 else 32768 end)
       + (if $weak then term($h.partner; $h.partner_margin; 16384) else [] end)
     else $previous end) as $next
  | gradient($h; $previous) as $old
  | gradient($h; $next) as $new
  | ($new | budget) as $budget
  | (if $change then
       (if $h.third_margin >= 256 then 0 elif $weak then 16384 else 32768 end)
       + (if $weak and $h.partner_margin < 256 then 16384 else 0 end)
     elif $h.full_margin < 256 then 32768 else 0 end) as $expected
  | require(($new|add) == 0 and $new[$h.target] == -$budget and $budget == $expected
      and $budget <= 32768 and all($h.masked[]; $new[.] == 0 and $old[.] == 0)
      and all(range(64); . == $h.target or $new[.] >= 0)
      and ($old|add) == 0 and ($old|budget) <= 32768
      and ($change or $new == $old);
      "gradient violates signed gain conservation, mask, budget, or ordinary-head equivalence")
  | $h + {head:$head, weak:$weak, proposed_gain:$budget, previous_gain:($old|budget),
       changed:($old != $new), changed_words:([range(64) | select($old[.] != $new[.])] | length),
       previous_terms:$previous, proposed_terms:$next};
def weaker_a($a; $b): $a <= $b;
def simulate($exchange):
  (.a | side($exchange)) as $a
  | (.b | side($exchange)) as $b
  | $a.distinguishing as $head
  | require($a.target == $b.partner and $b.target == $a.partner and $head == $b.distinguishing;
      "crossed targets disagree")
  | weaker_a($a[$head].partner_margin; $b[$head].partner_margin) as $weak_a
  | {
      prior_verbatim, distinguishing:$head,
      equal_side_margins:($a[$head].partner_margin == $b[$head].partner_margin),
      weaker_side:(if $weak_a then "a" else "b" end),
      lanes: [
        ($a | {row:.id, coarse:(.coarse | loss("coarse"; $head == "coarse"; $weak_a)),
          fine:(.fine | loss("fine"; $head == "fine"; $weak_a))}),
        ($b | {row:.id, coarse:(.coarse | loss("coarse"; $head == "coarse"; $weak_a | not)),
          fine:(.fine | loss("fine"; $head == "fine"; $weak_a | not))})
      ]
    };
def count(p): map(select(p)) | length;
def gain_histogram:
  group_by(.) | map({gain:.[0], count:length});
def totals:
  . as $pairs
  | [$pairs[] as $p | $p.lanes[] | .[$p.distinguishing]] as $variable
  | [$pairs[] | .lanes[] | .coarse, .fine] as $both
  | [$pairs[] | .lanes[] | .coarse] as $coarse
  | {pairs:($pairs|length), pair_changes:($pairs | count(any(.lanes[]; .coarse.changed or .fine.changed))),
     tied_weaker:($pairs|count(.equal_side_margins)), weaker_a:($pairs|count(.weaker_side == "a")),
     weaker_b:($pairs|count(.weaker_side == "b")),
     same_cell_pairs:($pairs|count(.distinguishing == "fine")),
     compared_head_changes:($variable|count(.changed)),
     weaker_changes:($variable|count(.weak and .changed)),
     stronger_changes:($variable|count((.weak|not) and .changed)),
     changed_gradient_words:([$variable[].changed_words]|add // 0),
     weaker_previous_top_is_partner:($variable|count(.weak and .full == .partner)),
     stronger_previous_top_is_partner:($variable|count((.weak|not) and .full == .partner)),
     compared_head_budget_changes:($variable|count(.previous_gain != .proposed_gain)),
     weaker_partner_active:($variable|count(.weak and .partner_margin < 256)),
     weaker_third_active:($variable|count(.weak and .third_margin < 256)),
     stronger_third_active:($variable|count((.weak|not) and .third_margin < 256)),
     compared_head_previous_gain:([$variable[].previous_gain]|gain_histogram),
     compared_head_proposed_gain:([$variable[].proposed_gain]|gain_histogram),
     both_heads_previous_total_gain:([$both[].previous_gain]|add // 0),
     both_heads_proposed_total_gain:([$both[].proposed_gain]|add // 0),
     coarse_native_failures:($coarse|count(.native_failure)),
     coarse_native_failures_third_beats_target:($coarse|count(.native_failure and .third_native_failure)),
     coarse_native_failures_partner_only:($coarse|count(.native_failure and (.third_native_failure|not))),
     coarse_native_failures_partner_top:($coarse|count(.native_failure and .full == .partner)),
     masked_head_count:($both|count(.masked|length > 0)),
     violations:0};
def summarize:
  {all:totals, without_prior_verbatim:(map(select(.prior_verbatim|not))|totals),
   fine_distinguishes:(map(select(.distinguishing == "fine"))|totals),
   coarse_distinguishes:(map(select(.distinguishing == "coarse"))|totals)};
def examples:
  {target:1,partner:2,third:3,full:2,masked:[0],full_margin:255,partner_margin:255,third_margin:256} as $x
  | ($x | loss("fine"; true; true)) as $half
  | ($x + {third_margin:255} | loss("fine"; true; true)) as $split
  | ($x + {third_margin:255} | loss("fine"; true; false)) as $third
  | ($x | loss("fine"; true; false)) as $idle
  | ($x | loss("fine"; false; false)) as $ordinary
  | ($x + {full_margin:256,partner_margin:256,third_margin:256} | loss("fine"; true; true)) as $equal
  | head([null,0,1,3,3] + [range(59)|-1];
       {index:1,score:0,strongest_other:3,strongest_other_score:3,native_rank:4}; 2) as $rank
  | require(weaker_a(-10;-10) and (weaker_a(0;-1)|not)
       and $rank.third == 3 and $rank.masked == [0]
       and $half.proposed_terms == [[2,16384]] and $half.previous_terms == [[2,32768]]
       and $split.proposed_terms == [[3,16384],[2,16384]]
       and $third.proposed_terms == [[3,32768]] and $idle.proposed_terms == []
       and $equal.proposed_terms == [] and $equal.previous_terms == []
       and $ordinary.proposed_terms == [[2,32768]] and ($ordinary.changed|not)
       and (gradient($x;$split.proposed_terms) | .[0:4]) == [0,-32768,16384,16384];
       "hand-computed example failed")
  | ["half_partner", "split", "full_third", "stronger_third_satisfied", "equal_margin_satisfied", "ordinary",
     "equal_side_margins_choose_a", "lower_index_wins_third_tie", "masked_slot_zero"];
def roster($train):
  require(($train | map(.id)) == [range(1;179)] and length == 89 and count(.value.prior_verbatim) == 1;
      "unexpected TRAIN roster")
  | ($train | group_by(.pair) | INDEX(.[0].pair|tostring)) as $roster
  | require(($roster|length) == 89 and all(.[];
      .key as $id | $roster[$id] as $pair |
      ($pair|length) == 2 and
      ([.value.a, .value.b] | map({id, expected:.opening.own.id})) ==
      ($pair | map({id, expected:.expected[0]})));
      "released TRAIN pair order, identity, or original target mismatch");
to_entries
| require(($slots[0] | sort) == [range(4096)]; "invalid UORBFY04 permutation")
| roster($roster[0])
| map(.value)
| {schema:"uor-r4.4391-frozen-gradient-preflight/1",
   hand_examples:examples, original_id_zero_slot:$slots[0][0],
   assignments: {original:(map(simulate(false))|summarize),
                 exchanged:(map(simulate(true))|summarize)}}
