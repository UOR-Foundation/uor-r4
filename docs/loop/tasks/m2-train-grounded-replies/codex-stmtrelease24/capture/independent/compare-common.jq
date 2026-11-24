def cross($g; $p):
  ($g.exact==$p.source_exact and $g.literal==$p.literal_exact and $g.eos==$p.physical_eos and
   $g.wrong.i==$p.first_token_difference and $g.physical.i==$p.first_address_difference and
   (($g.boundary.copied and $g.boundary.opening)==$p.first_period_exact) and
   (if $p.first_period_exact then
      $g.boundary.next==$p.boundary_token and $g.boundary.expected==$p.boundary_expected
    else true end));
def tally:
  {attempted:length,reached:(map(select(.reached))|length),
   first_source_exact:(map(select(.first.source_exact))|length),
   returned_source_exact:(map(select(.returned.source_exact))|length),
   returned_literal_exact:(map(select(.returned.literal_exact))|length),
   first_period_exact:(map(select(.returned.first_period_exact))|length),
   boundary_exact:(map(select(.returned.first_period_exact and .returned.boundary_token==.returned.boundary_expected))|length)};
($common[0]|INDEX(.id)) as $g
| if (map(.id)|sort)!=($g|keys) or any(.[]; . as $r | $g[.id] as $x |
    $x.reached!=$r.reached or
    ($r.reached and ($x.role!=$r.selected_role or $x.selected!=$r.span or $x.retries!=$r.retries or
      (cross($x.ret; $r.returned)|not) or
      ($r.first!=null and (cross($x.attempts[0]; $r.first)|not)))))
  then error("independent versus common score mismatch") else . end
| {overall:tally,
   by_role_family:(group_by([.role,.conditions.family])|map({role:.[0].role,family:.[0].conditions.family}+tally)),
   exact_release_pairs:(map(select(.cohort=="release")) | group_by(.pair) |
      map(select(length==2 and all(.[]; .returned.source_exact)))|length),
   exact_release_boundary_pairs:(map(select(.cohort=="release")) | group_by(.pair) |
      map(select(length==2 and all(.[]; .returned.first_period_exact and .returned.boundary_token==.returned.boundary_expected)))|length)}
