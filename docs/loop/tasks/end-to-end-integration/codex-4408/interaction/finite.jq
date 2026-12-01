include "metrics";

interaction([5,-2,1];[3,0,1];[9,-6,5];[7,-4,5]) as $additive |
interaction([5,-2,1];[3,0,1];[3,0,5];[5,-2,5]) as $crossed |
interaction([3,0,5];[5,-2,5];[5,-2,1];[3,0,1]) as $reversed |
interaction([4,7,5];[0,2,5];[1,8,5];[3,7,5]) as $asymmetric |
interaction([1,8,5];[3,7,5];[4,7,5];[0,2,5]) as $asymmetric_reversed |
check($additive.double_difference_l1==0 and $additive.double_difference_zero_words==3 and
      $additive.opposing_direction_words==0 and $additive.q0_fact_l1==4 and $additive.q1_fact_l1==4 and
      $crossed.double_difference_l1==8 and $crossed.double_difference_linf==4 and
      $crossed.opposing_direction_words==2 and $crossed.double_difference_nonzero_words==2 and
      $asymmetric.double_difference_signed_sum==10 and $asymmetric.double_difference_l1==10 and
      $asymmetric.opposing_direction_words==1 and
      $asymmetric_reversed.double_difference_signed_sum== -10 and
      $reversed==$crossed;
      "additive, crossed, or oriented interaction finite failed") |
{additive:$additive,crossed:$crossed,asymmetric:$asymmetric}
