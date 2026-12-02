def strip: .rows[].passes[] |= del(.fourth_home_transfer_receipt);
def count(f): map(select(f)) | length;
($refs[0].rows|INDEX(.id)) as $by_id |
($native[0].rows|INDEX(.id)) as $baseline |
([$entry,$eos,$both,$decoy]|map(.[0].rows|INDEX(.id))) as $variants |
($decoy[0].rows|INDEX(.id)) as $wrong |
{
  native_matches_predecessor: (($native[0]|strip)==$prior_home[0]),
  unchanged_stop_streams: (
    [$native_stop,$entry_stop,$eos_stop,$both_stop,$decoy_stop] |
    count((.[0]|strip)==$prior_stop[0] and all(.[0].rows[].passes[]; .fourth_home_transfer_receipt==null))),
  equal_steps_before_home_value: (
    $refs[0].rows | count(. as $r | ($r.third_period+4) as $entry_at |
      all($variants[]; .[$r.id].passes[0].steps[:$entry_at]==$baseline[$r.id].passes[0].steps[:$entry_at]))),
  first_issued_decoy_same_token_and_other_source: (
    [$by_id[]|select(.release_action=="home")]|count(. as $r |
      ($r.third_period+4) as $entry_at |
      $wrong[$r.id].passes[0].steps[$entry_at] as $step |
      $step.emitted==$r.expected[$entry_at] and
      $step.source==$r.sources.job.start and
      $step.source!=$r.sources.home.start)),
  first_issued_decoy_diagnostic_eos: (
    [$by_id[]|select(.release_action=="home")] |
    count(any($wrong[.id].passes[0].steps[];.action=="fourth_home_eos")))
}
