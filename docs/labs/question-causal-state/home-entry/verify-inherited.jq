def strip_home_event:
  map(reduce ["baseline", "nothing", "home"][] as $arm (.;
    .[$arm].passes |= map(del(.home_entry, .home_gate))
  ));

if strip_home_event != $old[0]
then error("inherited policy changed a prior selective trace")
else
  . as $rows | ["baseline", "nothing", "home"]
  | map(. as $arm | [$rows[] | .[$arm].passes[]] as $passes
      | {arm: $arm, rows: ($rows | length), passes: ($passes | length),
         steps: ([$passes[] | .steps | length] | add),
         opportunities: ([$passes[] | select(.home_entry != null)] | length),
         eligible: ([$passes[] | select(.home_entry.eligible == true)] | length),
         exact: true})
end
