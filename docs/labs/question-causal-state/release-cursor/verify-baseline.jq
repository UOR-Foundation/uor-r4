def strip_step:
  del(.incoming_cursor, .lookup_cursor, .release_pending, .release_consumed, .release_armed);

def baseline:
  .baseline
  | .steps |= map(strip_step)
  | .passes |= map(
      del(.exhaustion, .release_pending_at_end)
      | .steps |= map(strip_step)
    );

if ($previous | length) != 1 then error("expected one preceding observer result")
else
  map({id, prompt, baseline: baseline}) as $actual
  | ($previous[0] | map({id, prompt, baseline: .combined})) as $expected
  | if $actual == $expected then {rows: length, baseline_exact: true}
    else error("baseline diverges from the preceding observer")
    end
end
