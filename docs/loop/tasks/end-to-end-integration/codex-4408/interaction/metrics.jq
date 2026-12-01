def check($ok; $reason): if $ok then . else error($reason) end;
def magnitude: if . < 0 then -. else . end;
def norm1: map(magnitude) | add;

def interaction($q0_original; $q0_swapped; $q1_original; $q1_swapped):
  ($q0_original | length) as $n |
  check($n > 0 and all([$q0_swapped,$q1_original,$q1_swapped][]; length == $n);
        "interaction dimensions differ") |
  [range($n) | $q0_original[.] - $q0_swapped[.]] as $d0 |
  [range($n) | $q1_original[.] - $q1_swapped[.]] as $d1 |
  [range($n) | $d0[.] - $d1[.]] as $delta |
  ($d0 | norm1) as $l0 | ($d1 | norm1) as $l1 | ($delta | norm1) as $ld |
  {
    q0_fact_l1:$l0, q1_fact_l1:$l1, double_difference_l1:$ld,
    double_difference_linf:($delta|map(magnitude)|max),
    double_difference_signed_sum:($delta|add),
    double_difference_zero_words:([$delta[]|select(.==0)]|length),
    double_difference_nonzero_words:([$delta[]|select(.!=0)]|length),
    opposing_direction_words:(
      [range($n)|select(($d0[.]<0 and $d1[.] >0) or ($d0[.] >0 and $d1[.]<0))] | length
    )
  };
