def strip_event_fields:
  map(
    reduce ["baseline", "nothing", "home"][] as $arm (.;
      .[$arm].passes |= map(del(.retry_policy, .unresolved_missed, .miss_events))
    )
  );

if strip_event_fields != $old[0] then error("historical blanket operator replay changed") else
  . as $rows
  | ["baseline", "nothing", "home"]
  | map(. as $arm | [$rows[] | .[$arm].passes[]] as $passes
      | {arm: $arm, rows: ($rows | length), passes: ($passes | length),
         steps: ([$passes[] | .steps | length] | add),
         misses: ([$passes[] | .miss_events | length] | add),
         exact: true})
end
