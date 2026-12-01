def check($ok; $why): if $ok then . else error($why) end;
def gap: map(.own_score_q15 - .partner_score_q15) | add;
. as $r |
check(.protocol=="uor-guarded-paired-opening-finite/1" and .verdict=="PASS"; "no passing device receipt") |
check(.dim==512 and .layers==6 and .step_before==3333 and .step_after==3334 and
      .row_lengths==[6,7] and .opening_indices==[3,4] and .labels_per_arm==6; "fixture changed") |
check(.rival_gain_q15==32768 and .active_gain_q15==1048576 and .margin_q15==256; "unexpected dose") |
check(.delta_before==(.opening_before|gap) and
      .delta_reloaded_zero==(.opening_reloaded_zero|gap) and
      .delta_reloaded_active==(.opening_reloaded_active|gap); "incorrect reciprocal gap") |
check(.delta_before < .margin_q15 and .delta_reloaded_active > .delta_reloaded_zero; "direction failed") |
check(.equal_zero_gradient_words==15130880 and .equal_weight_words==15130880 and
      .equal_moment_m_words==15130880 and .equal_moment_v_words==15130880 and
      .different_active_gradient_words>0 and .active_checkpoint_sha256!=.zero_checkpoint_sha256; "full update mismatch") |
check((.controls_refused_before_adamw|map(.case)|sort)==
      (["wrong_score","wrong_address","wrong_label","wrong_epoch","wrong_row","wrong_opening"]|sort); "refusal cases missing") |
check(all(.controls_refused_before_adamw[]; . as $c | any(.trace[]; .[0]==1 and .[1]==(if $c.case=="wrong_score" then -3 else -2 end))); "wrong refusal status") |
check(all(range(2); . as $i |
      ($r.active_trace[$i] == [1,1,$r.paired_prepass_rows[$i][6],$r.paired_prepass_rows[$i][7],
                              $r.delta_before,$r.active_gain_q15,0,$r.opening_indices[$i]]) and
      $r.zero_trace[$i][5]==0 and $r.inactive_trace[$i][5]==0); "derivatives or visits changed") |
check(([.saturation_trace[][6]]|add)>0; "saturation control silent") |
{delta_before,delta_reloaded_zero,delta_reloaded_active,
 active_minus_zero:(.delta_reloaded_active-.delta_reloaded_zero),different_active_gradient_words}
