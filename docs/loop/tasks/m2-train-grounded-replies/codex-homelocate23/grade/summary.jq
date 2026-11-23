def count(f): map(select(f)) | length;
def census(f): group_by(f)|map({value:(.[0]|f),rows:length});
def terminal_census: census(.terminal);
def exposure:
  {rows:length,original_exact:count(.original_exact),admitted:count(.status=="accepted"),
   same_token:count(.same_token),generated:count(.generated_attempts>0),emitted_eos:count(.emitted_eos),
   status:census(.status),
   address_pairs:(map(select(.original_exact))|census([.absolute,.relative]))};
def progress($arm;$phase):
  (map(.rows[$arm][(if $phase=="first" then 0 else -1 end)])|map(select(.!=null))) as $attempts |
  {rows:length,attempted:($attempts|length),not_attempted:(length-($attempts|length))} +
  ($attempts |
    {retry:count(.attempt==1),discarded:count(.discarded),
     eos:count(.terminal=="eos"),exhausted:count(.terminal=="exhausted"),cap:count(.terminal=="cap"),
     literal_exact:count(.literal_exact),physical_exact:count(.physical_exact),
     home_opener:count(.home.you),home_live:count(.home.live),home_in:count(.home.in),
     home_original_start:count(.home.physical_value_start),home_original_period:count(.home.physical_period),
     home_cursor_through_period:count(.home.cursor_through_period),
     home_eos_after_original_period:count(.home.eos_after_physical_period),
     repair_event:census(.event.status // "unreached"),
     authenticated_cursor_completed:count(.event.applied and .event_copy.cursor_through_period),
     authenticated_entry_released:count(.event.applied and .event_copy.existing_release_observed),
     authenticated_entry_eos:count(.event.applied and .event_copy.eos_after_physical_period),
     next_after_original_period:(map(select(.home.physical_period))|
       census(.home.after_period|{state,token:.step.emitted,action:.step.action})),
     first_literal_wrong:census(.literal_first_wrong|if .==null then null else [.index,.expected,.actual] end),
     first_physical_wrong:census(.physical_first_wrong|if .==null then null else
       [.index,.expected,.actual,.expected_source,.actual_source] end)});
def arm_progress($phase):
  . as $subset |
  ["prior","supplied","discovered","job","late"] |
  map(. as $arm|{key:$arm,value:($subset|progress((if $arm=="prior" then "supplied" else $arm end);$phase))}) |
  from_entries;
def delta($phase;$a;$b):
  (if $phase=="first" then 0 else -1 end) as $i |
  {physical_gain:count(.rows[$a][$i].physical_exact!=true and .rows[$b][$i].physical_exact==true),
   physical_loss:count(.rows[$a][$i].physical_exact==true and .rows[$b][$i].physical_exact!=true),
   literal_gain:count(.rows[$a][$i].literal_exact!=true and .rows[$b][$i].literal_exact==true),
   literal_loss:count(.rows[$a][$i].literal_exact==true and .rows[$b][$i].literal_exact!=true),
   first_literal_wrong_changed:count(.rows[$a][$i].literal_first_wrong!=.rows[$b][$i].literal_first_wrong),
   first_physical_wrong_changed:count(.rows[$a][$i].physical_first_wrong!=.rows[$b][$i].physical_first_wrong),
   attempt_count_changed:count((.rows[$a]|length)!=(.rows[$b]|length))};
def grading($phase):
  {rows:length,arms:arm_progress($phase),supplied_to_discovered:delta($phase;"supplied";"discovered"),
   late_to_discovered:delta($phase;"late";"discovered")};
def location_pairs(f):
  map(select(.home_placement_pair!=null))|group_by(.home_placement_pair)|map(f);
def pair_progress($phase):
  (if $phase=="first" then 0 else -1 end) as $i |
  map({supplied:all(.[];.rows.supplied[$i].physical_exact==true),
       discovered:all(.[];.rows.discovered[$i].physical_exact==true),
       late:all(.[];.rows.late[$i].physical_exact==true)}) |
  {pairs:length,supplied:count(.supplied),discovered:count(.discovered),late:count(.late)};
def paired($phase):
  {terminal:(group_by(.terminal_pair)|pair_progress($phase)),
   opening:(map(select(.home_placement=="standard"))|group_by(.order_pair)|pair_progress($phase)),
   location:(location_pairs(.)|pair_progress($phase))};
def location_comparison($phase):
  (if $phase=="first" then 0 else -1 end) as $i |
  location_pairs(
    (map(select(.home_placement=="standard"))|.[0]) as $standard |
    (map(select(.home_placement!="standard"))|.[0]) as $relocated |
    $standard.rows.discovered[$i] as $a | $relocated.rows.discovered[$i] as $b |
    {placement:$relocated.home_placement,
     matched_addresses:($standard.locator.discovered.original_exact and $relocated.locator.discovered.original_exact),
     standard_exact:($a.physical_exact==true),relocated_exact:($b.physical_exact==true),
     standard_first_literal_wrong:$a.literal_first_wrong.index,relocated_first_literal_wrong:$b.literal_first_wrong.index,
     standard_first_physical_wrong:$a.physical_first_wrong.index,relocated_first_physical_wrong:$b.physical_first_wrong.index,
     standard_attempts:($standard.rows.discovered|length),relocated_attempts:($relocated.rows.discovered|length)}) |
  group_by(.placement) | map({placement:.[0].placement,pairs:length,
    matched_addresses:count(.matched_addresses),
    both_exact:count(.standard_exact and .relocated_exact),
    standard_only_exact:count(.standard_exact and (.relocated_exact|not)),
    relocated_only_exact:count(.relocated_exact and (.standard_exact|not)),
    neither_exact:count((.standard_exact|not) and (.relocated_exact|not)),
    changed_first_literal_wrong:count(.standard_first_literal_wrong!=.relocated_first_literal_wrong),
    changed_first_physical_wrong:count(.standard_first_physical_wrong!=.relocated_first_physical_wrong),
    changed_attempt_count:count(.standard_attempts!=.relocated_attempts)});
{rows:length,ordinary_exact:count(.ordinary_exact),
 admitted_to_same_address:count(.locator.discovered.original_exact and .locator.discovered.status=="accepted"),
 accepted_identical_complete_traces:count(.same_trace==true),
 accepted_trace_differences:count(.same_trace==false),
 locator:{discovered:(map(.locator.discovered)|exposure),job:(map(.locator.job)|exposure),
   home_placements:(group_by(.home_placement)|
     map({placement:.[0].home_placement,rows:length,expected_relative:census(.home_relative_start),
       discovered:(map(.locator.discovered)|exposure),job:(map(.locator.job)|exposure)}))},
 first:grading("first"),returned:grading("returned"),
 by_terminal:(group_by(.terminal)|map({terminal:.[0].terminal,first:grading("first"),returned:grading("returned")})),
 by_home_placement:(group_by(.home_placement)|
   map({placement:.[0].home_placement,first:grading("first"),returned:grading("returned")})),
 matched_pairs:{first:paired("first"),returned:paired("returned")},
 location_comparison:{first:location_comparison("first"),returned:location_comparison("returned")}}
