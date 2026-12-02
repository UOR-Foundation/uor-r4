def count(f):map(select(f))|length;
def frequency:group_by(.)|map({key:.[0],rows:length});
def scope:map(.feature | .stop_positions+.home_positions) |
  {
    row_count_by_hit_location:(map(map(.location)|unique[])|frequency),
    hit_locations:([.[][]|.location]|frequency),
    rows_with_only_inside_votes:count(length>0 and all(.[];.location=="inside")),
    rows_with_outside_or_boundary_votes:count(any(.[];.location!="inside")),
    rows_without_votes:count(length==0)
  };
def scored($arm;$phase):
  map(.arms[$arm][$phase]) |
  {
    reached:count(.reached), exact:count(.exact), branch_exact:count(.branch_exact),
    states:(map(.state)|frequency),
    wrong:(map(.wrong | select(.!=null) | [.relative,.expected,.actual])|frequency)
  };
def treatment($arm): {first:scored($arm;0),retained:scored($arm;-1)};
def forced($match;$phase):
  map(. as $row |
    (.intent=="stop")==$match as $stop |
    .arms[if $stop then "carry-stop" else "carry-home" end][$phase]) |
  {
    reached:count(.reached), exact:count(.exact), branch_exact:count(.branch_exact),
    target_wrong:count(.wrong.relative==0),
    wrong:(map(.wrong | select(.!=null) | [.relative,.expected,.actual])|frequency)
  };
{
  rows:length,
  carry:treatment("carry"), disabled:treatment("disabled"), inverted:treatment("inverted"),
  matched:{first:forced(true;0),retained:forced(true;-1)},
  crossed:{first:forced(false;0),retained:forced(false;-1)},
  feature_reasons:(map(.feature.reason)|frequency),
  vote_scope:scope,
  families:(group_by([.wording,.intent])|map((.[0]|{wording,intent})+{
    reasons:(map(.feature.reason)|frequency),scope:scope,
    winning_state:(map(.feature.state)|frequency)
  }))
}
