def gap($here; $there):
  $here.raw_coarse_q15[$here.coarse.gold_slot] -
  $here.raw_coarse_q15[$there.coarse.gold_slot];
def pair($a; $b):
  if ($a.gold_opening_id != $b.partner_opening_id or
      $a.partner_opening_id != $b.gold_opening_id or
      ($a.raw_coarse_q15|length) != 64 or ($b.raw_coarse_q15|length) != 64)
  then error("expected a reciprocal pair and complete score arrays") else . end |
  [gap($a;$b), gap($b;$a)] as $gaps |
  {pair:(if $a.id==1 then 33 else 120 end), own_minus_partner_q15:$gaps,
   reciprocal_q15:($gaps|add), active_at_margin_256:(($gaps|add)<256),
   correct_group_wins:([$a,$b]|map(select(.coarse.gold_elected))|length),
   correct_first_ids:([$a,$b]|map(select(.actual_opening_id==.gold_opening_id))|length)};
group_by(.arm) | if (map(.[0].arm) != ["active","frozen","sham"]) then error("missing arm") else . end |
map(sort_by(.id) | if map(.id)!=[1,2,3,4] then error("unexpected roster") else . end |
    {arm:.[0].arm, pairs:[pair(.[0];.[1]),pair(.[2];.[3])]})
