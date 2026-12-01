# Position wins follow the native cell/slot tie order. Strict success excludes ties.
map(. as $s | ($s.position_ranks|length) as $n |
 {sweep, positions:$n,
  winning:([$s.position_ranks[]|select(.coarse.rank==1 and .fine.rank==1)]|length),
  strict:([$s.position_ranks[]|select(.coarse.target_score>.coarse.rival_score and .fine.target_score>.fine.rival_score)]|length),
  reached_margin:([$s.position_ranks[]|select(.coarse.target_score-.coarse.rival_score>=8 and .fine.target_score-.fine.rival_score>=8)]|length),
  violations:$s.online_margin_violations_coarse_fine,clipped_coordinates:$s.online_clipped_coordinates_coarse_fine}) as $curve |
{first_all_winning:([$curve[]|select(.winning==.positions)][0].sweep),
 first_all_strict:([$curve[]|select(.strict==.positions)][0].sweep),
 first_all_margin:([$curve[]|select(.reached_margin==.positions)][0].sweep),
 final:$curve[-1],curve:$curve}
