def baseline_with_original_fields:
  map({id, prompt, baseline: (.baseline | .passes |= map(del(.form_lookup)))});

if baseline_with_original_fields == ($old[0] | baseline_with_original_fields)
then {
  rows: length,
  passes: (map(.baseline.passes | length) | add),
  steps: (map(.baseline.passes[] | .steps | length) | add),
  release_steps: ([.[].baseline.passes[].steps[] | select(.release_pending)] | length),
  release_exhaustions: ([.[].baseline.passes[] | .exhaustion | select(.release_pending)] | length),
  exact_baseline: true
}
else error("baseline replay changed")
end
