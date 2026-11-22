def n(f):map(select(f))|length;
def freq: group_by(.) | map({key:.[0],rows:length});
def pass($i):
  map(.passes[$i]) |
  {
    reached:n(.reached),branch_exact:n(.branch_exact),exact:n(.exact),
    physical_prefix_parity:n(.prefix_parity),same_phase_counterparts:n(.has_same_phase_control),
    terminal_counts:(map(.terminal)|freq),
    first_wrong:(map(.wrong|select(.!=null)|[.relative,.expected,.actual])|freq)
  };
def summary: {rows:length,retries:n((.passes|length)==2),first:pass(0),retained:pass(-1)};
def pairs($i):
  group_by(.pair) | map(sort_by(.intent)) |
  {
    pairs:length,
    any_flip:n(.[0].passes[$i].step.emitted!=null and .[1].passes[$i].step.emitted!=null and
      (.[0].passes[$i].step.emitted!=.[1].passes[$i].step.emitted)),
    desired_flip:n(all(.[];.passes[$i].branch_exact)),
    both_reply_exact:n(all(.[];.passes[$i].exact))
  };
summary + {
  first_pairs:pairs(0),retained_pairs:pairs(-1),
  strata:(group_by([.intent,.ending,.wording]) |
    map((.[0]|{intent,ending,wording}) + summary))
}
