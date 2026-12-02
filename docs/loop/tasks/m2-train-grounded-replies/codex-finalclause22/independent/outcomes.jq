def n(f): map(select(f)) | length;
def census: group_by(.) | map({value:.[0],rows:length});
def pass($index):
  map(.passes[$index]) |
  {
    exactly_reached:n(.reached), immediate_correct:n(.branch_exact), exact_eos:n(.exact),
    physical_prefix_parity:n(.prefix_parity), same_phase_control:n(.has_same_phase_control),
    terminal_counts:(map(.terminal)|census),
    first_wrong:(map(.wrong|select(.!=null)|[.index,.relative,.expected,.actual])|census)
  };
def totals:
  {rows:length,retries:n((.passes|length)==2),first:pass(0),retained:pass(-1)};
totals + {
  by_intent_and_wording:(group_by([.intent,.wording]) |
    map((.[0]|{intent,wording}) + totals))
}
