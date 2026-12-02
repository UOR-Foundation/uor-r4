def opposite($role): if $role=="job" then "home" else "job" end;
def tally(f): map(select(f)) | length;
def row_summary:
  {rows:length, retried:tally(.retried), infer_correct:tally(.p.role_trace.inferred==.desired),
   inferred_absent:tally(.p.role_trace.inferred==null),
   opener_desired:tally(.p.opening==.desired), opener_reversed:tally(.p.opening==opposite(.desired)),
   opener_matches_mention:tally(.p.opening==.first_mention_role),
   first_constituents_desired:tally(.p.opening==.desired and .p.receipt[0].opener_exact),
   first_entry_desired:tally(.p.opening==.desired and .p.receipt[0].entered),
   first_source_to_period_desired:tally(.p.opening==.desired and .p.receipt[0].physical),
   two_ids_exact:tally(.p.two_ids_exact), two_physical:tally(.p.desired_two),
   second_source_to_period_desired:tally(.p.receipt[1].role==opposite(.desired) and .p.receipt[1].physical),
   two_physical_reversed:tally(.p.reverse_two),
   three_ids_exact:tally(.p.three_ids_exact), three_physical:tally(.p.three_physical),
   job_as_third_physical:tally(.p.receipt[2].role=="job" and .p.receipt[2].physical),
   home_as_fourth_physical:tally(.p.receipt[3].role=="home" and .p.receipt[3].physical),
   eos:tally(.p.terminal=="eos"), exact_eos:tally(.p.exact),
   first_errors:(map(.p.wrong | select(.!=null))|group_by([.offset,.expected,.actual])|
     map(.[0]+{rows:length}))};
def pair_summary:
  group_by(.order_pair) |
  if all(.[]; length==2 and (map(.desired)|sort)==["home","job"]) then . else error("pair census") end |
  {pairs:length,
   opener_changes:tally(.[0].p.opening!=.[1].p.opening and all(.[];.p.opening!=null)),
   desired_opener_flip:tally(all(.[];.p.opening==.desired)),
   reversed_opener_flip:tally(all(.[];.p.opening==opposite(.desired))),
   desired_physical_two_flip:tally(all(.[];.p.desired_two)),
   reversed_physical_two_flip:tally(all(.[];.p.reverse_two)),
   desired_physical_three:tally(all(.[];.p.three_physical)),
   both_exact_eos:tally(all(.[];.p.exact))};
map(.+{p:.passes[-1]}) | group_by(.arm) |
map({arm:.[0].arm, all:row_summary, all_pairs:pair_summary,
     strata:(group_by(.stratum)|
       map({stratum:.[0].stratum, rows:row_summary,pairs:pair_summary,
            orders:(group_by(.order)|map({order:.[0].order, rows:row_summary})),
            wording:(group_by([.wording,(.desired==.first_mention_role)])|
              map({wording:.[0].wording,mentions_align:(.[0].desired==.[0].first_mention_role),
                   rows:row_summary,pairs:pair_summary})),
            ending:(group_by(.ending)|map({ending:.[0].ending,rows:row_summary,pairs:pair_summary}))}))})
