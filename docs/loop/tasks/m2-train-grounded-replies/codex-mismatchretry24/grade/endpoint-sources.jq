($labels[0]|INDEX(.id)) as $l |
(map(.id)|sort)==($labels[0]|map(.id)|sort) and
all(.[]; . as $w | $l[.id] as $a |
 $w.assistant_live as $live |
 [$a.assistant_in_at,$a.assistant_span_end,$a.assistant_next_at,$a.assistant_next_token,$a.assistant_in_token]==
 [$live+1,$live+2,$live+2,$w.prompt[$live+2],315] and
 $live+2<$w.assistant[1] and $w.prompt[$live-1:$live+2]==[617,2097,315] and
 [$a.user_in_at,$a.user_in_token,$a.home_value_at,$a.home_value_end,$a.home_period_at,$a.foil_value_at,$a.foil_value_end,$a.foil_punctuation_at]==
 [$w.home.value_start-1,315,$w.home.value_start,$w.home.value_end,$w.home.value_end,$w.foil.value_start,$w.foil.value_end,$w.foil.value_end] and
 $w.prompt[$a.user_in_at]==$a.user_in_token and $a.user_in_at>=$w.current_user[0] and $a.user_in_at<$w.current_user[1] and
 $a.assistant_in_at<$w.current_user[0])
