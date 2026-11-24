($labels[0]|INDEX(.id)) as $l |
(map(.id)|sort)==($labels[0]|map(.id)|sort) and all(.[];. as $w|
  ($w.gold|index(16))+4+$w.home.value_end-$w.home.value_start+1 as $x| $l[.id] as $s|
  [$s.after_first_home_step,$s.owed,$s.terminal_action,$s.expected_next_token,$s.expected_next_kind,
   $s.job_entry_at,$s.job_entry_token,$s.home_value_at,$s.home_period_at,$s.foil_value_at]==
  [$x,$w.owed,$w.terminal,$w.gold[$x],(if $w.owed then "repeat_job" elif $w.terminal=="home" then "continue_home" else "eos" end),
   $w.job[0],$w.prompt[$w.job[0]],$w.home.value_start,$w.home.value_end,$w.foil.value_start])
