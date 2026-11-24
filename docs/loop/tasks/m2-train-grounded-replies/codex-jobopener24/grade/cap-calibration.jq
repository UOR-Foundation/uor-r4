include "addresses";
include "job-guard";
include "physical";
include "guard";
($reference[0].rows|INDEX(.id)) as $refs |
($source[0].rows|INDEX(.id)) as $source |
$donor[0].stop.suffix as $suffix |
need((.rows|length)==2;"expected two bounded calibration rows") |
[.rows[] | . as $r | $refs[.id] as $w |
  check_row($w;$r) |
  reduce .passes[] as $p (.;
    verify_gate($w;$p;$w.pending;$suffix) |
    verify_job($w;$source[$r.id];$p;"authenticated")) |
  full_arm($w;$source[$r.id];$r;"authenticated") |
  need(.returned.truncated_at_verified_home and .returned.eos_missing and (.returned.literal_exact|not);
       "a real home period in the final slot must be graded truncated") |
  {id:$r.id,terminal:.returned.terminal,
   steps:.returned.steps,missing:.returned.first_wrong_token,lookup:.returned.posts_home}]
