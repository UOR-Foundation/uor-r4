# Input: two fully verified grade/{true,exchanged,frozen}.pairs.json files.
# Keep this operation label-side only: captures have already been sealed.
def need($ok; $message): if $ok then . else error($message) end;
def side($q):
  . as $row | .opening as $o | $o[$q] as $t | .[$q] as $g
  | need(($g.first_id_correct == ($o.native_winner == $t.id))
      and ($g.exact_ids_through_eos == ($g.first_wrong == null))
      and (($g.exact_ids_through_eos|not) or $g.exact_bytes_through_eos)
      and ($t.coarse.native_rank >= 1 and $t.fine.native_rank >= 1);
      "inconsistent grade")
  | {id:$row.id, target:$t.id, first:$o.native_winner,
     coarse_rank:$t.coarse.native_rank, fine_rank:$t.fine.native_rank,
     strict:all([$t.coarse,$t.fine][]; .strictly_above == 0 and .other_ties == 0),
     exact:$g.exact_ids_through_eos, wrong:$g.first_wrong};
def move($old; $new):
  if $old.exact and $new.exact then "both_exact"
  elif $new.exact then "became_exact" elif $old.exact then "lost_exact"
  elif $old.wrong.offset < $new.wrong.offset then "later"
  elif $old.wrong.offset > $new.wrong.offset then "earlier" else "same" end;
def compare_pair($key; $old; $new; $q):
  [$old.a,$old.b] | map(side($q)) as $before
  | [$new.a,$new.b] | map(side($q)) as $after
  | need(($old.prior_verbatim|type)=="boolean" and ($old.prior_verbatim==$new.prior_verbatim)
       and ($before|map([.id,.target]))==($after|map([.id,.target]))
       and $before[0].target != $before[1].target; "pair or target mismatch")
  | {pair:$key, prior:$old.prior_verbatim,
     old_pair:all($before[];.strict),new_pair:all($after[];.strict),
     sides:[range(0;2) as $i | {id:$before[$i].id, target:$before[$i].target,
         old:$before[$i], new:$after[$i], movement:move($before[$i];$after[$i])}]};
def hist: group_by(.) | map({key:.[0]|tostring,value:length}) | from_entries;
def summary:
  {pairs:length, old_wins:map(select(.old_pair))|length,
   new_wins:map(select(.new_pair))|length,
   recovered:map(select(.new_pair and (.old_pair|not))|.pair),
   lost:map(select(.old_pair and (.new_pair|not))|.pair),
   old_exact:([.[].sides[].old|select(.exact)]|length),
   new_exact:([.[].sides[].new|select(.exact)]|length),
   first_error_movement:([.[].sides[].movement]|hist),
   changed_offsets:[.[].sides[]|select(.movement!="same" and .movement!="both_exact")
        | {id,target,movement,before:.old.wrong,after:.new.wrong}]};
def comparison($left; $right; $assignment):
  [$left|keys[] as $k|compare_pair($k;$left[$k];$right[$k];$assignment)] as $pairs
  | need(([$pairs[].sides[].id]|sort)==[range(1;179)]
      and ([$pairs[]|select(.prior)]|length)==1;"unexpected row roster")
  | {all:($pairs|summary),without_prior_verbatim:($pairs|map(select(.prior|not))|summary)};
need(length==2 and (.[0]|length)==89 and (.[0]|keys)==(.[1]|keys);"expected two identical 89-pair rosters")
| .[0] as $left | .[1] as $right
| {own:comparison($left;$right;"own"),exchanged:comparison($left;$right;"partner")}
