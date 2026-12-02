def count(f): map(select(f))|length;
def need($condition;$message): if $condition then . else error($message) end;

need(length == 256 and (map(.id)|unique|length) == 256; "historical row census") |
[.[]|.prompt as $prompt|.baseline.passes|to_entries[] | .key as $number | .value |
  . as $p | [.miss_events[]|select(.index == 1 and .resolution == "unresolved")] as $offset_one |
  need(if $number == 0 then ($offset_one|length) == 1 else $offset_one == [] end;
       "historical offset-one miss differs between initial and empty-read passes") |
  if $number == 0 then
    $offset_one[0] as $m | .steps[1] as $literal |
    need($m.form == 123 and $m.form_index == 3 and $m.slot == 0 and $m.rank == 0 and
         $m.entry == [2,0,2,0,1085] and $m.dependency.failure == "no_bound_stand" and
         $m.history == $literal.raw[6:14] and $m.decision.raw == $literal.raw and
         $m.decision.proposal_raw == $literal.raw and $literal.form == 9 and $literal.form_index == 6 and
         $literal.entry == [1,0,0,0,1541] and $literal.source == null and $literal.stock_source == null and
         $literal.raw[21:23] == [4294967295,1541] and $prompt[9:11] == [1541,435];
         "historical failing pointer or source-less winner differs")
  else . end |
  {pass:$number,direct:(.job_copy.mode == "direct"),
   released:(.job_copy.mode == "direct" and .job_copy.release != null),
   unresolved_advances:[.miss_events[]|select(.resolution=="unresolved" and .decision.action=="job_value_copy")|
     {form, form_index, slot, tier, entry, native_entry:.decision.witness.entry,
      native_slot:.decision.witness.slot, native_origin:.decision.witness.origin,
      native_and_attempt_same_address:(.decision.witness.source==.decision.attempt_source)}]}] |
{initial_passes:count(.pass==0),empty_read_passes:count(.pass==1),
 checked_source_less_form_9_literals:count(.pass==0),
 empty_read_offset_one_misses:0,
 form_123_miss:{entry:[2,0,2,0,1085],form_index:3,slot:0,failure:"no_bound_stand"},
 literal:{form:9,form_index:6,source:null,token:1541},
 real_first_user_role_token_address:9,
 direct_passes:count(.direct),direct_released:count(.released),
 advance_miss_fingerprints:(group_by(.pass)|map({pass:.[0].pass,
   groups:([.[].unresolved_advances[]]|group_by(.)|map({count:length,fingerprint:.[0]}))}))}
