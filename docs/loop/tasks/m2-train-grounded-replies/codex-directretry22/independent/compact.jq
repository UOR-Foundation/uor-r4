def concise:
  map({arm, rows:.observed.rows, retries:.observed.retries, first_exact:.observed.first_exact,
    returned_exact:.observed.returned_exact, first_eos:.observed.first_eos, returned_eos:.observed.returned_eos,
    first_form_resolved:.observed.first_form_resolved, first_advance_resolved:.observed.first_advance_resolved,
    executed_retry_advance_resolved:.observed.executed_retry_advance_resolved,
    returned_recoveries:.paired_with_baseline.recoveries, returned_regressions:.paired_with_baseline.regressions});
def group_counts:
  map({ending,intent,wording,arms:(.arms | concise |
    map([.arm,.retries,.returned_exact,.returned_recoveries,.returned_regressions]))});
def overall:
  {arms:(.overall|concise), pairs,
   ending_intent_wording_columns:["arm","retries","returned_exact","returned_recoveries","returned_regressions"],
   ending_intent_wording:(.by_ending_intent_wording|group_counts)};
{matched:(.matched | overall + {by_ending:(.by_ending|map({ending,arms:(.arms|concise),pairs}))}),
 crossed:(.crossed|overall),
 fixed:(.fixed|map({state,arms:(.arms|concise),pairs}))}
