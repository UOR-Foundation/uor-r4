def original:
  map({id,prompt,baseline:(.baseline | .passes |= map(del(.home_span,.home_release_lookup)))});

if original != ($old[0] | original)
then error("factorial baseline changed the previous no-state rebase")
else {
  rows:length,
  passes:([.[].baseline.passes[]]|length),
  steps:([.[].baseline.passes[].steps[]]|length),
  exact:true
}
end
