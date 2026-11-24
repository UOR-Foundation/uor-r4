def count(f): map(select(f))|length;
def histogram(f): map(f)|group_by(.)|map({value:.[0],rows:length});
def normalized($stage;$arm): .arms[$arm][$stage];
def response_summary($rows;$stage;$arm):
  [$rows[] | normalized($stage;$arm)] as $p |
  {issued:($rows|length),reached:($rows|count(.reached)),
   attempted:($p|count(.!=null)),
   literal_exact:($p|count(.literal_exact==true)),
   original_address_exact:($p|count(.original_address_exact==true)),
   third_source_through_period:($p|count(.copy.third_job.physical_value==true)),
   third_release_verified:($p|count(.boundary.third_release==true)),
   boundary_attempted:($p|count(.boundary.decision_attempted==true)),
   boundary:($p|histogram(.boundary.kind // "no_attempt")),
   required_eos:($p|count(.eos.at_required_offset==true)),
   early_eos:($p|count(.eos.early==true)),late_eos:($p|count(.eos.late==true)),
   missing_eos:($p|count(.eos.missing==true)),
   cap:($p|count(.terminal=="cap")),exhausted:($p|count(.terminal=="exhausted")),
   fourth_opening:($p|count(.copy.fourth_home.opening==true)),
   fourth_text_through_period:($p|count(.copy.fourth_home.value==true)),
   fourth_source_through_period:($p|count(.copy.fourth_home.physical_value==true)),
   fourth_failure:($p|map(select(.copy.fourth_home!=null))|histogram(.fourth_failure // "complete")),
   first_wrong_token:($p|histogram(.first_wrong_token.phase // (if .==null then "no_attempt" else "none" end))),
   first_wrong_source:($p|histogram(.first_wrong_source.phase // (if .==null then "no_attempt" else "none" end))),
   emitted_steps:([$p[].steps//0]|add//0)};
def arm_summary($rows;$arm):
  {retries:([$rows[].arms[$arm].retries//0]|add//0),
   attempts:([$rows[].arms[$arm].attempts//0]|add//0),
   emitted_steps_including_discarded:([$rows[].arms[$arm].steps//0]|add//0),
   first:response_summary($rows;"first";$arm),returned:response_summary($rows;"returned";$arm)};
def boundary($x;$arm;$stage): $x|normalized($stage;$arm)|.boundary.kind // "no_attempt";
def pair_row($pair;$arm;$stage):
  ($pair|sort_by(.release_action)) as [$home,$stop] |
  {pair:$home.pair,stop_id:$stop.id,home_id:$home.id,
   stop:boundary($stop;$arm;$stage),home:boundary($home;$arm;$stage),
   literal_exact_both:([$stop,$home]|all(.[];normalized($stage;$arm).literal_exact==true)),
   original_address_exact_both:([$stop,$home]|all(.[];normalized($stage;$arm).original_address_exact==true))};
def pair_summary($rows;$stage):
  ($rows|group_by(.pair)) as $pairs |
  reduce ["predecessor","native","correct","swapped","stop","home"][] as $arm ({};
    [$pairs[]|pair_row(.;$arm;$stage)] as $records |
    .[$arm]={issued:($records|length),
      direction_correct:($records|count(.stop=="eos" and .home=="home_opener")),
      direction_reversed:($records|count(.stop=="home_opener" and .home=="eos")),
      terminal_or_opener_flip:($records|count((.stop=="eos" and .home=="home_opener") or
                                         (.stop=="home_opener" and .home=="eos"))),
      literal_exact_both:($records|count(.literal_exact_both)),
      original_address_exact_both:($records|count(.original_address_exact_both)),
      boundary_histogram:($records|histogram([.stop,.home])),rows:$records});
def matched_flips($rows;$stage;$from;$to):
  reduce ["stop","home"][] as $direction ({};
    [$rows[] | select(.release_action==$direction) |
      {id,pair,from:boundary(.;$from;$stage),to:boundary(.;$to;$stage),
       text_error_from:normalized($stage;$from).first_wrong_token,
       text_error_to:normalized($stage;$to).first_wrong_token,
       source_error_from:normalized($stage;$from).first_wrong_source,
       source_error_to:normalized($stage;$to).first_wrong_source}] as $r |
    .[$direction]={issued:($r|length),changes:($r|count(.from!=.to)),
      histogram:($r|histogram([.from,.to])),rows:$r});
. as $rows |
{issued:($rows|length),reached:($rows|count(.reached)),pairs:($rows|map(.pair)|unique|length),
  stock:{attempted:($rows|count(.stock!=null)),literal_exact:($rows|count(.stock.literal_exact==true)),
    caps:($rows|count(.stock.terminal=="cap"))},
  arms:(reduce ["predecessor","native","correct","swapped","stop","home"][] as $arm ({};
    .[$arm]={all:arm_summary($rows;$arm),
      stop:arm_summary(($rows|map(select(.release_action=="stop")));$arm),
      home:arm_summary(($rows|map(select(.release_action=="home")));$arm)})),
  paired:{first:pair_summary($rows;"first"),returned:pair_summary($rows;"returned")},
  matched:(reduce ["first","returned"][] as $stage ({};
    .[$stage]={native_to_correct:matched_flips($rows;$stage;"native";"correct"),
               native_to_swapped:matched_flips($rows;$stage;"native";"swapped"),
               swapped_to_correct:matched_flips($rows;$stage;"swapped";"correct")}))}
