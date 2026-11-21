def original:
  map({id, prompt, baseline:(.baseline | del(.form_route) | .passes |= map(del(.post_home_probe)))});

if original != ($old[0] | original)
then error("post-home baseline changed prior combined writer")
else {
  rows:length,
  passes:([.[].baseline.passes[]]|length),
  steps:([.[].baseline.passes[].steps[]]|length),
  exact:true
}
end
