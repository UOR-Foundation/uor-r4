def original:
  map(.baseline.passes |= map(del(.job_carry)));

if original != ($old[0] | original)
then error("carry control changed the previous writer")
else {
  rows:length,
  passes:([.[].baseline.passes[]]|length),
  steps:([.[].baseline.passes[].steps[]]|length),
  exact:true
}
end
