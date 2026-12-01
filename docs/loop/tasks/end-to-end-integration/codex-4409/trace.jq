def require($b;$m): if $b then . else error($m) end;
def same_input($b): .id == $b.id and .prefix_u16le_sha256 == $b.prefix_u16le_sha256;
def recurrent($b): .carry_i32le_sha256 == $b.carry_i32le_sha256 and
  .shift_hist_i32le_sha256 == $b.shift_hist_i32le_sha256;
def n($f): map(select(.[$f]))|length;
[range(0; $frozen|length) as $i |
  $frozen[$i] as $f | $head[$i] as $h | $pkm[$i] as $p |
  $f | require(([$h,$p] | all(.[]; same_input($f) and recurrent($f)));"state changed before last PKM") |
  require(($f.routes|length)==6 and ($f.routes|all(.[];length==8));"missing routes") |
  require($h.routes==$f.routes and $h.tail==$f.tail;"head arm changed its upstream state") |
  require($p.routes[:5]==$f.routes[:5] and $p.tail.query==$f.tail.query and
    $p.tail.rotor==$f.tail.rotor and $p.tail.ffn==$f.tail.ffn;"PKM arm changed frozen branch") |
  {id, final_route_or_scores:($p.routes[5]!=$f.routes[5]),
   final_slots:([$p.routes[5][].slots]!=[$f.routes[5][].slots]),
   read:($p.tail.read!=$f.tail.read),
   readout_features:([$p.tail.h_coarse,$p.tail.h_fine]!=[$f.tail.h_coarse,$f.tail.h_fine]),
   pkm_winner:($p.winner!=$f.winner),head_winner:($h.winner!=$f.winner)}] |
require(length==108 and ($head|length)==108 and ($pkm|length)==108 and (map(.id)|unique|length)==108;"training boundary count") |
{boundaries:length, all_prior_state_equal:true, head_features_equal:true,
 changed_final_route_or_scores:n("final_route_or_scores"),changed_final_slots:n("final_slots"),
 changed_read:n("read"),changed_features:n("readout_features"),
 changed_pkm_winner:n("pkm_winner"),changed_head_winner:n("head_winner")}
